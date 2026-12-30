use std::{net::Ipv4Addr, sync::Arc, time::Duration};

use buffers::ByteBuf;
use librqbit_core::{
    hash_id::Id20,
    lengths::{ChunkInfo, ValidPieceIndex},
};
use peer_binary_protocol::{
    Handshake, MAX_MSG_LEN, Message, extended::handshake::ExtendedHandshake,
};
use tokio::io::AsyncWriteExt;

use crate::{
    Error,
    peer_connection::{
        PeerConnection, PeerConnectionHandler, PeerConnectionOptions, SerializedBitfield,
        WriterRequest, serialize_bitfield_bytes,
    },
    read_buf::{BUFLEN, MAX_BUFLEN, ReadBuf},
    spawn_utils::BlockingSpawner,
    stream_connect::{ConnectionKind, StreamConnector, StreamConnectorArgs},
    type_aliases::BoxAsyncReadVectored,
};

fn build_test_handshake(info_hash: [u8; 20], peer_id: [u8; 20]) -> Vec<u8> {
    let mut hs = Vec::with_capacity(68);
    hs.push(19u8);
    hs.extend_from_slice(b"BitTorrent protocol");
    hs.extend_from_slice(&[0u8; 8]);
    hs.extend_from_slice(&info_hash);
    hs.extend_from_slice(&peer_id);
    hs
}

/// Verifies zero-allocation InBuf serialization up to 2 TiB and dynamic Owned allocation above MAX_MSG_LEN.
pub fn verify_serialize_bitfield_boundary() {
    let mut write_buf = vec![0u8; MAX_MSG_LEN];

    // 1.93 TiB torrent (15 846 B bitfield + 5 B header <= MAX_MSG_LEN): zero-alloc InBuf path.
    let small = vec![0xA5u8; 15_846];
    match serialize_bitfield_bytes(&small, &mut write_buf).unwrap() {
        SerializedBitfield::InBuf(len) => assert_eq!(len, 5 + 15_846),
        SerializedBitfield::Owned(_) => panic!("expected InBuf for <= 2 TiB bitfield"),
    }

    // Exact boundary + 1 byte (MAX_MSG_LEN - 4 B bitfield -> wire len MAX_MSG_LEN + 1): Owned path.
    let boundary = vec![0x5Au8; MAX_MSG_LEN - 4];
    match serialize_bitfield_bytes(&boundary, &mut write_buf).unwrap() {
        SerializedBitfield::Owned(vec) => {
            assert_eq!(vec.len(), MAX_MSG_LEN + 1);
            assert_eq!(vec[4], 5); // MSGID_BITFIELD
            assert_eq!(&vec[5..], boundary.as_slice());
        }
        SerializedBitfield::InBuf(_) => panic!("expected Owned above MAX_MSG_LEN"),
    }

    // 5.99 TiB torrent (392 361 pieces = 49 046 B bitfield): Owned path.
    let wii_6tb = vec![0x3Cu8; 49_046];
    match serialize_bitfield_bytes(&wii_6tb, &mut write_buf).unwrap() {
        SerializedBitfield::Owned(vec) => {
            assert_eq!(vec.len(), 5 + 49_046);
            assert_eq!(u32::from_be_bytes([vec[0], vec[1], vec[2], vec[3]]), 1 + 49_046);
            assert_eq!(vec[4], 5);
            assert_eq!(&vec[5..], wii_6tb.as_slice());
        }
        SerializedBitfield::InBuf(_) => panic!("expected Owned for 6 TiB bitfield"),
    }
}

/// End-to-end loopback PeerConnection test sending a 49 046 B (5.99 TiB) Bitfield and receiving an 80 000 B (~9.8 TiB) Bitfield.
pub async fn verify_peer_connection_multi_tb_roundtrip() {
    let outgoing_bf: Vec<u8> = (0..49_046usize).map(|i| ((i * 17 + 3) & 0xff) as u8).collect();
    let incoming_bf: Vec<u8> = (0..80_000usize).map(|i| ((i * 29 + 11) & 0xff) as u8).collect();

    let info_hash = Id20::new([0x11; 20]);
    let our_peer_id = Id20::new([0x22; 20]);
    let remote_peer_id = Id20::new([0x33; 20]);

    let listener = bind_loopback_listener().await;
    let addr = listener.local_addr().unwrap();

    let (received_tx, received_rx) = tokio::sync::oneshot::channel::<Vec<u8>>();
    let received_tx = parking_lot::Mutex::new(Some(received_tx));
    let (done_tx, done_rx) = tokio::sync::oneshot::channel::<()>();
    let done_tx = parking_lot::Mutex::new(Some(done_tx));
    let (outgoing_tx, outgoing_rx) = tokio::sync::mpsc::unbounded_channel::<WriterRequest>();

    struct TestHandler {
        outgoing_bf: Vec<u8>,
        received_tx: parking_lot::Mutex<Option<tokio::sync::oneshot::Sender<Vec<u8>>>>,
        done_tx: parking_lot::Mutex<Option<tokio::sync::oneshot::Sender<()>>>,
        outgoing_tx: tokio::sync::mpsc::UnboundedSender<WriterRequest>,
    }

    impl PeerConnectionHandler for TestHandler {
        fn should_send_bitfield(&self) -> bool {
            true
        }

        fn serialize_bitfield_message_to_buf(&self, buf: &mut [u8]) -> anyhow::Result<usize> {
            Message::Bitfield(ByteBuf(&self.outgoing_bf))
                .serialize(buf, &Default::default)
                .map_err(Into::into)
        }

        fn serialize_bitfield_message(&self, buf: &mut [u8]) -> anyhow::Result<SerializedBitfield> {
            Ok(serialize_bitfield_bytes(&self.outgoing_bf, buf)?)
        }

        fn on_handshake(
            &self,
            _handshake: Handshake,
            _ckind: ConnectionKind,
        ) -> anyhow::Result<()> {
            Ok(())
        }

        fn on_extended_handshake(
            &self,
            _extended_handshake: &ExtendedHandshake<ByteBuf>,
        ) -> anyhow::Result<()> {
            Ok(())
        }

        async fn on_received_message(&self, msg: Message<'_>) -> anyhow::Result<()> {
            if let Message::Bitfield(bf) = msg {
                if let Some(tx) = self.received_tx.lock().take() {
                    let _ = tx.send(bf.as_ref().to_vec());
                }
                let _ = self.outgoing_tx.send(WriterRequest::Disconnect(Ok(())));
                if let Some(tx) = self.done_tx.lock().take() {
                    let _ = tx.send(());
                }
            }
            Ok(())
        }

        fn should_transmit_have(&self, _id: ValidPieceIndex) -> bool {
            false
        }

        fn on_uploaded_bytes(&self, _bytes: u32) {}

        fn read_chunk(&self, _chunk: &ChunkInfo, _buf: &mut [u8]) -> anyhow::Result<()> {
            Ok(())
        }
    }

    let expected_outgoing = outgoing_bf.clone();
    let incoming_for_remote = incoming_bf.clone();

    let remote_peer = async move {
        let (stream, _) = listener.accept().await.unwrap();
        let (r, mut w) = stream.into_split();
        let mut reader: BoxAsyncReadVectored = Box::new(r);
        let mut rb = ReadBuf::new();

        let h = rb
            .read_handshake(&mut reader, Duration::from_secs(5))
            .await
            .unwrap();
        assert_eq!(h.info_hash, info_hash);
        assert_eq!(h.peer_id, our_peer_id);

        let mut hs_buf = [0u8; 128];
        let hs_len =
            Handshake::new(info_hash, remote_peer_id).serialize_unchecked_len(&mut hs_buf);
        w.write_all(&hs_buf[..hs_len]).await.unwrap();

        loop {
            match rb
                .read_message(&mut reader, Duration::from_secs(5))
                .await
                .unwrap()
            {
                Message::Extended(_) => continue,
                Message::Bitfield(bf) => {
                    assert_eq!(bf.as_ref(), expected_outgoing.as_slice());
                    break;
                }
                other => panic!("expected Bitfield or Extended, got {other:?}"),
            }
        }

        let next = rb
            .read_message(&mut reader, Duration::from_secs(5))
            .await
            .unwrap();
        assert!(matches!(next, Message::Unchoke), "expected Unchoke, got {next:?}");

        let mut frame = vec![0u8; 5 + incoming_for_remote.len()];
        let n = Message::Bitfield(ByteBuf(&incoming_for_remote))
            .serialize(&mut frame, &Default::default)
            .unwrap();
        w.write_all(&frame[..n]).await.unwrap();
        w.flush().await.unwrap();
        // Keep socket open until the client cleanly processes Disconnect.
        let _ = done_rx.await;
        tokio::time::sleep(Duration::from_millis(50)).await;
    };

    let connector = Arc::new(
        StreamConnector::new(StreamConnectorArgs {
            enable_tcp: true,
            ..Default::default()
        })
        .await
        .unwrap(),
    );
    let conn = PeerConnection::new(
        addr,
        info_hash,
        our_peer_id,
        TestHandler {
            outgoing_bf,
            received_tx,
            done_tx,
            outgoing_tx,
        },
        Some(PeerConnectionOptions {
            connect_timeout: Some(Duration::from_secs(5)),
            read_write_timeout: Some(Duration::from_secs(5)),
            encryption_mode: crate::mse::EncryptionMode::Disable,
            ..Default::default()
        }),
        BlockingSpawner::new(2),
        connector,
    );
    let (_btx, brx) = tokio::sync::broadcast::channel(8);

    let (conn_res, ()) = tokio::join!(conn.manage_peer_outgoing(outgoing_rx, brx), remote_peer);
    assert!(
        matches!(conn_res, Err(Error::Disconnect)),
        "expected clean Disconnect after roundtrip, got {conn_res:?}"
    );
    let received = received_rx.await.unwrap();
    assert_eq!(received, incoming_bf);
}

fn next_test_port() -> u16 {
    static NEXT: std::sync::atomic::AtomicU16 = std::sync::atomic::AtomicU16::new(0);
    let cur = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let base = ((std::process::id() as u16) % 4000) + 41000;
    let offset = cur % 7000;
    let port = base + offset;
    if port >= 49000 {
        41000 + (port - 49000)
    } else {
        port
    }
}

async fn bind_loopback_listener() -> tokio::net::TcpListener {
    for _ in 0..64u32 {
        let port = next_test_port();
        if let Ok(l) = tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, port)).await {
            return l;
        }
    }
    tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .await
        .unwrap()
}

async fn loopback_pair() -> (tokio::net::TcpStream, tokio::net::TcpStream) {
    let mut last_err: Option<String> = None;
    let mut _held: Vec<tokio::net::TcpListener> = Vec::new();
    for attempt in 0..32u32 {
        let listener = bind_loopback_listener().await;
        let addr = match listener.local_addr() {
            Ok(a) => a,
            Err(e) => {
                last_err = Some(format!("local_addr: {e}"));
                _held.push(listener);
                tokio::time::sleep(Duration::from_millis(10 * u64::from(attempt + 1))).await;
                continue;
            }
        };
        let sock = match tokio::net::TcpSocket::new_v4() {
            Ok(s) => s,
            Err(e) => {
                last_err = Some(format!("new_v4: {e}"));
                _held.push(listener);
                tokio::time::sleep(Duration::from_millis(10 * u64::from(attempt + 1))).await;
                continue;
            }
        };
        let mut bound = false;
        for _ in 0..8u32 {
            let cli_port = next_test_port();
            if cli_port == addr.port() {
                continue;
            }
            if sock
                .bind(std::net::SocketAddr::from((Ipv4Addr::LOCALHOST, cli_port)))
                .is_ok()
            {
                bound = true;
                break;
            }
        }
        if !bound {
            if let Err(e) = sock.bind(std::net::SocketAddr::from((Ipv4Addr::LOCALHOST, 0))) {
                last_err = Some(format!("bind client: {e}"));
                _held.push(listener);
                tokio::time::sleep(Duration::from_millis(10 * u64::from(attempt + 1))).await;
                continue;
            }
        }
        let cli = match sock.connect(addr).await {
            Ok(s) => s,
            Err(e) => {
                last_err = Some(format!("connect {addr}: {e}"));
                _held.push(listener);
                tokio::time::sleep(Duration::from_millis(10 * u64::from(attempt + 1))).await;
                continue;
            }
        };
        match tokio::time::timeout(Duration::from_secs(2), listener.accept()).await {
            Ok(Ok((srv, _))) => return (srv, cli),
            Ok(Err(e)) => last_err = Some(format!("accept: {e}")),
            Err(_) => last_err = Some("accept timed out".to_string()),
        }
        _held.push(listener);
        tokio::time::sleep(Duration::from_millis(10 * u64::from(attempt + 1))).await;
    }
    panic!("loopback_pair failed after 32 attempts: {last_err:?}");
}

/// Verifies fragmented 100 KB Bitfield read (> 64 KiB) followed by automatic shrink back to 64 KiB.
pub async fn verify_read_buf_large_bitfield_and_shrink() {
    let (server_stream, mut w) = loopback_pair().await;

    let bf_len = 100_000usize;
    let expected_bf: Vec<u8> = (0..bf_len).map(|i| ((i * 31 + 7) & 0xff) as u8).collect();
    let expected_bf_writer = expected_bf.clone();
    let (done_tx, done_rx) = tokio::sync::oneshot::channel::<()>();

    let writer = async move {
        w.set_nodelay(true).unwrap();

        let hs = build_test_handshake([0xaa; 20], [0xbb; 20]);
        w.write_all(&hs).await.unwrap();

        let mut frame = vec![0u8; 5 + expected_bf_writer.len()];
        let n = Message::Bitfield(ByteBuf(&expected_bf_writer))
            .serialize(&mut frame, &Default::default)
            .unwrap();
        frame.truncate(n);
        for chunk in frame.chunks(13_579) {
            w.write_all(chunk).await.unwrap();
        }

        let mut small = [0u8; 64];
        let ulen = Message::Unchoke
            .serialize(&mut small, &Default::default)
            .unwrap();
        w.write_all(&small[..ulen]).await.unwrap();
        let hlen = Message::Have(42)
            .serialize(&mut small, &Default::default)
            .unwrap();
        w.write_all(&small[..hlen]).await.unwrap();
        w.flush().await.unwrap();
        let _ = done_rx.await;
    };

    let reader = async {
        let (stream, _write_half) = server_stream.into_split();
        let mut reader: BoxAsyncReadVectored = Box::new(stream);
        let mut rb = ReadBuf::new();

        let h = rb
            .read_handshake(&mut reader, Duration::from_secs(5))
            .await
            .unwrap();
        assert_eq!(h.info_hash.0, [0xaa; 20]);

        let msg = rb
            .read_message(&mut reader, Duration::from_secs(5))
            .await
            .unwrap();
        match msg {
            Message::Bitfield(bf) => assert_eq!(bf.as_ref(), expected_bf.as_slice()),
            other => panic!("expected Bitfield, got {other:?}"),
        }
        assert!(rb.capacity() > BUFLEN);
        // Immediate shrink right after consuming the large Bitfield (no wait for next read_message).
        rb.shrink_if_oversized();
        assert_eq!(rb.capacity(), BUFLEN);

        let msg2 = rb
            .read_message(&mut reader, Duration::from_secs(5))
            .await
            .unwrap();
        assert!(matches!(msg2, Message::Unchoke));
        assert_eq!(rb.capacity(), BUFLEN);

        let msg3 = rb
            .read_message(&mut reader, Duration::from_secs(5))
            .await
            .unwrap();
        assert!(matches!(msg3, Message::Have(42)));
        let _ = done_tx.send(());
    };

    tokio::join!(reader, writer);
}

/// Verifies DoS/OOM defenses: rejects non-Bitfield > 64 KiB and Bitfield > MAX_BUFLEN without growing.
pub async fn verify_read_buf_dos_oom_guard() {
    // Non-Bitfield claiming 100 KiB must fail at 64 KiB without growing.
    {
        let (server_stream, mut w) = loopback_pair().await;
        let (done_tx, done_rx) = tokio::sync::oneshot::channel::<()>();
        let writer = async move {
            let mut payload = Vec::with_capacity(5 + 70_000);
            payload.extend_from_slice(&(100_001u32).to_be_bytes());
            payload.push(7u8); // MSGID_PIECE
            payload.resize(5 + 70_000, 0xAB);
            let _ = w.write_all(&payload).await;
            let _ = done_rx.await;
        };
        let reader = async {
            let (stream, _write_half) = server_stream.into_split();
            let mut reader: BoxAsyncReadVectored = Box::new(stream);
            let mut rb = ReadBuf::new();
            let err = rb
                .read_message(&mut reader, Duration::from_secs(5))
                .await
                .unwrap_err();
            assert!(matches!(err, Error::ReadBufFull { .. }), "{err:?}");
            assert_eq!(rb.capacity(), BUFLEN);
            let _ = done_tx.send(());
        };
        tokio::join!(reader, writer);
    }

    // Bitfield claiming > MAX_BUFLEN must fail at 64 KiB without growing.
    {
        let (server_stream, mut w) = loopback_pair().await;
        let (done_tx, done_rx) = tokio::sync::oneshot::channel::<()>();
        let writer = async move {
            let mut payload = Vec::with_capacity(5 + 70_000);
            payload.extend_from_slice(&((MAX_BUFLEN as u32) + 1024).to_be_bytes());
            payload.push(5u8); // MSGID_BITFIELD
            payload.resize(5 + 70_000, 0xFF);
            let _ = w.write_all(&payload).await;
            let _ = done_rx.await;
        };
        let reader = async {
            let (stream, _write_half) = server_stream.into_split();
            let mut reader: BoxAsyncReadVectored = Box::new(stream);
            let mut rb = ReadBuf::new();
            let err = rb
                .read_message(&mut reader, Duration::from_secs(5))
                .await
                .unwrap_err();
            assert!(matches!(err, Error::ReadBufFull { .. }), "{err:?}");
            assert_eq!(rb.capacity(), BUFLEN);
            let _ = done_tx.send(());
        };
        tokio::join!(reader, writer);
    }
}
