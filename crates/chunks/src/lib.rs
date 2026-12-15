pub mod palette;

use bytes::{BufMut, BytesMut};
use palette::{pack_indices, PalettedContainer, SECTION_VOLUME};
use windy_blocks::BlockStateId;
use windy_protocol::codec::PacketWrite;
use windy_protocol::nbt::NetworkNbtWriter;

pub const WORLD_MIN_Y: i32 = -64;
pub const WORLD_HEIGHT: i32 = 384;
pub const SECTIONS_PER_CHUNK: usize = (WORLD_HEIGHT / 16) as usize;
pub const LIGHT_ARRAY_SIZE: usize = 2048;

#[derive(Debug, Clone)]
pub struct ChunkSection {
    blocks: Box<[BlockStateId; SECTION_VOLUME]>,
    non_empty_count: u16,
    biome_id: u32,
}

impl Default for ChunkSection {
    fn default() -> Self {
        Self::new_empty()
    }
}

impl ChunkSection {
    pub fn new_empty() -> Self {
        Self {
            blocks: Box::new([BlockStateId::AIR; SECTION_VOLUME]),
            non_empty_count: 0,
            biome_id: 0,
        }
    }

    #[inline]
    fn index(x: usize, y: usize, z: usize) -> usize {
        (y << 8) | (z << 4) | x
    }

    pub fn get_block(&self, x: usize, y: usize, z: usize) -> BlockStateId {
        self.blocks[Self::index(x & 15, y & 15, z & 15)]
    }

    pub fn set_block(&mut self, x: usize, y: usize, z: usize, state: BlockStateId) {
        let idx = Self::index(x & 15, y & 15, z & 15);
        let prev = self.blocks[idx];
        if !prev.is_air() && state.is_air() {
            self.non_empty_count = self.non_empty_count.saturating_sub(1);
        } else if prev.is_air() && !state.is_air() {
            self.non_empty_count = self.non_empty_count.saturating_add(1);
        }
        self.blocks[idx] = state;
    }

    pub fn write_to(&self, buf: &mut BytesMut) {
        buf.write_u16_be(self.non_empty_count);

        if self.non_empty_count == 0 {
            PalettedContainer::new_single(0).write_to(buf);
        } else {
            let mut raw = [0u32; SECTION_VOLUME];
            for (i, b) in self.blocks.iter().enumerate() {
                raw[i] = b.0;
            }
            PalettedContainer::from_block_states(&raw).write_to(buf);
        }

        PalettedContainer::new_single(self.biome_id).write_to(buf);
    }
}

#[derive(Debug, Clone)]
pub struct ChunkColumn {
    pub x: i32,
    pub z: i32,
    pub sections: Vec<ChunkSection>,
}

impl ChunkColumn {
    pub fn new(x: i32, z: i32) -> Self {
        let mut sections = Vec::with_capacity(SECTIONS_PER_CHUNK);
        for _ in 0..SECTIONS_PER_CHUNK {
            sections.push(ChunkSection::new_empty());
        }
        Self { x, z, sections }
    }

    pub fn set_block(&mut self, x: usize, y: i32, z: usize, state: BlockStateId) {
        let rel_y = y - WORLD_MIN_Y;
        if !(0..WORLD_HEIGHT).contains(&rel_y) {
            return;
        }
        let section_idx = (rel_y / 16) as usize;
        let local_y = (rel_y % 16) as usize;
        self.sections[section_idx].set_block(x, local_y, z, state);
    }

    pub fn get_block(&self, x: usize, y: i32, z: usize) -> BlockStateId {
        let rel_y = y - WORLD_MIN_Y;
        if !(0..WORLD_HEIGHT).contains(&rel_y) {
            return BlockStateId::AIR;
        }
        let section_idx = (rel_y / 16) as usize;
        let local_y = (rel_y % 16) as usize;
        self.sections[section_idx].get_block(x, local_y, z)
    }

    pub fn compute_motion_blocking_heightmap(&self) -> Vec<u64> {
        let mut heights = [0u16; 256];
        for z in 0..16 {
            for x in 0..16 {
                let mut highest = 0u16;
                for y in (WORLD_MIN_Y..(WORLD_MIN_Y + WORLD_HEIGHT)).rev() {
                    if !self.get_block(x, y, z).is_air() {
                        highest = (y - WORLD_MIN_Y + 1) as u16;
                        break;
                    }
                }
                heights[z * 16 + x] = highest;
            }
        }
        pack_indices(&heights, 9)
    }

    pub fn encode_chunk_and_light_packet(&self, buf: &mut BytesMut) {
        buf.write_i32_be(self.x);
        buf.write_i32_be(self.z);

        let heightmap_longs = self.compute_motion_blocking_heightmap();
        let mut nbt_buf = BytesMut::with_capacity(340);
        {
            let mut nbt = NetworkNbtWriter::begin_root_compound(&mut nbt_buf);
            nbt.write_long_array("MOTION_BLOCKING", &heightmap_longs);
            nbt.finish();
        }
        buf.extend_from_slice(&nbt_buf);

        let mut sections_data = BytesMut::with_capacity(16384);
        for section in &self.sections {
            section.write_to(&mut sections_data);
        }
        buf.write_varint(sections_data.len() as i32);
        buf.extend_from_slice(&sections_data);

        buf.write_varint(0);

        let light_section_count = SECTIONS_PER_CHUNK + 2;
        let mut full_mask = Vec::new();
        let mut mask_word: u64 = 0;
        for bit in 0..light_section_count {
            mask_word |= 1u64 << bit;
        }
        full_mask.push(mask_word);

        write_bitset(buf, &full_mask);
        write_bitset(buf, &[]);
        write_bitset(buf, &[]);
        write_bitset(buf, &full_mask);

        buf.write_varint(light_section_count as i32);
        let full_light = [0xFFu8; LIGHT_ARRAY_SIZE];
        for _ in 0..light_section_count {
            buf.write_varint(LIGHT_ARRAY_SIZE as i32);
            buf.put_slice(&full_light);
        }

        buf.write_varint(0);
    }
}

fn write_bitset(buf: &mut BytesMut, words: &[u64]) {
    buf.write_varint(words.len() as i32);
    for &w in words {
        buf.put_u64(w);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chunk_encoding_non_empty() {
        let mut chunk = ChunkColumn::new(0, 0);
        chunk.set_block(0, -64, 0, BlockStateId::BEDROCK);
        chunk.set_block(0, -60, 0, BlockStateId::GRASS_BLOCK);

        let mut buf = BytesMut::new();
        chunk.encode_chunk_and_light_packet(&mut buf);
        assert!(buf.len() > 50_000);
    }
}
