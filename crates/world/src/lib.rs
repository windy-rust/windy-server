use dashmap::DashMap;
use std::sync::Arc;
use windy_blocks::BlockStateId;
use windy_chunks::ChunkColumn;

pub struct World {
    pub name: String,
    chunks: DashMap<(i32, i32), Arc<ChunkColumn>>,
}

impl World {
    pub fn new_flat(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            chunks: DashMap::new(),
        }
    }

    pub fn get_or_generate_chunk(&self, cx: i32, cz: i32) -> Arc<ChunkColumn> {
        if let Some(existing) = self.chunks.get(&(cx, cz)) {
            return Arc::clone(&existing);
        }

        let generated = Arc::new(Self::generate_flat_chunk(cx, cz));
        self.chunks.insert((cx, cz), Arc::clone(&generated));
        generated
    }

    pub fn set_block_world(&self, x: i32, y: i32, z: i32, state: BlockStateId) -> bool {
        if !(-64..320).contains(&y) {
            return false;
        }
        let cx = x.div_euclid(16);
        let cz = z.div_euclid(16);
        let lx = x.rem_euclid(16) as usize;
        let lz = z.rem_euclid(16) as usize;

        let current = self.get_or_generate_chunk(cx, cz);
        let mut updated = (*current).clone();
        updated.set_block(lx, y, lz, state);
        self.chunks.insert((cx, cz), Arc::new(updated));
        true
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

    pub fn loaded_chunk_count(&self) -> usize {
        self.chunks.len()
    }
}
