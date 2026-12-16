use bytes::{BufMut, BytesMut};

pub struct NetworkNbtWriter<'a> {
    buf: &'a mut BytesMut,
}

impl<'a> NetworkNbtWriter<'a> {
    pub fn begin_root_compound(buf: &'a mut BytesMut) -> Self {
        buf.put_u8(10);
        Self { buf }
    }

    fn write_name(&mut self, name: &str) {
        self.buf.put_u16(name.len() as u16);
        self.buf.put_slice(name.as_bytes());
    }

    pub fn write_byte(&mut self, name: &str, value: u8) {
        self.buf.put_u8(1);
        self.write_name(name);
        self.buf.put_u8(value);
    }

    pub fn write_int(&mut self, name: &str, value: i32) {
        self.buf.put_u8(3);
        self.write_name(name);
        self.buf.put_i32(value);
    }

    pub fn write_float(&mut self, name: &str, value: f32) {
        self.buf.put_u8(5);
        self.write_name(name);
        self.buf.put_f32(value);
    }

    pub fn write_double(&mut self, name: &str, value: f64) {
        self.buf.put_u8(6);
        self.write_name(name);
        self.buf.put_f64(value);
    }

    pub fn write_string(&mut self, name: &str, value: &str) {
        self.buf.put_u8(8);
        self.write_name(name);
        self.buf.put_u16(value.len() as u16);
        self.buf.put_slice(value.as_bytes());
    }

    pub fn begin_compound(&mut self, name: &str) {
        self.buf.put_u8(10);
        self.write_name(name);
    }

    pub fn begin_list(&mut self, name: &str, element_type: u8, len: i32) {
        self.buf.put_u8(9);
        self.write_name(name);
        self.buf.put_u8(element_type);
        self.buf.put_i32(len);
    }

    pub fn end_compound(&mut self) {
        self.buf.put_u8(0);
    }

    pub fn finish(self) {
        self.buf.put_u8(0);
    }
}
