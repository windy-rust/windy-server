use thiserror::Error;

pub const PROTOCOL_VERSION: i32 = 774;
pub const GAME_VERSION: &str = "1.21.11";
pub const MAX_PACKET_LENGTH: usize = 2 * 1024 * 1024;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ProtocolError {
    #[error("incomplete packet")]
    Incomplete,
    #[error("invalid varint")]
    InvalidVarInt,
    #[error("packet exceeds configured limit")]
    PacketTooLarge,
    #[error("unexpected packet data")]
    UnexpectedData,
}

pub fn decode_varint(input: &[u8]) -> Result<(i32, usize), ProtocolError> {
    let mut value = 0u32;
    for (index, byte) in input.iter().take(5).enumerate() {
        if index == 4 && (byte & 0xf0 != 0 || byte & 0x80 != 0) {
            return Err(ProtocolError::InvalidVarInt);
        }
        value |= u32::from(byte & 0x7f) << (index * 7);
        if byte & 0x80 == 0 {
            return Ok((value as i32, index + 1));
        }
    }
    if input.len() < 5 {
        Err(ProtocolError::Incomplete)
    } else {
        Err(ProtocolError::InvalidVarInt)
    }
}

pub fn encode_varint(mut value: i32, output: &mut Vec<u8>) {
    loop {
        if value & !0x7f == 0 {
            output.push(value as u8);
            return;
        }
        output.push((value as u8 & 0x7f) | 0x80);
        value = ((value as u32) >> 7) as i32;
    }
}

pub fn decode_frame(input: &[u8]) -> Result<(&[u8], usize), ProtocolError> {
    let (length, prefix_len) = decode_varint(input)?;
    if length < 0 || length as usize > MAX_PACKET_LENGTH {
        return Err(ProtocolError::PacketTooLarge);
    }
    let end = prefix_len
        .checked_add(length as usize)
        .ok_or(ProtocolError::PacketTooLarge)?;
    if input.len() < end {
        return Err(ProtocolError::Incomplete);
    }
    Ok((&input[prefix_len..end], end))
}

pub fn encode_frame(packet: &[u8], output: &mut Vec<u8>) -> Result<(), ProtocolError> {
    if packet.len() > MAX_PACKET_LENGTH || packet.len() > i32::MAX as usize {
        return Err(ProtocolError::PacketTooLarge);
    }
    encode_varint(packet.len() as i32, output);
    output.extend_from_slice(packet);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn varint_round_trips_signed_protocol_values() {
        for value in [0, 1, 127, 128, 255, 774, i32::MIN, -1, i32::MAX] {
            let mut encoded = Vec::new();
            encode_varint(value, &mut encoded);
            assert_eq!(decode_varint(&encoded), Ok((value, encoded.len())));
        }
    }

    #[test]
    fn frame_round_trip_and_limit_validation() {
        let packet = [1, 2, 3];
        let mut encoded = Vec::new();
        encode_frame(&packet, &mut encoded).unwrap();
        assert_eq!(decode_frame(&encoded), Ok((&packet[..], encoded.len())));
        assert_eq!(
            decode_frame(&[0x81, 0x80, 0x80, 0x01]),
            Err(ProtocolError::PacketTooLarge)
        );
    }
}
