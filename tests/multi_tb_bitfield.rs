#[test]
fn multi_tb_outgoing_bitfield_serialize_boundary() {
    librqbit::multi_tb_selftest::verify_serialize_bitfield_boundary();
}

#[tokio::test]
async fn multi_tb_peer_connection_49k_out_80k_in_roundtrip() {
    librqbit::multi_tb_selftest::verify_peer_connection_multi_tb_roundtrip().await;
}

#[tokio::test]
async fn multi_tb_read_buf_100k_bitfield_and_shrink() {
    librqbit::multi_tb_selftest::verify_read_buf_large_bitfield_and_shrink().await;
}

#[tokio::test]
async fn multi_tb_read_buf_dos_oom_guard() {
    librqbit::multi_tb_selftest::verify_read_buf_dos_oom_guard().await;
}
