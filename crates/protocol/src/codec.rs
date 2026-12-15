use crate::error::ProtocolError;
use bytes::{Buf, BufMut, BytesMut};

const SEGMENT_BITS: u8 = 0x7F;
const CONTINUE_BIT: u8 = 0x80;

pub trait PacketRead {
    fn read_varint(&mut self) -> Result<i32, ProtocolError>;
    fn read_varlong(&mut self) -> Result<i64, ProtocolError>;
    fn read_string(&mut self, max_len: usize) -> Result<String, ProtocolError>;
    fn read_u16_be(&mut self) -> Result<u16, ProtocolError>;
    fn read_i64_be(&mut self) -> Result<i64, ProtocolError>;
}

pub trait PacketWrite {
    fn write_varint(&mut self, value: i32);
    fn write_varlong(&mut self, value: i64);
    fn write_string(&mut self, value: &str);
    fn write_u16_be(&mut self, value: u16);
    fn write_i64_be(&mut self, value: i64);
}

impl PacketRead for BytesMut {
    fn read_varint(&mut self) -> Result<i32, ProtocolError> {
        let mut value: i32 = 0;
        let mut position: u32 = 0;

        loop {
            if !self.has_remaining() {
                return Err(ProtocolError::UnexpectedEof);
            }
            let current_byte = self.get_u8();
            value |= ((current_byte & SEGMENT_BITS) as i32) << position;

            if (current_byte & CONTINUE_BIT) == 0 {
                break;
            }

            position += 7;
            if position >= 32 {
                return Err(ProtocolError::VarIntTooLong);
            }
        }

        Ok(value)
    }

    fn read_varlong(&mut self) -> Result<i64, ProtocolError> {
        let mut value: i64 = 0;
        let mut position: u32 = 0;

        loop {
            if !self.has_remaining() {
                return Err(ProtocolError::UnexpectedEof);
            }
            let current_byte = self.get_u8();
            value |= ((current_byte & SEGMENT_BITS) as i64) << position;

            if (current_byte & CONTINUE_BIT) == 0 {
                break;
            }

            position += 7;
            if position >= 64 {
                return Err(ProtocolError::VarLongTooLong);
            }
        }

        Ok(value)
    }

    fn read_string(&mut self, max_len: usize) -> Result<String, ProtocolError> {
        let len = self.read_varint()? as usize;
        if len > max_len * 4 {
            return Err(ProtocolError::StringTooLong(len, max_len));
        }
        if self.remaining() < len {
            return Err(ProtocolError::UnexpectedEof);
        }
        let bytes = self.copy_to_bytes(len);
        let text = String::from_utf8(bytes.to_vec())?;
        if text.chars().count() > max_len {
            return Err(ProtocolError::StringTooLong(text.chars().count(), max_len));
        }
        Ok(text)
    }

    fn read_u16_be(&mut self) -> Result<u16, ProtocolError> {
        if self.remaining() < 2 {
            return Err(ProtocolError::UnexpectedEof);
        }
        Ok(self.get_u16())
    }

    fn read_i64_be(&mut self) -> Result<i64, ProtocolError> {
        if self.remaining() < 8 {
            return Err(ProtocolError::UnexpectedEof);
        }
        Ok(self.get_i64())
    }
}

impl PacketWrite for BytesMut {
    fn write_varint(&mut self, value: i32) {
        let mut val = value as u32;
        loop {
            if (val & !(SEGMENT_BITS as u32)) == 0 {
                self.put_u8(val as u8);
                return;
            }
            self.put_u8(((val & (SEGMENT_BITS as u32)) as u8) | CONTINUE_BIT);
            val >>= 7;
        }
    }

    fn write_varlong(&mut self, value: i64) {
        let mut val = value as u64;
        loop {
            if (val & !(SEGMENT_BITS as u64)) == 0 {
                self.put_u8(val as u8);
                return;
            }
            self.put_u8(((val & (SEGMENT_BITS as u64)) as u8) | CONTINUE_BIT);
            val >>= 7;
        }
    }

    fn write_string(&mut self, value: &str) {
        self.write_varint(value.len() as i32);
        self.put_slice(value.as_bytes());
    }

    fn write_u16_be(&mut self, value: u16) {
        self.put_u16(value);
    }

    fn write_i64_be(&mut self, value: i64) {
        self.put_i64(value);
    }
}

pub fn varint_size(value: i32) -> usize {
    let mut val = value as u32;
    let mut size = 0;
    loop {
        size += 1;
        if (val & !(SEGMENT_BITS as u32)) == 0 {
            return size;
        }
        val >>= 7;
    }
}

pub fn frame_packet(packet_id: i32, payload: &BytesMut, output: &mut BytesMut) {
    let total_len = varint_size(packet_id) + payload.len();
    output.reserve(varint_size(total_len as i32) + total_len);
    output.write_varint(total_len as i32);
    output.write_varint(packet_id);
    output.put_slice(payload);
}

pub fn try_decode_varint_prefix(src: &[u8]) -> Result<Option<(usize, usize)>, ProtocolError> {
    let mut value: i32 = 0;
    let mut position: u32 = 0;

    for (index, &byte) in src.iter().enumerate() {
        value |= ((byte & SEGMENT_BITS) as i32) << position;
        if (byte & CONTINUE_BIT) == 0 {
            if value < 0 {
                return Err(ProtocolError::VarIntTooLong);
            }
            return Ok(Some((value as usize, index + 1)));
        }
        position += 7;
        if position >= 32 {
            return Err(ProtocolError::VarIntTooLong);
        }
    }

    Ok(None)
}
