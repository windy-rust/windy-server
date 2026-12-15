pub mod codec;
pub mod error;
pub mod nbt;
pub mod packets;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionState {
    Handshaking,
    Status,
    Login,
    Configuration,
    Play,
}

#[cfg(test)]
mod tests {
    use super::codec::{
        decode_compressed_frame, frame_packet, try_decode_varint_prefix, PacketRead, PacketWrite,
    };
    use bytes::BytesMut;

    #[test]
    fn test_varint_roundtrip() {
        let values = [0, 1, 127, 128, 255, 2147483647, -1, -2147483648];
        for &val in &values {
            let mut buf = BytesMut::new();
            buf.write_varint(val);
            let decoded = buf.read_varint().unwrap();
            assert_eq!(val, decoded);
        }
    }

    #[test]
    fn test_compressed_and_uncompressed_framing() {
        let mut payload = BytesMut::new();
        for _ in 0..200 {
            payload.write_string("windy-core-compression-test");
        }
        let mut framed = BytesMut::new();
        frame_packet(0x02, &payload, Some(256), &mut framed).unwrap();

        let (len, prefix_len) = try_decode_varint_prefix(&framed).unwrap().unwrap();
        assert_eq!(framed.len(), len + prefix_len);
        let _ = framed.split_to(prefix_len);

        let mut raw = decode_compressed_frame(framed, 2_097_152).unwrap();
        let pkt_id = raw.read_varint().unwrap();
        assert_eq!(pkt_id, 0x02);
    }
}
