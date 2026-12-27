pub mod level_chunk;
pub mod light;
pub mod util;

pub use level_chunk::CChunkData;
pub use light::ChunkLightExt;

use windy_server_world::biome::cached_chunk_resolver::CachedChunkBiomeResolver;
use windy_server_world::chunk::ChunkData;
use windy_server_world::chunk::palette::SectionBiomePalette;
use windy_server_world::level::Level;

#[must_use]
pub fn section_biomes(chunk: &ChunkData, level: &Level) -> Box<[SectionBiomePalette]> {
    CachedChunkBiomeResolver::new(chunk, &level.loaded_chunks, level.biome_zoom_seed())
        .fill_sections()
}
