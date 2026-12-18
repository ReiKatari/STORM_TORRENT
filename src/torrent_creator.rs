#![allow(dead_code)]

use std::collections::{BTreeMap, HashSet};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};
use std::time::Duration;

use anyhow::{anyhow, bail, Context, Result};
use chrono::Utc;
use windows_sys::Win32::Foundation::GetLastError;
use windows_sys::Win32::Storage::FileSystem::{
    MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH,
};

use crate::models::{CreateTorrentProgress, CreateTorrentRequest};
use crate::storage;

const MIN_PIECE_LENGTH: u32 = 16 * 1024; // 16 KiB
const MAX_PIECE_LENGTH: u32 = 64 * 1024 * 1024; // 64 MiB
const TARGET_MAX_PIECES: u64 = 1500;
const READ_BUF_SIZE: usize = 64 * 1024;

/// Pure Rust FIPS 180-4 SHA-1 streaming hasher (zero external dependencies).
#[derive(Clone)]
pub struct Sha1 {
    state: [u32; 5],
    block: [u8; 64],
    block_len: usize,
    total_len_bytes: u64,
}

impl Sha1 {
    pub fn new() -> Self {
        Self {
            state: [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0],
            block: [0u8; 64],
            block_len: 0,
            total_len_bytes: 0,
        }
    }

    pub fn update(&mut self, mut data: &[u8]) {
        self.total_len_bytes = self.total_len_bytes.wrapping_add(data.len() as u64);

        if self.block_len > 0 {
            let need = 64 - self.block_len;
            if data.len() < need {
                self.block[self.block_len..self.block_len + data.len()].copy_from_slice(data);
                self.block_len += data.len();
                return;
            }
            self.block[self.block_len..64].copy_from_slice(&data[..need]);
            let full_block = self.block;
            self.compress(&full_block);
            self.block_len = 0;
            data = &data[need..];
        }

        while data.len() >= 64 {
            let mut chunk = [0u8; 64];
            chunk.copy_from_slice(&data[..64]);
            self.compress(&chunk);
            data = &data[64..];
        }

        if !data.is_empty() {
            self.block[..data.len()].copy_from_slice(data);
            self.block_len = data.len();
        }
    }

    pub fn finalize(mut self) -> [u8; 20] {
        let total_bits = self.total_len_bytes.wrapping_mul(8);
        self.block[self.block_len] = 0x80;
        self.block_len += 1;

        if self.block_len > 56 {
            for b in &mut self.block[self.block_len..64] {
                *b = 0;
            }
            let full_block = self.block;
            self.compress(&full_block);
            self.block_len = 0;
        }

        for b in &mut self.block[self.block_len..56] {
            *b = 0;
        }
        self.block[56..64].copy_from_slice(&total_bits.to_be_bytes());
        let final_block = self.block;
        self.compress(&final_block);

        let mut out = [0u8; 20];
        for (i, word) in self.state.iter().enumerate() {
            out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
        }
        out
    }

    fn compress(&mut self, chunk: &[u8; 64]) {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }

        let [mut a, mut b, mut c, mut d, mut e] = self.state;

        for (i, &wi) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5A827999u32),
                20..=39 => (b ^ c ^ d, 0x6ED9EBA1u32),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1BBCDCu32),
                _ => (b ^ c ^ d, 0xCA62C1D6u32),
            };
            let temp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(wi);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
        }

        self.state[0] = self.state[0].wrapping_add(a);
        self.state[1] = self.state[1].wrapping_add(b);
        self.state[2] = self.state[2].wrapping_add(c);
        self.state[3] = self.state[3].wrapping_add(d);
        self.state[4] = self.state[4].wrapping_add(e);
    }
}

impl Default for Sha1 {
    fn default() -> Self {
        Self::new()
    }
}

pub fn sha1_digest(data: &[u8]) -> [u8; 20] {
    let mut hasher = Sha1::new();
    hasher.update(data);
    hasher.finalize()
}

pub fn hex_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0F) as usize] as char);
    }
    out
}

/// Canonical BEP-3 Bencode value (`BTreeMap` guarantees strict byte-lexicographical dict key order).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BencodeValue {
    Int(i64),
    Bytes(Vec<u8>),
    List(Vec<BencodeValue>),
    Dict(BTreeMap<Vec<u8>, BencodeValue>),
}

impl BencodeValue {
    pub fn from_str(s: &str) -> Self {
        Self::Bytes(s.as_bytes().to_vec())
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        self.encode_into(&mut out);
        out
    }

    fn encode_into(&self, out: &mut Vec<u8>) {
        match self {
            BencodeValue::Int(n) => {
                out.push(b'i');
                out.extend_from_slice(n.to_string().as_bytes());
                out.push(b'e');
            }
            BencodeValue::Bytes(bytes) => {
                out.extend_from_slice(bytes.len().to_string().as_bytes());
                out.push(b':');
                out.extend_from_slice(bytes);
            }
            BencodeValue::List(items) => {
                out.push(b'l');
                for item in items {
                    item.encode_into(out);
                }
                out.push(b'e');
            }
            BencodeValue::Dict(map) => {
                out.push(b'd');
                for (k, v) in map {
                    out.extend_from_slice(k.len().to_string().as_bytes());
                    out.push(b':');
                    out.extend_from_slice(k);
                    v.encode_into(out);
                }
                out.push(b'e');
            }
        }
    }
}

pub fn choose_piece_length(total_bytes: u64, requested: u32) -> u32 {
    if requested > 0 {
        let clamped = requested.clamp(MIN_PIECE_LENGTH, MAX_PIECE_LENGTH);
        return clamped.next_power_of_two().min(MAX_PIECE_LENGTH);
    }
    let mut piece = MIN_PIECE_LENGTH;
    while piece < MAX_PIECE_LENGTH && (total_bytes / piece as u64) > TARGET_MAX_PIECES {
        piece <<= 1;
    }
    piece
}

struct CollectedFile {
    path: PathBuf,
    relative_components: Vec<String>,
    size: u64,
}

fn collect_directory_files(
    dir: &Path,
    prefix: &[String],
    out: &mut Vec<CollectedFile>,
) -> Result<()> {
    let long_dir = storage::to_long_path(dir);
    let entries = match fs::read_dir(&long_dir) {
        Ok(rd) => rd,
        Err(_) => return Ok(()),
    };

    let mut subdirs: Vec<(String, PathBuf)> = Vec::new();
    let mut files: Vec<CollectedFile> = Vec::new();

    for entry in entries.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_symlink() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if name.is_empty() {
            continue;
        }
        let full_path = entry.path();
        if file_type.is_dir() {
            subdirs.push((name, full_path));
        } else if file_type.is_file() {
            let long_file = storage::to_long_path(&full_path);
            let Ok(meta) = fs::metadata(&long_file) else {
                continue;
            };
            let size = meta.len();
            if size == 0 {
                continue;
            }
            if File::open(&long_file).is_err() {
                continue;
            }
            let mut comps = prefix.to_vec();
            comps.push(name);
            files.push(CollectedFile {
                path: full_path,
                relative_components: comps,
                size,
            });
        }
    }

    files.sort_by(|a, b| a.relative_components.cmp(&b.relative_components));
    out.extend(files);

    subdirs.sort_by(|a, b| a.0.cmp(&b.0));
    for (dir_name, subdir_path) in subdirs {
        let mut next_prefix = prefix.to_vec();
        next_prefix.push(dir_name);
        collect_directory_files(&subdir_path, &next_prefix, out)?;
    }

    Ok(())
}

fn clean_dedup_urls(raw: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for item in raw {
        let trimmed = item.trim();
        if trimmed.is_empty() {
            continue;
        }
        if seen.insert(trimmed.to_string()) {
            out.push(trimmed.to_string());
        }
    }
    out
}

fn resolve_output_path(source: &Path, torrent_name: &str, requested_output: &str) -> PathBuf {
    let trimmed = requested_output.trim();
    if trimmed.is_empty() {
        let parent = source.parent().unwrap_or_else(|| Path::new("."));
        return parent.join(format!("{torrent_name}.torrent"));
    }
    let out = PathBuf::from(trimmed);
    if out.is_dir() {
        return out.join(format!("{torrent_name}.torrent"));
    }
    out
}

fn update_progress(
    progress: &Option<Arc<RwLock<CreateTorrentProgress>>>,
    update: impl FnOnce(&mut CreateTorrentProgress),
) {
    if let Some(lock) = progress {
        if let Ok(mut guard) = lock.write() {
            update(&mut guard);
        }
    }
}

/// Creates a standard BEP-3/BEP-12/BEP-19/BEP-27 `.torrent` file with live per-piece progress reporting.
/// Returns `(info_hash_hex, output_path, encoded_torrent_bytes)`.
pub fn create_torrent(
    req: &CreateTorrentRequest,
    progress: Option<Arc<RwLock<CreateTorrentProgress>>>,
) -> Result<(String, PathBuf, Vec<u8>)> {
    create_torrent_with_cancel(req, progress, None)
}

/// Same as `create_torrent`, with optional cancellation flag checked on every read chunk.
pub fn create_torrent_with_cancel(
    req: &CreateTorrentRequest,
    progress: Option<Arc<RwLock<CreateTorrentProgress>>>,
    cancel: Option<&AtomicBool>,
) -> Result<(String, PathBuf, Vec<u8>)> {
    let result = create_torrent_inner(req, &progress, cancel);
    if let Err(ref err) = result {
        let msg = err.to_string();
        update_progress(&progress, |p| {
            p.active = false;
            p.done = false;
            p.error = Some(msg);
        });
    }
    result
}

fn create_torrent_inner(
    req: &CreateTorrentRequest,
    progress: &Option<Arc<RwLock<CreateTorrentProgress>>>,
    cancel: Option<&AtomicBool>,
) -> Result<(String, PathBuf, Vec<u8>)> {
    let source_str = req.source_path.trim();
    if source_str.is_empty() {
        bail!("Source path is empty");
    }

    let source_path = PathBuf::from(source_str);
    let long_source = storage::to_long_path(&source_path);
    let meta = fs::metadata(&long_source)
        .with_context(|| format!("Source path does not exist or is unreadable: {source_str}"))?;

    let is_single_file = meta.is_file();
    if !is_single_file && !meta.is_dir() {
        bail!("Source path must be a regular file or directory");
    }

    let default_name = source_path
        .file_name()
        .and_then(|s| s.to_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("torrent")
        .to_string();

    let torrent_name = req
        .name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .unwrap_or(default_name);

    let output_path = resolve_output_path(&source_path, &torrent_name, &req.output_path);

    let files = if is_single_file {
        let size = meta.len();
        if size == 0 {
            bail!("Source file is empty (0 bytes)");
        }
        vec![CollectedFile {
            path: source_path.clone(),
            relative_components: vec![torrent_name.clone()],
            size,
        }]
    } else {
        let mut collected = Vec::new();
        collect_directory_files(&source_path, &[], &mut collected)?;
        collected.sort_by(|a, b| a.relative_components.cmp(&b.relative_components));
        if collected.is_empty() {
            bail!("Source directory contains no readable non-empty files");
        }
        collected
    };

    let total_bytes: u64 = files.iter().try_fold(0u64, |acc, f| {
        acc.checked_add(f.size)
            .ok_or_else(|| anyhow!("Total torrent size overflow"))
    })?;
    if total_bytes == 0 {
        bail!("Source contains 0 bytes of data");
    }

    let piece_length = choose_piece_length(total_bytes, req.piece_length);
    let piece_len_u64 = piece_length as u64;
    let total_pieces = total_bytes.div_ceil(piece_len_u64) as usize;

    update_progress(progress, |p| {
        p.active = true;
        p.done = false;
        p.progress = 0.0;
        p.pieces_hashed = 0;
        p.total_pieces = total_pieces;
        p.output_path = output_path.to_string_lossy().to_string();
        p.info_hash.clear();
        p.error = None;
    });

    let mut pieces = Vec::with_capacity(total_pieces * 20);
    let mut hasher = Sha1::new();
    let mut in_piece_bytes: u64 = 0;
    let mut pieces_hashed: usize = 0;
    let mut read_buf = vec![0u8; READ_BUF_SIZE];

    for file_entry in &files {
        let long_file = storage::to_long_path(&file_entry.path);
        let mut reader = File::open(&long_file)
            .with_context(|| format!("Failed to open {}", file_entry.path.display()))?;
        let mut file_bytes_read: u64 = 0;

        loop {
            if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
                bail!("Torrent creation cancelled");
            }
            let n = reader
                .read(&mut read_buf)
                .with_context(|| format!("Failed reading {}", file_entry.path.display()))?;
            if n == 0 {
                break;
            }
            file_bytes_read += n as u64;

            let mut offset = 0usize;
            while offset < n {
                let remaining_in_piece = (piece_len_u64 - in_piece_bytes) as usize;
                let take = (n - offset).min(remaining_in_piece);
                hasher.update(&read_buf[offset..offset + take]);
                in_piece_bytes += take as u64;
                offset += take;

                if in_piece_bytes == piece_len_u64 {
                    let digest = hasher.finalize();
                    pieces.extend_from_slice(&digest);
                    hasher = Sha1::new();
                    in_piece_bytes = 0;
                    pieces_hashed += 1;

                    let pct = (pieces_hashed as f64 / total_pieces.max(1) as f64).min(1.0);
                    update_progress(progress, |p| {
                        p.pieces_hashed = pieces_hashed;
                        p.progress = pct;
                    });
                }
            }
        }

        if file_bytes_read != file_entry.size {
            bail!(
                "File size changed while hashing {} (expected {} bytes, read {} bytes)",
                file_entry.path.display(),
                file_entry.size,
                file_bytes_read
            );
        }
    }

    if in_piece_bytes > 0 {
        let digest = hasher.finalize();
        pieces.extend_from_slice(&digest);
        pieces_hashed += 1;
        update_progress(progress, |p| {
            p.pieces_hashed = pieces_hashed;
            p.progress = 1.0;
        });
    }

    if pieces.len() != total_pieces * 20 {
        bail!(
            "Piece hash count mismatch (expected {} bytes, got {})",
            total_pieces * 20,
            pieces.len()
        );
    }

    // Build canonical BEP-3 info dictionary
    let mut info_dict: BTreeMap<Vec<u8>, BencodeValue> = BTreeMap::new();
    info_dict.insert(b"name".to_vec(), BencodeValue::from_str(&torrent_name));
    info_dict.insert(
        b"piece length".to_vec(),
        BencodeValue::Int(piece_length as i64),
    );
    info_dict.insert(b"pieces".to_vec(), BencodeValue::Bytes(pieces));
    if req.private {
        info_dict.insert(b"private".to_vec(), BencodeValue::Int(1));
    }

    if is_single_file {
        info_dict.insert(b"length".to_vec(), BencodeValue::Int(total_bytes as i64));
    } else {
        let mut file_dicts = Vec::with_capacity(files.len());
        for f in &files {
            let mut fdict: BTreeMap<Vec<u8>, BencodeValue> = BTreeMap::new();
            fdict.insert(b"length".to_vec(), BencodeValue::Int(f.size as i64));
            let path_items = f
                .relative_components
                .iter()
                .map(|c| BencodeValue::from_str(c))
                .collect();
            fdict.insert(b"path".to_vec(), BencodeValue::List(path_items));
            file_dicts.push(BencodeValue::Dict(fdict));
        }
        info_dict.insert(b"files".to_vec(), BencodeValue::List(file_dicts));
    }

    let info_val = BencodeValue::Dict(info_dict);
    let info_bytes = info_val.encode();
    let info_hash = hex_lower(&sha1_digest(&info_bytes));

    // Build top-level metainfo dictionary
    let mut root_dict: BTreeMap<Vec<u8>, BencodeValue> = BTreeMap::new();

    let trackers = clean_dedup_urls(&req.trackers);
    if let Some(first_tracker) = trackers.first() {
        root_dict.insert(
            b"announce".to_vec(),
            BencodeValue::from_str(first_tracker),
        );
        let tiers: Vec<BencodeValue> = trackers
            .iter()
            .map(|t| BencodeValue::List(vec![BencodeValue::from_str(t)]))
            .collect();
        root_dict.insert(b"announce-list".to_vec(), BencodeValue::List(tiers));
    }

    let comment = req.comment.trim();
    if !comment.is_empty() {
        root_dict.insert(b"comment".to_vec(), BencodeValue::from_str(comment));
    }

    let created_by = format!("STORM TORRENT {}", env!("CARGO_PKG_VERSION"));
    root_dict.insert(b"created by".to_vec(), BencodeValue::from_str(&created_by));
    root_dict.insert(
        b"creation date".to_vec(),
        BencodeValue::Int(Utc::now().timestamp()),
    );
    root_dict.insert(b"encoding".to_vec(), BencodeValue::from_str("UTF-8"));
    root_dict.insert(b"info".to_vec(), info_val);

    let web_seeds = clean_dedup_urls(&req.web_seeds);
    if web_seeds.len() == 1 {
        root_dict.insert(
            b"url-list".to_vec(),
            BencodeValue::from_str(&web_seeds[0]),
        );
    } else if web_seeds.len() > 1 {
        let list = web_seeds
            .iter()
            .map(|u| BencodeValue::from_str(u))
            .collect();
        root_dict.insert(b"url-list".to_vec(), BencodeValue::List(list));
    }

    let torrent_bytes = BencodeValue::Dict(root_dict).encode();
    write_bytes_atomic(&output_path, &torrent_bytes)
        .map_err(|e| anyhow!("Failed writing .torrent file: {e}"))?;

    let out_str = output_path.to_string_lossy().to_string();
    update_progress(progress, |p| {
        p.active = false;
        p.done = true;
        p.progress = 1.0;
        p.pieces_hashed = total_pieces;
        p.total_pieces = total_pieces;
        p.output_path = out_str;
        p.info_hash = info_hash.clone();
        p.error = None;
    });

    Ok((info_hash, output_path, torrent_bytes))
}

fn append_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut os = path.as_os_str().to_os_string();
    os.push(suffix);
    PathBuf::from(os)
}

fn path_to_wide(path: &Path) -> Vec<u16> {
    path.as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

fn write_bytes_atomic(path: &Path, bytes: &[u8]) -> std::result::Result<(), String> {
    let long_dst = storage::to_long_path(path);
    if let Some(parent) = long_dst.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed to create dir: {e}"))?;
    }
    let tmp = append_suffix(&long_dst, ".tmp");
    {
        let mut file =
            File::create(&tmp).map_err(|e| format!("Failed to create temp file: {e}"))?;
        file.write_all(bytes)
            .map_err(|e| format!("Failed to write temp file: {e}"))?;
        file.sync_all()
            .map_err(|e| format!("Failed to sync temp file: {e}"))?;
    }
    let src_w = path_to_wide(&tmp);
    let dst_w = path_to_wide(&long_dst);
    let flags = MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH;
    let delays_ms = [0u64, 25, 60, 120, 240];
    let mut last_err = 0u32;

    for delay in delays_ms {
        if delay > 0 {
            std::thread::sleep(Duration::from_millis(delay));
        }
        let ok = unsafe { MoveFileExW(src_w.as_ptr(), dst_w.as_ptr(), flags) };
        if ok != 0 {
            return Ok(());
        }
        last_err = unsafe { GetLastError() };
        if last_err != 5 && last_err != 32 && last_err != 33 {
            break;
        }
    }
    Err(format!(
        "MoveFileExW failed ({} -> {}): win32 error {last_err}",
        tmp.display(),
        long_dst.display()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TempDirGuard(PathBuf);

    impl TempDirGuard {
        fn new(label: &str) -> Self {
            let unique = format!(
                "storm_creator_test_{}_{}_{}",
                label,
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos()
            );
            let dir = std::env::temp_dir().join(unique);
            fs::create_dir_all(&dir).expect("create temp dir");
            Self(dir)
        }
    }

    impl Drop for TempDirGuard {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// Minimal bencode decoder used in tests to verify emitted `.torrent` structure & exact raw `info` slice.
    fn decode_bencode(data: &[u8]) -> (BencodeValue, usize) {
        match data[0] {
            b'i' => {
                let end = data.iter().position(|&b| b == b'e').expect("int end");
                let s = std::str::from_utf8(&data[1..end]).expect("int utf8");
                (BencodeValue::Int(s.parse::<i64>().expect("int parse")), end + 1)
            }
            b'l' => {
                let mut pos = 1;
                let mut items = Vec::new();
                while data[pos] != b'e' {
                    let (v, used) = decode_bencode(&data[pos..]);
                    items.push(v);
                    pos += used;
                }
                (BencodeValue::List(items), pos + 1)
            }
            b'd' => {
                let mut pos = 1;
                let mut map = BTreeMap::new();
                while data[pos] != b'e' {
                    let (k_val, k_used) = decode_bencode(&data[pos..]);
                    pos += k_used;
                    let key = match k_val {
                        BencodeValue::Bytes(b) => b,
                        _ => panic!("dict key must be bytes"),
                    };
                    let (v, v_used) = decode_bencode(&data[pos..]);
                    pos += v_used;
                    map.insert(key, v);
                }
                (BencodeValue::Dict(map), pos + 1)
            }
            b'0'..=b'9' => {
                let colon = data.iter().position(|&b| b == b':').expect("bytes colon");
                let len: usize = std::str::from_utf8(&data[..colon])
                    .expect("len utf8")
                    .parse()
                    .expect("len parse");
                let start = colon + 1;
                let end = start + len;
                (BencodeValue::Bytes(data[start..end].to_vec()), end)
            }
            other => panic!("unexpected bencode token: {other}"),
        }
    }

    fn extract_raw_info_slice(torrent_bytes: &[u8]) -> &[u8] {
        assert_eq!(torrent_bytes[0], b'd');
        let mut pos = 1;
        while torrent_bytes[pos] != b'e' {
            let (k_val, k_used) = decode_bencode(&torrent_bytes[pos..]);
            pos += k_used;
            let val_start = pos;
            let (_, v_used) = decode_bencode(&torrent_bytes[pos..]);
            pos += v_used;
            if let BencodeValue::Bytes(k) = k_val {
                if k == b"info" {
                    return &torrent_bytes[val_start..pos];
                }
            }
        }
        panic!("info dictionary not found");
    }

    #[test]
    fn sha1_matches_fips_180_4_test_vectors() {
        assert_eq!(
            hex_lower(&sha1_digest(b"")),
            "da39a3ee5e6b4b0d3255bfef95601890afd80709"
        );
        assert_eq!(
            hex_lower(&sha1_digest(b"abc")),
            "a9993e364706816aba3e25717850c26c9cd0d89d"
        );
        assert_eq!(
            hex_lower(&sha1_digest(
                b"The quick brown fox jumps over the lazy dog"
            )),
            "2fd4e1c67a2d28fced849ee1bb76e7391b93eb12"
        );
        assert_eq!(
            hex_lower(&sha1_digest(
                b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"
            )),
            "84983e441c3bd26ebaae4aa1f95129e5e54670f1"
        );

        // Streaming chunked update must equal single-shot digest
        let msg = b"The quick brown fox jumps over the lazy dog";
        let mut h = Sha1::new();
        for chunk in msg.chunks(5) {
            h.update(chunk);
        }
        assert_eq!(
            hex_lower(&h.finalize()),
            "2fd4e1c67a2d28fced849ee1bb76e7391b93eb12"
        );
    }

    #[test]
    fn piece_length_auto_selection_targets_standard_ranges() {
        assert_eq!(choose_piece_length(100 * 1024, 0), 16 * 1024);
        assert_eq!(choose_piece_length(1024 * 1024 * 1024, 0), 1024 * 1024);
        assert_eq!(
            choose_piece_length(100 * 1024 * 1024 * 1024, 0),
            MAX_PIECE_LENGTH
        );
        assert_eq!(choose_piece_length(1024, 256 * 1024), 256 * 1024);
    }

    #[test]
    fn create_single_file_torrent_private_with_trackers_and_web_seeds() {
        let dir = TempDirGuard::new("single_file");
        let src_file = dir.0.join("sample.bin");
        let out_file = dir.0.join("sample.torrent");

        // 40 KiB -> with 16 KiB piece length = 3 pieces (16K + 16K + 8K)
        let payload: Vec<u8> = (0..(40 * 1024)).map(|i| (i % 251) as u8).collect();
        fs::write(&src_file, &payload).expect("write payload");

        let progress = Arc::new(RwLock::new(CreateTorrentProgress::default()));
        let req = CreateTorrentRequest {
            source_path: src_file.to_string_lossy().to_string(),
            output_path: out_file.to_string_lossy().to_string(),
            name: Some("StormSample.bin".to_string()),
            piece_length: 16 * 1024,
            trackers: vec![
                "udp://tracker.opentrackr.org:1337/announce".to_string(),
                "https://tracker.tamersunion.org:443/announce".to_string(),
            ],
            web_seeds: vec![
                "https://cdn1.example.com/files/".to_string(),
                "https://cdn2.example.com/files/".to_string(),
            ],
            comment: "Created by unit test".to_string(),
            private: true,
            ..Default::default()
        };

        let (info_hash, written_path, bytes) =
            create_torrent(&req, Some(progress.clone())).expect("create single-file torrent");
        assert_eq!(written_path, out_file);
        assert_eq!(fs::read(&out_file).expect("read written file"), bytes);

        // Verify exact info_hash from raw encoded info dictionary bytes
        let raw_info = extract_raw_info_slice(&bytes);
        assert_eq!(info_hash, hex_lower(&sha1_digest(raw_info)));
        assert_eq!(info_hash.len(), 40);

        // Decode full bencode and validate all BEP fields
        let (root_val, consumed) = decode_bencode(&bytes);
        assert_eq!(consumed, bytes.len());
        let BencodeValue::Dict(root) = root_val else {
            panic!("root must be dict");
        };

        assert_eq!(
            root.get(b"announce".as_slice()),
            Some(&BencodeValue::from_str(
                "udp://tracker.opentrackr.org:1337/announce"
            ))
        );
        assert_eq!(
            root.get(b"comment".as_slice()),
            Some(&BencodeValue::from_str("Created by unit test"))
        );
        assert_eq!(
            root.get(b"created by".as_slice()),
            Some(&BencodeValue::from_str(&format!("STORM TORRENT {}", env!("CARGO_PKG_VERSION"))))
        );
        assert!(matches!(
            root.get(b"creation date".as_slice()),
            Some(BencodeValue::Int(ts)) if *ts > 1_700_000_000
        ));
        assert!(matches!(
            root.get(b"announce-list".as_slice()),
            Some(BencodeValue::List(tiers)) if tiers.len() == 2
        ));
        assert!(matches!(
            root.get(b"url-list".as_slice()),
            Some(BencodeValue::List(seeds)) if seeds.len() == 2
        ));

        let Some(BencodeValue::Dict(info)) = root.get(b"info".as_slice()) else {
            panic!("info must be dict");
        };
        assert_eq!(
            info.get(b"name".as_slice()),
            Some(&BencodeValue::from_str("StormSample.bin"))
        );
        assert_eq!(
            info.get(b"length".as_slice()),
            Some(&BencodeValue::Int(payload.len() as i64))
        );
        assert_eq!(
            info.get(b"piece length".as_slice()),
            Some(&BencodeValue::Int(16 * 1024))
        );
        assert_eq!(
            info.get(b"private".as_slice()),
            Some(&BencodeValue::Int(1))
        );

        let Some(BencodeValue::Bytes(pieces)) = info.get(b"pieces".as_slice()) else {
            panic!("pieces must be bytes");
        };
        assert_eq!(pieces.len(), 3 * 20);
        assert_eq!(&pieces[0..20], &sha1_digest(&payload[0..16384]));
        assert_eq!(&pieces[20..40], &sha1_digest(&payload[16384..32768]));
        assert_eq!(&pieces[40..60], &sha1_digest(&payload[32768..]));

        let prog = progress.read().unwrap();
        assert!(!prog.active);
        assert!(prog.done);
        assert_eq!(prog.pieces_hashed, 3);
        assert_eq!(prog.total_pieces, 3);
        assert_eq!(prog.info_hash, info_hash);
        assert!(prog.error.is_none());
    }

    #[test]
    fn create_multi_file_torrent_sorted_paths_and_skips_empty_files() {
        let dir = TempDirGuard::new("multi_file");
        let root_folder = dir.0.join("MyPack");
        let sub_a = root_folder.join("a_sub");
        let sub_b = root_folder.join("b_sub");
        fs::create_dir_all(&sub_a).unwrap();
        fs::create_dir_all(&sub_b).unwrap();

        let data_root = vec![0x11u8; 10_000];
        let data_a = vec![0x22u8; 12_000];
        let data_b = vec![0x33u8; 14_000];
        fs::write(root_folder.join("readme.txt"), &data_root).unwrap();
        fs::write(root_folder.join("empty.tmp"), b"").unwrap(); // should be skipped cleanly
        fs::write(sub_a.join("file1.dat"), &data_a).unwrap();
        fs::write(sub_b.join("file2.dat"), &data_b).unwrap();

        let out_file = dir.0.join("MyPack.torrent");
        let req = CreateTorrentRequest {
            source_path: root_folder.to_string_lossy().to_string(),
            output_path: out_file.to_string_lossy().to_string(),
            piece_length: 16 * 1024,
            trackers: vec!["udp://tracker.opentrackr.org:1337/announce".to_string()],
            web_seeds: vec!["https://mirror.example.com/packs/".to_string()],
            comment: "Multi-file pack".to_string(),
            private: false,
            ..Default::default()
        };

        let (info_hash, _, bytes) = create_torrent(&req, None).expect("create multi-file torrent");
        let raw_info = extract_raw_info_slice(&bytes);
        assert_eq!(info_hash, hex_lower(&sha1_digest(raw_info)));

        let (root_val, _) = decode_bencode(&bytes);
        let BencodeValue::Dict(root) = root_val else {
            panic!("root must be dict");
        };
        assert_eq!(
            root.get(b"url-list".as_slice()),
            Some(&BencodeValue::from_str("https://mirror.example.com/packs/"))
        );

        let Some(BencodeValue::Dict(info)) = root.get(b"info".as_slice()) else {
            panic!("info must be dict");
        };
        assert_eq!(
            info.get(b"name".as_slice()),
            Some(&BencodeValue::from_str("MyPack"))
        );
        // Public torrent omits private key
        assert!(!info.contains_key(b"private".as_slice()));

        let Some(BencodeValue::List(file_entries)) = info.get(b"files".as_slice()) else {
            panic!("files list missing");
        };
        assert_eq!(file_entries.len(), 3);

        // Sorted relative paths: ["a_sub", "file1.dat"], ["b_sub", "file2.dat"], ["readme.txt"]
        let extract_path = |v: &BencodeValue| -> Vec<String> {
            let BencodeValue::Dict(d) = v else {
                panic!("file entry must be dict");
            };
            let Some(BencodeValue::List(parts)) = d.get(b"path".as_slice()) else {
                panic!("path must be list");
            };
            parts
                .iter()
                .map(|p| match p {
                    BencodeValue::Bytes(b) => String::from_utf8(b.clone()).unwrap(),
                    _ => panic!("path component must be bytes"),
                })
                .collect()
        };
        assert_eq!(extract_path(&file_entries[0]), vec!["a_sub", "file1.dat"]);
        assert_eq!(extract_path(&file_entries[1]), vec!["b_sub", "file2.dat"]);
        assert_eq!(extract_path(&file_entries[2]), vec!["readme.txt"]);

        // Verify concatenated cross-file piece hashing matches BEP-3 stream order!
        let mut concat = Vec::new();
        concat.extend_from_slice(&data_a);
        concat.extend_from_slice(&data_b);
        concat.extend_from_slice(&data_root);
        assert_eq!(concat.len(), 36_000);

        let Some(BencodeValue::Bytes(pieces)) = info.get(b"pieces".as_slice()) else {
            panic!("pieces missing");
        };
        assert_eq!(pieces.len(), 3 * 20);
        assert_eq!(&pieces[0..20], &sha1_digest(&concat[0..16384]));
        assert_eq!(&pieces[20..40], &sha1_digest(&concat[16384..32768]));
        assert_eq!(&pieces[40..60], &sha1_digest(&concat[32768..]));
    }
}
