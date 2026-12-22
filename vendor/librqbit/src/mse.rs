use std::{
    cmp::Ordering,
    io::IoSliceMut,
    pin::Pin,
    task::{Context, Poll},
    time::Duration,
};

use anyhow::{Context as _, bail};
use librqbit_core::hash_id::Id20;
use rand::RngExt;
use serde::{Deserialize, Serialize};
use sha1w::{ISha1, Sha1};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

use crate::{
    type_aliases::{BoxAsyncReadVectored, BoxAsyncWrite},
    vectored_traits::AsyncReadVectored,
};

/// BitTorrent Protocol Encryption (MSE/PE) policy.
#[derive(Default, Debug, Copy, Clone, Serialize, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum EncryptionMode {
    #[default]
    Prefer,
    Allow,
    Require,
    Disable,
}

/// MSE/PE 768-bit Diffie-Hellman prime P (96 bytes big-endian), stored in
/// little-endian u64 limb order (limbs[0] is least significant).
const DH_PRIME_LIMBS: [u64; 12] = [
    0x0000000000090563,
    0xF44C42E9A63A3621,
    0xE485B576625E7EC6,
    0x4FE1356D6D51C245,
    0x302B0A6DF25F1437,
    0xEF9519B3CD3A431B,
    0x514A08798E3404DD,
    0x020BBEA63B139B22,
    0x29024E088A67CC74,
    0xC4C6628B80DC1CD1,
    0xC90FDAA22168C234,
    0xFFFFFFFFFFFFFFFF,
];

/// MSE/PE Diffie-Hellman generator G = 2 (96 bytes big-endian).
const DH_GENERATOR: [u8; 96] = {
    let mut g = [0u8; 96];
    g[95] = 2;
    g
};

const MAX_PAD_LEN: usize = 512;
const OUTGOING_PAD_A_MAX: usize = 64;
const INCOMING_PAD_B_MAX: usize = 32;
const MAX_RC4_WRITE_CHUNK: usize = 64 * 1024;

fn from_be_bytes_96(bytes: &[u8; 96]) -> [u64; 12] {
    let mut limbs = [0u64; 12];
    for (i, limb) in limbs.iter_mut().enumerate() {
        let offset = (11 - i) * 8;
        *limb = u64::from_be_bytes(bytes[offset..offset + 8].try_into().unwrap());
    }
    limbs
}

fn to_be_bytes_96(limbs: &[u64; 12]) -> [u8; 96] {
    let mut out = [0u8; 96];
    for (i, &limb) in limbs.iter().enumerate() {
        let offset = (11 - i) * 8;
        out[offset..offset + 8].copy_from_slice(&limb.to_be_bytes());
    }
    out
}

fn cmp_12(a: &[u64; 12], b: &[u64; 12]) -> Ordering {
    for i in (0..12).rev() {
        match a[i].cmp(&b[i]) {
            Ordering::Equal => continue,
            ord => return ord,
        }
    }
    Ordering::Equal
}

fn sub_assign_12(a: &mut [u64; 12], b: &[u64; 12]) {
    let mut borrow: u64 = 0;
    for i in 0..12 {
        let (d1, b1) = a[i].overflowing_sub(b[i]);
        let (d2, b2) = d1.overflowing_sub(borrow);
        a[i] = d2;
        borrow = u64::from(b1 || b2);
    }
}

fn reduce_768_mod_p(mut a: [u64; 12]) -> [u64; 12] {
    // Since P > 2^767, 2*P > 2^768, so any 768-bit value needs at most one subtraction.
    if cmp_12(&a, &DH_PRIME_LIMBS) != Ordering::Less {
        sub_assign_12(&mut a, &DH_PRIME_LIMBS);
    }
    a
}

#[allow(clippy::cast_possible_truncation)]
fn mul_768(a: &[u64; 12], b: &[u64; 12]) -> [u64; 24] {
    let mut out = [0u64; 24];
    for i in 0..12 {
        let mut carry: u128 = 0;
        let ai = a[i] as u128;
        for j in 0..12 {
            let prod = ai * (b[j] as u128) + (out[i + j] as u128) + carry;
            out[i + j] = prod as u64;
            carry = prod >> 64;
        }
        out[i + 12] = carry as u64;
    }
    out
}

fn reduce_1536_mod_p(x: &[u64; 24]) -> [u64; 12] {
    let mut rem = [0u64; 12];
    rem.copy_from_slice(&x[12..24]);
    rem = reduce_768_mod_p(rem);

    for limb_idx in (0..12).rev() {
        let word = x[limb_idx];
        for bit_idx in (0..64).rev() {
            let bit = (word >> bit_idx) & 1;
            let carry = rem[11] >> 63;
            for k in (1..12).rev() {
                rem[k] = (rem[k] << 1) | (rem[k - 1] >> 63);
            }
            rem[0] = (rem[0] << 1) | bit;
            if carry != 0 || cmp_12(&rem, &DH_PRIME_LIMBS) != Ordering::Less {
                sub_assign_12(&mut rem, &DH_PRIME_LIMBS);
            }
        }
    }
    rem
}

fn mul_mod_p(a: &[u64; 12], b: &[u64; 12]) -> [u64; 12] {
    let prod = mul_768(a, b);
    reduce_1536_mod_p(&prod)
}

/// Computes `base^exp mod P` for the MSE/PE 768-bit Diffie-Hellman prime P.
pub fn modpow_768(base: &[u8; 96], exp: &[u8]) -> [u8; 96] {
    let base_limbs = reduce_768_mod_p(from_be_bytes_96(base));
    let mut result = [0u64; 12];
    result[0] = 1;

    for &byte in exp {
        for bit in (0..8).rev() {
            result = mul_mod_p(&result, &result);
            if (byte >> bit) & 1 == 1 {
                result = mul_mod_p(&result, &base_limbs);
            }
        }
    }

    to_be_bytes_96(&result)
}

fn sha1_parts(parts: &[&[u8]]) -> [u8; 20] {
    let mut h = Sha1::new();
    for p in parts {
        h.update(p);
    }
    h.finish()
}

fn xor_20(a: &[u8; 20], b: &[u8; 20]) -> [u8; 20] {
    let mut out = [0u8; 20];
    for i in 0..20 {
        out[i] = a[i] ^ b[i];
    }
    out
}

/// RC4 stream cipher state with MSE/PE drop-1024 initialization.
#[derive(Clone)]
pub struct Rc4State {
    s: [u8; 256],
    i: u8,
    j: u8,
}

impl Rc4State {
    /// Initializes RC4 with `key` and discards the first 1024 keystream bytes.
    pub fn new(key: &[u8]) -> Self {
        let mut state = Self::new_raw(key);
        state.discard(1024);
        state
    }

    #[allow(clippy::cast_possible_truncation)]
    pub(crate) fn new_raw(key: &[u8]) -> Self {
        assert!(!key.is_empty(), "RC4 key must not be empty");
        let mut s = [0u8; 256];
        for (idx, slot) in s.iter_mut().enumerate() {
            *slot = idx as u8;
        }
        let mut j: u8 = 0;
        for i in 0..256usize {
            j = j.wrapping_add(s[i]).wrapping_add(key[i % key.len()]);
            s.swap(i, j as usize);
        }
        Self { s, i: 0, j: 0 }
    }

    #[inline]
    fn next_byte(&mut self) -> u8 {
        self.i = self.i.wrapping_add(1);
        self.j = self.j.wrapping_add(self.s[self.i as usize]);
        self.s.swap(self.i as usize, self.j as usize);
        let idx = self.s[self.i as usize].wrapping_add(self.s[self.j as usize]);
        self.s[idx as usize]
    }

    fn discard(&mut self, count: usize) {
        for _ in 0..count {
            let _ = self.next_byte();
        }
    }

    /// XORs `buf` in-place with the RC4 keystream.
    pub fn apply_keystream(&mut self, buf: &mut [u8]) {
        for b in buf.iter_mut() {
            *b ^= self.next_byte();
        }
    }
}

/// AsyncRead / AsyncReadVectored wrapper that decrypts incoming bytes with RC4.
pub struct Rc4Read<R> {
    inner: R,
    rc4: Rc4State,
}

impl<R> Rc4Read<R> {
    pub fn new(inner: R, rc4: Rc4State) -> Self {
        Self { inner, rc4 }
    }
}

impl<R: AsyncRead + Unpin> AsyncRead for Rc4Read<R> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut tokio::io::ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        let prev_len = buf.filled().len();
        let res = Pin::new(&mut self.inner).poll_read(cx, buf);
        if let Poll::Ready(Ok(())) = &res {
            let new_len = buf.filled().len();
            if new_len > prev_len {
                self.rc4
                    .apply_keystream(&mut buf.filled_mut()[prev_len..new_len]);
            }
        }
        res
    }
}

impl<R: AsyncReadVectored + Unpin> AsyncReadVectored for Rc4Read<R> {
    fn poll_read_vectored(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        vec: &mut [IoSliceMut<'_>],
    ) -> Poll<std::io::Result<usize>> {
        let res = Pin::new(&mut self.inner).poll_read_vectored(cx, vec);
        if let Poll::Ready(Ok(n)) = &res {
            let mut remaining = *n;
            for slice in vec.iter_mut() {
                if remaining == 0 {
                    break;
                }
                let take = remaining.min(slice.len());
                if take > 0 {
                    self.rc4.apply_keystream(&mut slice[..take]);
                    remaining -= take;
                }
            }
        }
        res
    }
}

/// AsyncWrite wrapper that encrypts outgoing bytes with RC4 without mutating caller buffers.
pub struct Rc4Write<W> {
    inner: W,
    rc4: Rc4State,
    scratch: Vec<u8>,
    pending_offset: usize,
}

impl<W> Rc4Write<W> {
    pub fn new(inner: W, rc4: Rc4State) -> Self {
        Self {
            inner,
            rc4,
            scratch: Vec::new(),
            pending_offset: 0,
        }
    }

    fn flush_scratch(&mut self, cx: &mut Context<'_>) -> Poll<std::io::Result<()>>
    where
        W: AsyncWrite + Unpin,
    {
        while self.pending_offset < self.scratch.len() {
            let n = std::task::ready!(
                Pin::new(&mut self.inner).poll_write(cx, &self.scratch[self.pending_offset..])
            )?;
            if n == 0 {
                return Poll::Ready(Err(std::io::Error::new(
                    std::io::ErrorKind::WriteZero,
                    "failed to flush encrypted RC4 write buffer",
                )));
            }
            self.pending_offset += n;
        }
        self.scratch.clear();
        self.pending_offset = 0;
        Poll::Ready(Ok(()))
    }
}

impl<W: AsyncWrite + Unpin> AsyncWrite for Rc4Write<W> {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<std::io::Result<usize>> {
        if buf.is_empty() {
            return Poll::Ready(Ok(0));
        }

        if self.pending_offset < self.scratch.len() {
            // Retry flushing previously encrypted bytes without re-encrypting.
            let remaining = self.scratch.len() - self.pending_offset;
            let max_report = remaining.min(buf.len());
            let start = self.pending_offset;
            let end = start + max_report;
            let this = &mut *self;
            let n = std::task::ready!(
                Pin::new(&mut this.inner).poll_write(cx, &this.scratch[start..end])
            )?;
            this.pending_offset += n;
            if this.pending_offset == this.scratch.len() {
                this.scratch.clear();
                this.pending_offset = 0;
            }
            return Poll::Ready(Ok(n));
        }

        self.scratch.clear();
        self.pending_offset = 0;
        let chunk_len = buf.len().min(MAX_RC4_WRITE_CHUNK);
        self.scratch.extend_from_slice(&buf[..chunk_len]);
        let this = &mut *self;
        this.rc4.apply_keystream(&mut this.scratch);

        match Pin::new(&mut this.inner).poll_write(cx, &this.scratch) {
            Poll::Pending => Poll::Pending,
            Poll::Ready(Err(e)) => {
                // Inner failed without consuming anything; keep encrypted bytes or fail?
                // Caller receives Err and drops the stream, clear scratch cleanly.
                this.scratch.clear();
                this.pending_offset = 0;
                Poll::Ready(Err(e))
            }
            Poll::Ready(Ok(n)) => {
                if n >= this.scratch.len() {
                    this.scratch.clear();
                    this.pending_offset = 0;
                } else {
                    this.pending_offset = n;
                }
                Poll::Ready(Ok(n))
            }
        }
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        std::task::ready!(self.flush_scratch(cx))?;
        Pin::new(&mut self.inner).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        std::task::ready!(self.flush_scratch(cx))?;
        Pin::new(&mut self.inner).poll_shutdown(cx)
    }
}

/// AsyncRead / AsyncReadVectored wrapper that replays already-read prefix bytes first.
pub struct PrefixedRead<R> {
    prefix: Vec<u8>,
    pos: usize,
    inner: R,
}

impl<R> PrefixedRead<R> {
    pub fn new(prefix: Vec<u8>, inner: R) -> Self {
        Self {
            prefix,
            pos: 0,
            inner,
        }
    }
}

impl<R: AsyncRead + Unpin> AsyncRead for PrefixedRead<R> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut tokio::io::ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        if self.pos < self.prefix.len() {
            let avail = self.prefix.len() - self.pos;
            let take = avail.min(buf.remaining());
            buf.put_slice(&self.prefix[self.pos..self.pos + take]);
            self.pos += take;
            if self.pos == self.prefix.len() {
                self.prefix = Vec::new();
                self.pos = 0;
            }
            return Poll::Ready(Ok(()));
        }
        Pin::new(&mut self.inner).poll_read(cx, buf)
    }
}

impl<R: AsyncReadVectored + Unpin> AsyncReadVectored for PrefixedRead<R> {
    fn poll_read_vectored(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        vec: &mut [IoSliceMut<'_>],
    ) -> Poll<std::io::Result<usize>> {
        if self.pos < self.prefix.len() {
            let mut copied = 0;
            for slice in vec.iter_mut() {
                if self.pos >= self.prefix.len() {
                    break;
                }
                let take = (self.prefix.len() - self.pos).min(slice.len());
                if take > 0 {
                    slice[..take].copy_from_slice(&self.prefix[self.pos..self.pos + take]);
                    self.pos += take;
                    copied += take;
                }
            }
            if self.pos == self.prefix.len() {
                self.prefix = Vec::new();
                self.pos = 0;
            }
            if copied > 0 || vec.iter().all(|s| s.is_empty()) {
                return Poll::Ready(Ok(copied));
            }
        }
        Pin::new(&mut self.inner).poll_read_vectored(cx, vec)
    }
}

/// Result of an outgoing MSE/PE handshake.
#[allow(private_interfaces)]
pub struct MseStreams {
    pub read: BoxAsyncReadVectored,
    pub write: BoxAsyncWrite,
    pub is_encrypted: bool,
}

/// Result of an incoming MSE/PE or plaintext detection handshake.
#[allow(private_interfaces)]
pub struct IncomingHandshakeResult {
    pub read: BoxAsyncReadVectored,
    pub write: BoxAsyncWrite,
    pub matched_info_hash: Option<Id20>,
    pub is_encrypted: bool,
}

/// Initiates an outgoing MSE/PE handshake over an already-connected stream.
#[allow(private_interfaces)]
pub async fn initiate_outgoing_mse(
    mut read: BoxAsyncReadVectored,
    mut write: BoxAsyncWrite,
    info_hash: Id20,
    timeout: Duration,
) -> anyhow::Result<MseStreams> {
    tokio::time::timeout(timeout, async move {
        // 1. Generate 160-bit private key xa, compute ya = 2^xa mod P, send ya || PadA.
        let mut xa = [0u8; 20];
        rand::fill(&mut xa);
        let ya = modpow_768(&DH_GENERATOR, &xa);
        let pad_a_len = rand::rng().random_range(0usize..=OUTGOING_PAD_A_MAX);
        let mut step1 = vec![0u8; 96 + pad_a_len];
        step1[..96].copy_from_slice(&ya);
        if pad_a_len > 0 {
            rand::fill(&mut step1[96..]);
        }
        write
            .write_all(&step1)
            .await
            .context("MSE/PE: writing ya || PadA")?;
        write.flush().await.context("MSE/PE: flushing step 1")?;

        // 2. Read peer's 96-byte yb and compute shared secret s = yb^xa mod P.
        let mut yb = [0u8; 96];
        read.read_exact(&mut yb)
            .await
            .context("MSE/PE: reading yb")?;
        let s = modpow_768(&yb, &xa);

        // 3. Derive RC4 keys for outgoing encryption (keyA) and incoming decryption (keyB).
        let skey = &info_hash.0;
        let key_a = sha1_parts(&[b"keyA", &s, skey]);
        let key_b = sha1_parts(&[b"keyB", &s, skey]);
        let mut rc4_out = Rc4State::new(&key_a);
        let mut rc4_in = Rc4State::new(&key_b);

        // 4. Build encrypted block: VC(8) || crypto_provide(0x00000002 BE) || len(PadC)=0 || len(IA)=0.
        let mut enc_buf = [0u8; 16];
        enc_buf[8..12].copy_from_slice(&0x0000_0002u32.to_be_bytes());
        rc4_out.apply_keystream(&mut enc_buf);

        // 5. Compute req1 || req23 || enc_buf and send.
        let req1 = sha1_parts(&[b"req1", &s]);
        let req2 = sha1_parts(&[b"req2", skey]);
        let req3 = sha1_parts(&[b"req3", &s]);
        let req23 = xor_20(&req2, &req3);

        let mut step3 = [0u8; 56];
        step3[..20].copy_from_slice(&req1);
        step3[20..40].copy_from_slice(&req23);
        step3[40..56].copy_from_slice(&enc_buf);
        write
            .write_all(&step3)
            .await
            .context("MSE/PE: writing req1 || req23 || enc_buf")?;
        write.flush().await.context("MSE/PE: flushing step 3")?;

        // 6. Scan PadB (0..=512 bytes) + 8-byte encrypted VC one byte at a time after the first 8 bytes
        //    so we never over-read into the post-handshake payload.
        let mut scan = Vec::with_capacity(MAX_PAD_LEN + 8);
        let mut init_vc = [0u8; 8];
        read.read_exact(&mut init_vc)
            .await
            .context("MSE/PE: reading PadB / VC")?;
        scan.extend_from_slice(&init_vc);

        loop {
            let tail = &scan[scan.len() - 8..];
            let mut test_rc4 = rc4_in.clone();
            let mut candidate = [0u8; 8];
            candidate.copy_from_slice(tail);
            test_rc4.apply_keystream(&mut candidate);
            if candidate == [0u8; 8] {
                rc4_in = test_rc4;
                break;
            }
            if scan.len() >= MAX_PAD_LEN + 8 {
                bail!("MSE/PE: failed to synchronize on encrypted VC within 520 bytes");
            }
            let mut next = [0u8; 1];
            read.read_exact(&mut next)
                .await
                .context("MSE/PE: scanning PadB")?;
            scan.push(next[0]);
        }

        // 7. Read & decrypt crypto_select (4B) + len(PadD) (2B), then PadD.
        let mut sel_buf = [0u8; 6];
        read.read_exact(&mut sel_buf)
            .await
            .context("MSE/PE: reading crypto_select")?;
        rc4_in.apply_keystream(&mut sel_buf);

        let crypto_select = u32::from_be_bytes(sel_buf[0..4].try_into().unwrap());
        let pad_d_len = u16::from_be_bytes(sel_buf[4..6].try_into().unwrap()) as usize;
        if pad_d_len > MAX_PAD_LEN {
            bail!("MSE/PE: PadD length {pad_d_len} exceeds 512");
        }
        if pad_d_len > 0 {
            let mut pad_d = vec![0u8; pad_d_len];
            read.read_exact(&mut pad_d)
                .await
                .context("MSE/PE: reading PadD")?;
            rc4_in.apply_keystream(&mut pad_d);
        }

        // 8. Wrap streams according to selected crypto method.
        if crypto_select & 0x02 != 0 {
            Ok(MseStreams {
                read: Box::new(Rc4Read::new(read, rc4_in)),
                write: Box::new(Rc4Write::new(write, rc4_out)),
                is_encrypted: true,
            })
        } else if crypto_select & 0x01 != 0 {
            Ok(MseStreams {
                read,
                write,
                is_encrypted: false,
            })
        } else {
            bail!("MSE/PE: unsupported crypto_select 0x{crypto_select:08x}")
        }
    })
    .await
    .context("MSE/PE outgoing handshake timed out")?
}

/// Accepts an incoming peer stream, auto-detecting plaintext BitTorrent vs MSE/PE according to `mode`.
#[allow(private_interfaces)]
pub async fn accept_incoming_stream(
    mut read: BoxAsyncReadVectored,
    mut write: BoxAsyncWrite,
    mode: EncryptionMode,
    timeout: Duration,
    active_info_hashes: &[Id20],
) -> anyhow::Result<IncomingHandshakeResult> {
    if mode == EncryptionMode::Disable {
        return Ok(IncomingHandshakeResult {
            read,
            write,
            matched_info_hash: None,
            is_encrypted: false,
        });
    }

    tokio::time::timeout(timeout, async move {
        // Read first 20 bytes to distinguish BitTorrent plaintext handshake from MSE DH key.
        let mut first20 = [0u8; 20];
        read.read_exact(&mut first20)
            .await
            .context("MSE/PE: reading initial 20 bytes")?;

        if &first20 == b"\x13BitTorrent protocol" {
            if mode == EncryptionMode::Require {
                bail!("plaintext incoming connection rejected under EncryptionMode::Require");
            }
            return Ok(IncomingHandshakeResult {
                read: Box::new(PrefixedRead::new(first20.to_vec(), read)),
                write,
                matched_info_hash: None,
                is_encrypted: false,
            });
        }

        if active_info_hashes.is_empty() {
            bail!("no active torrents for incoming MSE/PE handshake");
        }

        // 3. Read remaining 76 bytes of ya, generate xb, compute yb and shared secret s.
        let mut ya = [0u8; 96];
        ya[..20].copy_from_slice(&first20);
        read.read_exact(&mut ya[20..])
            .await
            .context("MSE/PE: reading remaining ya bytes")?;

        let mut xb = [0u8; 20];
        rand::fill(&mut xb);
        let yb = modpow_768(&DH_GENERATOR, &xb);
        let s = modpow_768(&ya, &xb);

        let pad_b_len = rand::rng().random_range(0usize..=INCOMING_PAD_B_MAX);
        let mut step2 = vec![0u8; 96 + pad_b_len];
        step2[..96].copy_from_slice(&yb);
        if pad_b_len > 0 {
            rand::fill(&mut step2[96..]);
        }
        write
            .write_all(&step2)
            .await
            .context("MSE/PE: writing yb || PadB")?;
        write.flush().await.context("MSE/PE: flushing step 2")?;

        // 4. Scan incoming plaintext bytes (up to 512 + 20) for req1 = SHA1("req1" || s).
        let req1 = sha1_parts(&[b"req1", &s]);
        let mut scan = Vec::with_capacity(MAX_PAD_LEN + 20);
        let mut init_req = [0u8; 20];
        read.read_exact(&mut init_req)
            .await
            .context("MSE/PE: reading PadA / req1")?;
        scan.extend_from_slice(&init_req);

        loop {
            if &scan[scan.len() - 20..] == &req1 {
                break;
            }
            if scan.len() >= MAX_PAD_LEN + 20 {
                bail!("MSE/PE: failed to synchronize on req1 within 532 bytes");
            }
            let mut next = [0u8; 1];
            read.read_exact(&mut next)
                .await
                .context("MSE/PE: scanning PadA")?;
            scan.push(next[0]);
        }

        // 5. Read 20-byte req23_xor and match against active_info_hashes.
        let mut req23_xor = [0u8; 20];
        read.read_exact(&mut req23_xor)
            .await
            .context("MSE/PE: reading req23")?;
        let req3 = sha1_parts(&[b"req3", &s]);
        let target_req2 = xor_20(&req23_xor, &req3);

        let matched_hash = active_info_hashes
            .iter()
            .copied()
            .find(|h| sha1_parts(&[b"req2", &h.0]) == target_req2)
            .ok_or_else(|| anyhow::anyhow!("unknown info hash in incoming MSE/PE handshake"))?;

        // 6. Derive RC4 keys for incoming decryption (keyA) and outgoing encryption (keyB).
        let skey = &matched_hash.0;
        let key_a = sha1_parts(&[b"keyA", &s, skey]);
        let key_b = sha1_parts(&[b"keyB", &s, skey]);
        let mut rc4_in = Rc4State::new(&key_a);
        let mut rc4_out = Rc4State::new(&key_b);

        // 7. Read & decrypt VC(8) || crypto_provide(4) || len(PadC)(2), PadC, len(IA)(2), IA.
        let mut hdr = [0u8; 14];
        read.read_exact(&mut hdr)
            .await
            .context("MSE/PE: reading encrypted header")?;
        rc4_in.apply_keystream(&mut hdr);

        if hdr[0..8] != [0u8; 8] {
            bail!("MSE/PE: invalid VC in incoming handshake");
        }
        let crypto_provide = u32::from_be_bytes(hdr[8..12].try_into().unwrap());
        let pad_c_len = u16::from_be_bytes(hdr[12..14].try_into().unwrap()) as usize;
        if pad_c_len > MAX_PAD_LEN {
            bail!("MSE/PE: PadC length {pad_c_len} exceeds 512");
        }
        if pad_c_len > 0 {
            let mut pad_c = vec![0u8; pad_c_len];
            read.read_exact(&mut pad_c)
                .await
                .context("MSE/PE: reading PadC")?;
            rc4_in.apply_keystream(&mut pad_c);
        }

        let mut ia_len_buf = [0u8; 2];
        read.read_exact(&mut ia_len_buf)
            .await
            .context("MSE/PE: reading len(IA)")?;
        rc4_in.apply_keystream(&mut ia_len_buf);
        let ia_len = u16::from_be_bytes(ia_len_buf) as usize;
        let ia = if ia_len > 0 {
            let mut buf = vec![0u8; ia_len];
            read.read_exact(&mut buf)
                .await
                .context("MSE/PE: reading IA")?;
            rc4_in.apply_keystream(&mut buf);
            buf
        } else {
            Vec::new()
        };

        // 8. Choose crypto_select and send encrypted VC(8) || crypto_select(4) || len(PadD)=0(2).
        let crypto_select = if crypto_provide & 0x02 != 0 {
            0x02u32
        } else if (crypto_provide & 0x01 != 0) && mode != EncryptionMode::Require {
            0x01u32
        } else {
            bail!("MSE/PE: no acceptable crypto method in 0x{crypto_provide:08x}");
        };

        let mut resp = [0u8; 14];
        resp[8..12].copy_from_slice(&crypto_select.to_be_bytes());
        rc4_out.apply_keystream(&mut resp);
        write
            .write_all(&resp)
            .await
            .context("MSE/PE: writing response")?;
        write.flush().await.context("MSE/PE: flushing response")?;

        // 9. Wrap returned streams, prepending decrypted IA if non-empty.
        if crypto_select == 0x02 {
            let rc4_read: BoxAsyncReadVectored = Box::new(Rc4Read::new(read, rc4_in));
            let final_read: BoxAsyncReadVectored = if ia.is_empty() {
                rc4_read
            } else {
                Box::new(PrefixedRead::new(ia, rc4_read))
            };
            let final_write: BoxAsyncWrite = Box::new(Rc4Write::new(write, rc4_out));
            Ok(IncomingHandshakeResult {
                read: final_read,
                write: final_write,
                matched_info_hash: Some(matched_hash),
                is_encrypted: true,
            })
        } else {
            let final_read: BoxAsyncReadVectored = if ia.is_empty() {
                read
            } else {
                Box::new(PrefixedRead::new(ia, read))
            };
            Ok(IncomingHandshakeResult {
                read: final_read,
                write,
                matched_info_hash: Some(matched_hash),
                is_encrypted: false,
            })
        }
    })
    .await
    .context("MSE/PE incoming handshake timed out")?
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vectored_traits::AsyncReadVectoredIntoCompat;

    #[test]
    fn dh_768_commutes() {
        let mut a = [0u8; 20];
        let mut b = [0u8; 20];
        rand::fill(&mut a);
        rand::fill(&mut b);

        let pub_a = modpow_768(&DH_GENERATOR, &a);
        let pub_b = modpow_768(&DH_GENERATOR, &b);

        let shared_ab = modpow_768(&pub_b, &a);
        let shared_ba = modpow_768(&pub_a, &b);
        assert_eq!(shared_ab, shared_ba);
        assert_ne!(shared_ab, [0u8; 96]);
    }

    #[test]
    fn rc4_drop1024_roundtrip() {
        let key = b"storm-torrent-mse-key";
        let plaintext = b"BitTorrent MSE/PE RC4 drop-1024 roundtrip verification payload";

        let mut enc = Rc4State::new(key);
        let mut dec = Rc4State::new(key);
        let mut raw = Rc4State::new_raw(key);

        let mut ct_drop = plaintext.to_vec();
        enc.apply_keystream(&mut ct_drop);

        let mut ct_raw = plaintext.to_vec();
        raw.apply_keystream(&mut ct_raw);
        assert_ne!(ct_drop, ct_raw);

        dec.apply_keystream(&mut ct_drop);
        assert_eq!(ct_drop.as_slice(), plaintext);
    }

    #[tokio::test]
    async fn mse_outgoing_incoming_roundtrip_with_ia() {
        let info_hash = Id20([0x42; 20]);
        let timeout = Duration::from_secs(5);

        // 1. Standard initiate_outgoing_mse <-> accept_incoming_stream roundtrip.
        {
            let (client_stream, server_stream) = tokio::io::duplex(4096);
            let (c_r, c_w) = tokio::io::split(client_stream);
            let (s_r, s_w) = tokio::io::split(server_stream);

            let out_fut = initiate_outgoing_mse(
                Box::new(c_r.into_vectored_compat()),
                Box::new(c_w),
                info_hash,
                timeout,
            );
            let in_fut = accept_incoming_stream(
                Box::new(s_r.into_vectored_compat()),
                Box::new(s_w),
                EncryptionMode::Prefer,
                timeout,
                &[info_hash],
            );

            let (out_res, in_res) = tokio::join!(out_fut, in_fut);
            let mut client = out_res.expect("outgoing MSE should succeed");
            let mut server = in_res.expect("incoming MSE should succeed");

            assert!(client.is_encrypted);
            assert!(server.is_encrypted);
            assert_eq!(server.matched_info_hash, Some(info_hash));

            let msg_c2s = b"hello encrypted torrent peer";
            let msg_s2c = b"encrypted ack from peer";
            client.write.write_all(msg_c2s).await.unwrap();
            client.write.flush().await.unwrap();
            server.write.write_all(msg_s2c).await.unwrap();
            server.write.flush().await.unwrap();

            let mut buf1 = vec![0u8; msg_c2s.len()];
            server.read.read_exact(&mut buf1).await.unwrap();
            assert_eq!(&buf1, msg_c2s);

            let mut buf2 = vec![0u8; msg_s2c.len()];
            client.read.read_exact(&mut buf2).await.unwrap();
            assert_eq!(&buf2, msg_s2c);
        }

        // 2. Incoming MSE with non-empty IA (e.g. bundled 68-byte BT handshake) + PadC.
        {
            let (client_stream, server_stream) = tokio::io::duplex(4096);
            let (mut c_r, mut c_w) = tokio::io::split(client_stream);
            let (s_r, s_w) = tokio::io::split(server_stream);

            let mut bt_hs = Vec::with_capacity(68);
            bt_hs.push(19);
            bt_hs.extend_from_slice(b"BitTorrent protocol");
            bt_hs.extend_from_slice(&[0u8; 8]);
            bt_hs.extend_from_slice(&info_hash.0);
            bt_hs.extend_from_slice(&[0x99u8; 20]);
            let trailing_msg = b"bitfield-after-ia";

            let peer_fut = async move {
                let mut xa = [0u8; 20];
                rand::fill(&mut xa);
                let ya = modpow_768(&DH_GENERATOR, &xa);
                c_w.write_all(&ya).await.unwrap();
                c_w.flush().await.unwrap();

                let mut yb = [0u8; 96];
                c_r.read_exact(&mut yb).await.unwrap();
                let s = modpow_768(&yb, &xa);

                let skey = &info_hash.0;
                let mut rc4_out = Rc4State::new(&sha1_parts(&[b"keyA", &s, skey]));
                let mut rc4_in = Rc4State::new(&sha1_parts(&[b"keyB", &s, skey]));

                let req1 = sha1_parts(&[b"req1", &s]);
                let req2 = sha1_parts(&[b"req2", skey]);
                let req3 = sha1_parts(&[b"req3", &s]);
                let req23 = xor_20(&req2, &req3);

                let mut payload = Vec::new();
                payload.extend_from_slice(&[0u8; 8]); // VC
                payload.extend_from_slice(&0x0000_0003u32.to_be_bytes()); // crypto_provide = plain | RC4
                payload.extend_from_slice(&4u16.to_be_bytes()); // len(PadC) = 4
                payload.extend_from_slice(&[0x11, 0x22, 0x33, 0x44]); // PadC
                payload.extend_from_slice(&u16::try_from(bt_hs.len()).unwrap().to_be_bytes()); // len(IA)
                payload.extend_from_slice(&bt_hs); // IA
                rc4_out.apply_keystream(&mut payload);

                c_w.write_all(&req1).await.unwrap();
                c_w.write_all(&req23).await.unwrap();
                c_w.write_all(&payload).await.unwrap();
                c_w.flush().await.unwrap();

                // Drain response VC(8) + crypto_select(4) + len(PadD)=0(2)
                let mut resp = [0u8; 14];
                c_r.read_exact(&mut resp).await.unwrap();
                rc4_in.apply_keystream(&mut resp);
                assert_eq!(&resp[0..8], &[0u8; 8]);
                assert_eq!(
                    u32::from_be_bytes(resp[8..12].try_into().unwrap()),
                    0x0000_0002
                );

                // Send encrypted trailing payload after IA.
                let mut enc_tail = trailing_msg.to_vec();
                rc4_out.apply_keystream(&mut enc_tail);
                c_w.write_all(&enc_tail).await.unwrap();
                c_w.flush().await.unwrap();
            };

            let server_fut = accept_incoming_stream(
                Box::new(s_r.into_vectored_compat()),
                Box::new(s_w),
                EncryptionMode::Require,
                timeout,
                &[info_hash],
            );

            let ((), server_res) = tokio::join!(peer_fut, server_fut);
            let mut server = server_res.expect("incoming MSE with IA should succeed");
            assert!(server.is_encrypted);
            assert_eq!(server.matched_info_hash, Some(info_hash));

            let mut got_hs = vec![0u8; 68];
            server.read.read_exact(&mut got_hs).await.unwrap();
            assert_eq!(&got_hs[..20], b"\x13BitTorrent protocol");
            assert_eq!(&got_hs[28..48], &info_hash.0);
            assert_eq!(&got_hs[48..68], &[0x99u8; 20]);

            let mut got_tail = vec![0u8; trailing_msg.len()];
            server.read.read_exact(&mut got_tail).await.unwrap();
            assert_eq!(&got_tail, trailing_msg);
        }
    }

    #[tokio::test]
    async fn mse_accept_detects_plaintext_and_rejects_under_require() {
        let info_hash = Id20([0x77; 20]);
        let timeout = Duration::from_secs(5);

        let mut bt_hs = Vec::with_capacity(68);
        bt_hs.push(19);
        bt_hs.extend_from_slice(b"BitTorrent protocol");
        bt_hs.extend_from_slice(&[0u8; 8]);
        bt_hs.extend_from_slice(&info_hash.0);
        bt_hs.extend_from_slice(&[0x55u8; 20]);

        // Under Prefer, plaintext is accepted with PrefixedRead replaying first 20 bytes.
        {
            let (client_stream, server_stream) = tokio::io::duplex(4096);
            let (_c_r, mut c_w) = tokio::io::split(client_stream);
            let (s_r, s_w) = tokio::io::split(server_stream);

            let hs_clone = bt_hs.clone();
            let writer = async move {
                c_w.write_all(&hs_clone).await.unwrap();
                c_w.flush().await.unwrap();
            };
            let reader = accept_incoming_stream(
                Box::new(s_r.into_vectored_compat()),
                Box::new(s_w),
                EncryptionMode::Prefer,
                timeout,
                &[info_hash],
            );

            let ((), res) = tokio::join!(writer, reader);
            let mut accepted = res.expect("plaintext should be accepted under Prefer");
            assert!(!accepted.is_encrypted);
            assert_eq!(accepted.matched_info_hash, None);

            let mut full = vec![0u8; 68];
            accepted.read.read_exact(&mut full).await.unwrap();
            assert_eq!(full, bt_hs);
        }

        // Under Require, plaintext is rejected.
        {
            let (client_stream, server_stream) = tokio::io::duplex(4096);
            let (_c_r, mut c_w) = tokio::io::split(client_stream);
            let (s_r, s_w) = tokio::io::split(server_stream);

            let hs_clone = bt_hs.clone();
            let writer = async move {
                let _ = c_w.write_all(&hs_clone).await;
                let _ = c_w.flush().await;
            };
            let reader = accept_incoming_stream(
                Box::new(s_r.into_vectored_compat()),
                Box::new(s_w),
                EncryptionMode::Require,
                timeout,
                &[info_hash],
            );

            let ((), res) = tokio::join!(writer, reader);
            assert!(res.is_err(), "plaintext must be rejected under Require");
        }
    }
}
