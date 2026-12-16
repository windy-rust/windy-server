use dashmap::DashMap;
use std::sync::{Arc, RwLock};
use windy_blocks::BlockStateId;
use windy_chunks::ChunkColumn;

pub struct World {
    pub name: String,
    chunks: DashMap<(i32, i32), Arc<RwLock<ChunkColumn>>>,
}

impl World {
    pub fn new_flat(name: &str) -> Self {
        Self {
            name: name.to_string(),
            chunks: DashMap::new(),
        }
    }

    pub fn get_or_generate_chunk(&self, cx: i32, cz: i32) -> ChunkColumn {
        if let Some(existing) = self.chunks.get(&(cx, cz)) {
            return existing.read().unwrap().clone();
        }
        let generated = Self::generate_flat_chunk(cx, cz);
        let entry = self
            .chunks
            .entry((cx, cz))
            .or_insert_with(|| Arc::new(RwLock::new(generated)));
        let col = entry.read().unwrap().clone();
        col
    }

    pub fn get_block_world(&self, wx: i32, wy: i32, wz: i32) -> BlockStateId {
        let cx = wx >> 4;
        let cz = wz >> 4;
        let lx = (wx & 15) as usize;
        let lz = (wz & 15) as usize;
        let chunk_arc = self
            .chunks
            .entry((cx, cz))
            .or_insert_with(|| Arc::new(RwLock::new(Self::generate_flat_chunk(cx, cz))));
        let guard = chunk_arc.read().unwrap();
        guard.get_block(lx, wy, lz)
    }

    pub fn set_block_world(&self, wx: i32, wy: i32, wz: i32, state: BlockStateId) -> bool {
        if !(-64..320).contains(&wy) {
            return false;
        }
        let cx = wx >> 4;
        let cz = wz >> 4;
        let lx = (wx & 15) as usize;
        let lz = (wz & 15) as usize;

        let chunk_arc = self
            .chunks
            .entry((cx, cz))
            .or_insert_with(|| Arc::new(RwLock::new(Self::generate_flat_chunk(cx, cz))));
        let mut guard = chunk_arc.write().unwrap();
        guard.set_block(lx, wy, lz, state);
        true
    }

    pub fn loaded_chunk_count(&self) -> usize {
        self.chunks.len()
    }

    fn generate_flat_chunk(cx: i32, cz: i32) -> ChunkColumn {
        let mut col = ChunkColumn::new(cx, cz);
        for z in 0..16 {
            for x in 0..16 {
                col.set_block(x, -64, z, BlockStateId::BEDROCK);
                col.set_block(x, -63, z, BlockStateId::DIRT);
                col.set_block(x, -62, z, BlockStateId::DIRT);
                col.set_block(x, -61, z, BlockStateId::DIRT);
                col.set_block(x, -60, z, BlockStateId::GRASS_BLOCK);
            }
        }
        col
    }
}
