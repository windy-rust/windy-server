pub mod codec;
pub mod error;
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
    use super::codec::{frame_packet, try_decode_varint_prefix, PacketRead, PacketWrite};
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
    fn test_packet_framing() {
        let mut payload = BytesMut::new();
        payload.write_string("hello");
        let mut framed = BytesMut::new();
        frame_packet(0x00, &payload, &mut framed);

        let (len, prefix_len) = try_decode_varint_prefix(&framed).unwrap().unwrap();
        assert_eq!(framed.len(), len + prefix_len);
    }
}
