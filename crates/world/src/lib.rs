use dashmap::DashMap;
use std::sync::Arc;
use windy_blocks::BlockStateId;
use windy_chunks::ChunkColumn;

pub trait WorldGenerator: Send + Sync {
    fn generate_chunk(&self, chunk_x: i32, chunk_z: i32) -> ChunkColumn;
}

pub struct FlatWorldGenerator;

impl WorldGenerator for FlatWorldGenerator {
    fn generate_chunk(&self, chunk_x: i32, chunk_z: i32) -> ChunkColumn {
        let mut chunk = ChunkColumn::new(chunk_x, chunk_z);
        for z in 0..16 {
            for x in 0..16 {
                chunk.set_block(x, -64, z, BlockStateId::BEDROCK);
                chunk.set_block(x, -63, z, BlockStateId::DIRT);
                chunk.set_block(x, -62, z, BlockStateId::DIRT);
                chunk.set_block(x, -61, z, BlockStateId::DIRT);
                chunk.set_block(x, -60, z, BlockStateId::GRASS_BLOCK);
            }
        }
        chunk
    }
}

pub struct World {
    pub name: String,
    chunks: DashMap<(i32, i32), Arc<ChunkColumn>>,
    generator: Box<dyn WorldGenerator>,
}

impl World {
    pub fn new_flat(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            chunks: DashMap::new(),
            generator: Box::new(FlatWorldGenerator),
        }
    }

    pub fn get_or_generate_chunk(&self, chunk_x: i32, chunk_z: i32) -> Arc<ChunkColumn> {
        if let Some(existing) = self.chunks.get(&(chunk_x, chunk_z)) {
            return Arc::clone(&existing);
        }
        let generated = Arc::new(self.generator.generate_chunk(chunk_x, chunk_z));
        self.chunks
            .entry((chunk_x, chunk_z))
            .or_insert_with(|| Arc::clone(&generated));
        generated
    }

    pub fn loaded_chunk_count(&self) -> usize {
        self.chunks.len()
    }
}
