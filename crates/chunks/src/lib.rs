use bytes::{BufMut, BytesMut};
use windy_blocks::BlockStateId;
use windy_protocol::codec::PacketWrite;

pub const SECTION_WIDTH: usize = 16;
pub const SECTION_HEIGHT: usize = 16;
pub const SECTION_VOLUME: usize = SECTION_WIDTH * SECTION_HEIGHT * SECTION_WIDTH;
pub const WORLD_MIN_Y: i32 = -64;
pub const WORLD_HEIGHT: i32 = 384;
pub const SECTIONS_PER_CHUNK: usize = (WORLD_HEIGHT as usize) / SECTION_HEIGHT;

#[derive(Debug, Clone)]
pub struct ChunkSection {
    blocks: Box<[BlockStateId; SECTION_VOLUME]>,
    non_air_count: u16,
}

impl Default for ChunkSection {
    fn default() -> Self {
        Self::new()
    }
}

impl ChunkSection {
    pub fn new() -> Self {
        Self {
            blocks: Box::new([BlockStateId::AIR; SECTION_VOLUME]),
            non_air_count: 0,
        }
    }

    #[inline]
    fn index(x: usize, y: usize, z: usize) -> usize {
        (y << 8) | (z << 4) | x
    }

    #[inline]
    pub fn get_block(&self, x: usize, y: usize, z: usize) -> BlockStateId {
        self.blocks[Self::index(x, y, z)]
    }

    #[inline]
    pub fn set_block(&mut self, x: usize, y: usize, z: usize, state: BlockStateId) {
        let idx = Self::index(x, y, z);
        let prev = self.blocks[idx];
        if prev.is_air() && !state.is_air() {
            self.non_air_count += 1;
        } else if !prev.is_air() && state.is_air() {
            self.non_air_count = self.non_air_count.saturating_sub(1);
        }
        self.blocks[idx] = state;
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.non_air_count == 0
    }

    pub fn encode_network(&self, buf: &mut BytesMut) {
        buf.put_u16(self.non_air_count);

        if self.non_air_count == 0 {
            buf.write_u8_val(0);
            buf.write_varint(0);
            buf.write_u8_val(0);
            buf.write_varint(0);
            return;
        }

        let first = self.blocks[0];
        if self.blocks.iter().all(|&b| b == first) {
            buf.write_u8_val(0);
            buf.write_varint(first.0 as i32);
        } else {
            let mut palette: Vec<u32> = Vec::with_capacity(16);
            let mut indices = [0u16; SECTION_VOLUME];

            for (i, &block) in self.blocks.iter().enumerate() {
                let raw = block.0;
                let pal_idx = match palette.iter().position(|&id| id == raw) {
                    Some(pos) => pos,
                    None => {
                        let pos = palette.len();
                        palette.push(raw);
                        pos
                    }
                };
                indices[i] = pal_idx as u16;
            }

            let bits_per_entry = if palette.len() <= 16 {
                4u8
            } else if palette.len() <= 32 {
                5u8
            } else if palette.len() <= 64 {
                6u8
            } else if palette.len() <= 128 {
                7u8
            } else {
                8u8
            };

            buf.write_u8_val(bits_per_entry);
            buf.write_varint(palette.len() as i32);
            for &state_id in &palette {
                buf.write_varint(state_id as i32);
            }

            let entries_per_long = 64 / (bits_per_entry as usize);
            let long_count = SECTION_VOLUME.div_ceil(entries_per_long);

            let mut idx_cursor = 0usize;
            for _ in 0..long_count {
                let mut packed: u64 = 0;
                for slot in 0..entries_per_long {
                    if idx_cursor < SECTION_VOLUME {
                        let val = indices[idx_cursor] as u64;
                        packed |= val << (slot * (bits_per_entry as usize));
                        idx_cursor += 1;
                    }
                }
                buf.put_u64(packed);
            }
        }

        buf.write_u8_val(0);
        buf.write_varint(0);
    }
}

#[derive(Debug, Clone)]
pub struct ChunkColumn {
    pub x: i32,
    pub z: i32,
    sections: Vec<ChunkSection>,
}

impl ChunkColumn {
    pub fn new(x: i32, z: i32) -> Self {
        let mut sections = Vec::with_capacity(SECTIONS_PER_CHUNK);
        for _ in 0..SECTIONS_PER_CHUNK {
            sections.push(ChunkSection::new());
        }
        Self { x, z, sections }
    }

    pub fn set_block(&mut self, x: usize, y: i32, z: usize, state: BlockStateId) {
        if !(WORLD_MIN_Y..(WORLD_MIN_Y + WORLD_HEIGHT)).contains(&y) {
            return;
        }
        let shifted_y = (y - WORLD_MIN_Y) as usize;
        let section_idx = shifted_y / SECTION_HEIGHT;
        let local_y = shifted_y % SECTION_HEIGHT;
        self.sections[section_idx].set_block(x, local_y, z, state);
    }

    pub fn get_block(&self, x: usize, y: i32, z: usize) -> BlockStateId {
        if !(WORLD_MIN_Y..(WORLD_MIN_Y + WORLD_HEIGHT)).contains(&y) {
            return BlockStateId::AIR;
        }
        let shifted_y = (y - WORLD_MIN_Y) as usize;
        let section_idx = shifted_y / SECTION_HEIGHT;
        let local_y = shifted_y % SECTION_HEIGHT;
        self.sections[section_idx].get_block(x, local_y, z)
    }

    pub fn encode_chunk_and_light_packet(&self, buf: &mut BytesMut) {
        buf.put_i32(self.x);
        buf.put_i32(self.z);

        buf.write_varint(0);

        let mut section_data = BytesMut::with_capacity(4096);
        for section in &self.sections {
            section.encode_network(&mut section_data);
        }
        buf.write_varint(section_data.len() as i32);
        buf.extend_from_slice(&section_data);

        buf.write_varint(0);

        let light_section_count = SECTIONS_PER_CHUNK + 2;
        let mask_u64: u64 = (1u64 << light_section_count) - 1;

        buf.write_varint(1);
        buf.put_u64(mask_u64);

        buf.write_varint(0);

        buf.write_varint(0);

        buf.write_varint(1);
        buf.put_u64(mask_u64);

        buf.write_varint(light_section_count as i32);
        let full_bright_light = [0xFFu8; 2048];
        for _ in 0..light_section_count {
            buf.write_varint(2048);
            buf.extend_from_slice(&full_bright_light);
        }

        buf.write_varint(0);
    }
}
