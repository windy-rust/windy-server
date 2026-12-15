use crate::error::ProtocolError;
use bytes::{Buf, BufMut, BytesMut};
use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;
use flate2::Compression;
use std::io::{Read, Write};
use uuid::Uuid;

pub const MAX_VARINT_BYTES: usize = 5;

pub trait PacketRead {
    fn read_varint(&mut self) -> Result<i32, ProtocolError>;
    fn read_u8_val(&mut self) -> Result<u8, ProtocolError>;
    fn read_u16_be(&mut self) -> Result<u16, ProtocolError>;
    fn read_i32_be(&mut self) -> Result<i32, ProtocolError>;
    fn read_i64_be(&mut self) -> Result<i64, ProtocolError>;
    fn read_f32_be(&mut self) -> Result<f32, ProtocolError>;
    fn read_f64_be(&mut self) -> Result<f64, ProtocolError>;
    fn read_bool(&mut self) -> Result<bool, ProtocolError>;
    fn read_uuid(&mut self) -> Result<Uuid, ProtocolError>;
    fn read_string(&mut self, max_chars: usize) -> Result<String, ProtocolError>;
    fn read_position(&mut self) -> Result<(i32, i32, i32), ProtocolError>;
}

impl PacketRead for BytesMut {
    fn read_varint(&mut self) -> Result<i32, ProtocolError> {
        let mut value: i32 = 0;
        let mut position: u32 = 0;

        loop {
            if !self.has_remaining() {
                return Err(ProtocolError::UnexpectedEof);
            }
            let byte = self.get_u8();
            value |= ((byte & 0x7F) as i32) << position;

            if (byte & 0x80) == 0 {
                return Ok(value);
            }

            position += 7;
            if position >= 32 {
                return Err(ProtocolError::VarIntTooLong);
            }
        }
    }

    fn read_u8_val(&mut self) -> Result<u8, ProtocolError> {
        if !self.has_remaining() {
            return Err(ProtocolError::UnexpectedEof);
        }
        Ok(self.get_u8())
    }

    fn read_u16_be(&mut self) -> Result<u16, ProtocolError> {
        if self.remaining() < 2 {
            return Err(ProtocolError::UnexpectedEof);
        }
        Ok(self.get_u16())
    }

    fn read_i32_be(&mut self) -> Result<i32, ProtocolError> {
        if self.remaining() < 4 {
            return Err(ProtocolError::UnexpectedEof);
        }
        Ok(self.get_i32())
    }

    fn read_i64_be(&mut self) -> Result<i64, ProtocolError> {
        if self.remaining() < 8 {
            return Err(ProtocolError::UnexpectedEof);
        }
        Ok(self.get_i64())
    }

    fn read_f32_be(&mut self) -> Result<f32, ProtocolError> {
        if self.remaining() < 4 {
            return Err(ProtocolError::UnexpectedEof);
        }
        Ok(self.get_f32())
    }

    fn read_f64_be(&mut self) -> Result<f64, ProtocolError> {
        if self.remaining() < 8 {
            return Err(ProtocolError::UnexpectedEof);
        }
        Ok(self.get_f64())
    }

    fn read_bool(&mut self) -> Result<bool, ProtocolError> {
        Ok(self.read_u8_val()? != 0)
    }

    fn read_uuid(&mut self) -> Result<Uuid, ProtocolError> {
        if self.remaining() < 16 {
            return Err(ProtocolError::UnexpectedEof);
        }
        let mut bytes = [0u8; 16];
        self.copy_to_slice(&mut bytes);
        Ok(Uuid::from_bytes(bytes))
    }

    fn read_string(&mut self, max_chars: usize) -> Result<String, ProtocolError> {
        let byte_len = self.read_varint()?;
        if byte_len < 0 {
            return Err(ProtocolError::NegativeLength(byte_len));
        }
        let byte_len = byte_len as usize;
        let max_bytes = max_chars * 4;
        if byte_len > max_bytes {
            return Err(ProtocolError::StringTooLong(byte_len, max_bytes));
        }
        if self.remaining() < byte_len {
            return Err(ProtocolError::UnexpectedEof);
        }
        let raw = self.split_to(byte_len);
        let text = String::from_utf8(raw.to_vec())?;
        if text.chars().count() > max_chars {
            return Err(ProtocolError::StringTooLong(
                text.chars().count(),
                max_chars,
            ));
        }
        Ok(text)
    }

    fn read_position(&mut self) -> Result<(i32, i32, i32), ProtocolError> {
        let val = self.read_i64_be()? as u64;
        let mut x = (val >> 38) as i32;
        let mut y = (val & 0xFFF) as i32;
        let mut z = ((val >> 12) & 0x3FFFFFF) as i32;
        if x >= (1 << 25) {
            x -= 1 << 26;
        }
        if y >= (1 << 11) {
            y -= 1 << 12;
        }
        if z >= (1 << 25) {
            z -= 1 << 26;
        }
        Ok((x, y, z))
    }
}

pub trait PacketWrite {
    fn write_varint(&mut self, value: i32);
    fn write_u8_val(&mut self, value: u8);
    fn write_u16_be(&mut self, value: u16);
    fn write_i32_be(&mut self, value: i32);
    fn write_i64_be(&mut self, value: i64);
    fn write_f32_be(&mut self, value: f32);
    fn write_f64_be(&mut self, value: f64);
    fn write_bool(&mut self, value: bool);
    fn write_uuid(&mut self, uuid: Uuid);
    fn write_string(&mut self, text: &str);
    fn write_position(&mut self, x: i32, y: i32, z: i32);
}

impl PacketWrite for BytesMut {
    fn write_varint(&mut self, value: i32) {
        let mut v = value as u32;
        loop {
            if (v & !0x7F) == 0 {
                self.put_u8(v as u8);
                return;
            }
            self.put_u8(((v & 0x7F) | 0x80) as u8);
            v >>= 7;
        }
    }

    fn write_u8_val(&mut self, value: u8) {
        self.put_u8(value);
    }

    fn write_u16_be(&mut self, value: u16) {
        self.put_u16(value);
    }

    fn write_i32_be(&mut self, value: i32) {
        self.put_i32(value);
    }

    fn write_i64_be(&mut self, value: i64) {
        self.put_i64(value);
    }

    fn write_f32_be(&mut self, value: f32) {
        self.put_f32(value);
    }

    fn write_f64_be(&mut self, value: f64) {
        self.put_f64(value);
    }

    fn write_bool(&mut self, value: bool) {
        self.put_u8(u8::from(value));
    }

    fn write_uuid(&mut self, uuid: Uuid) {
        self.put_slice(uuid.as_bytes());
    }

    fn write_string(&mut self, text: &str) {
        self.write_varint(text.len() as i32);
        self.put_slice(text.as_bytes());
    }

    fn write_position(&mut self, x: i32, y: i32, z: i32) {
        let encoded = (((x as i64) & 0x3FFFFFF) << 38)
            | (((z as i64) & 0x3FFFFFF) << 12)
            | ((y as i64) & 0xFFF);
        self.put_i64(encoded);
    }
}

pub fn varint_len(value: i32) -> usize {
    let mut v = value as u32;
    let mut len = 1;
    while (v & !0x7F) != 0 {
        len += 1;
        v >>= 7;
    }
    len
}

pub fn try_decode_varint_prefix(buf: &[u8]) -> Result<Option<(usize, usize)>, ProtocolError> {
    let mut value: i32 = 0;
    let mut position: u32 = 0;

    for (idx, &byte) in buf.iter().enumerate() {
        value |= ((byte & 0x7F) as i32) << position;
        if (byte & 0x80) == 0 {
            if value < 0 {
                return Err(ProtocolError::NegativeLength(value));
            }
            return Ok(Some((value as usize, idx + 1)));
        }
        position += 7;
        if position >= 32 {
            return Err(ProtocolError::VarIntTooLong);
        }
    }

    Ok(None)
}

pub fn frame_packet(
    packet_id: i32,
    payload: &[u8],
    compression_threshold: Option<i32>,
    out: &mut BytesMut,
) -> Result<(), ProtocolError> {
    let id_size = varint_len(packet_id);
    let uncompressed_len = id_size + payload.len();

    match compression_threshold {
        None => {
            out.write_varint(uncompressed_len as i32);
            out.write_varint(packet_id);
            out.extend_from_slice(payload);
        }
        Some(threshold) => {
            let threshold = threshold.max(0) as usize;
            if uncompressed_len < threshold {
                let data_len_varint = 0;
                let total_len = varint_len(data_len_varint) + uncompressed_len;
                out.write_varint(total_len as i32);
                out.write_varint(data_len_varint);
                out.write_varint(packet_id);
                out.extend_from_slice(payload);
            } else {
                let mut raw = Vec::with_capacity(uncompressed_len);
                let mut id_buf = BytesMut::with_capacity(MAX_VARINT_BYTES);
                id_buf.write_varint(packet_id);
                raw.extend_from_slice(&id_buf);
                raw.extend_from_slice(payload);

                let mut encoder = ZlibEncoder::new(Vec::new(), Compression::fast());
                encoder.write_all(&raw)?;
                let compressed = encoder.finish()?;

                let total_len = varint_len(uncompressed_len as i32) + compressed.len();
                out.write_varint(total_len as i32);
                out.write_varint(uncompressed_len as i32);
                out.extend_from_slice(&compressed);
            }
        }
    }

    Ok(())
}

pub fn decode_compressed_frame(
    mut frame: BytesMut,
    max_uncompressed: usize,
) -> Result<BytesMut, ProtocolError> {
    let data_length = frame.read_varint()?;
    if data_length < 0 {
        return Err(ProtocolError::NegativeLength(data_length));
    }
    let data_length = data_length as usize;
    if data_length == 0 {
        return Ok(frame);
    }
    if data_length > max_uncompressed {
        return Err(ProtocolError::PacketTooLarge(data_length, max_uncompressed));
    }

    let mut decoder = ZlibDecoder::new(&frame[..]);
    let mut decompressed = Vec::with_capacity(data_length);
    decoder.read_to_end(&mut decompressed)?;

    let mut out = BytesMut::with_capacity(decompressed.len());
    out.extend_from_slice(&decompressed);
    Ok(out)
}
