use bytes::{BufMut, BytesMut};

pub struct NetworkNbtWriter<'a> {
    buf: &'a mut BytesMut,
}

impl<'a> NetworkNbtWriter<'a> {
    pub fn begin_root_compound(buf: &'a mut BytesMut) -> Self {
        buf.put_u8(0x0A);
        Self { buf }
    }

    pub fn write_string(&mut self, name: &str, value: &str) {
        self.buf.put_u8(0x08);
        self.put_nbt_string(name);
        self.put_nbt_string(value);
    }

    pub fn write_int(&mut self, name: &str, value: i32) {
        self.buf.put_u8(0x03);
        self.put_nbt_string(name);
        self.buf.put_i32(value);
    }

    pub fn write_float(&mut self, name: &str, value: f32) {
        self.buf.put_u8(0x05);
        self.put_nbt_string(name);
        self.buf.put_f32(value);
    }

    pub fn write_double(&mut self, name: &str, value: f64) {
        self.buf.put_u8(0x06);
        self.put_nbt_string(name);
        self.buf.put_f64(value);
    }

    pub fn write_byte(&mut self, name: &str, value: i8) {
        self.buf.put_u8(0x01);
        self.put_nbt_string(name);
        self.buf.put_i8(value);
    }

    pub fn write_long_array(&mut self, name: &str, values: &[u64]) {
        self.buf.put_u8(0x0C);
        self.put_nbt_string(name);
        self.buf.put_i32(values.len() as i32);
        for &val in values {
            self.buf.put_u64(val);
        }
    }

    pub fn begin_compound(&mut self, name: &str) {
        self.buf.put_u8(0x0A);
        self.put_nbt_string(name);
    }

    pub fn end_compound(&mut self) {
        self.buf.put_u8(0x00);
    }

    pub fn write_empty_list(&mut self, name: &str, element_type: u8) {
        self.buf.put_u8(0x09);
        self.put_nbt_string(name);
        self.buf.put_u8(element_type);
        self.buf.put_i32(0);
    }

    pub fn finish(self) {
        self.buf.put_u8(0x00);
    }

    fn put_nbt_string(&mut self, text: &str) {
        let bytes = text.as_bytes();
        self.buf.put_u16(bytes.len() as u16);
        self.buf.put_slice(bytes);
    }
}
