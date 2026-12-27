use windy_server_world::chunk::ChunkData;

// v0.2 reconstructs a synthetic chunk from the two coordinates on replacement.
pub(super) fn chunk(x: i32, z: i32) -> ChunkData {
    ChunkData {
        section: windy_server_world::chunk::ChunkSections::new(24, -64),
        heightmap: std::sync::Mutex::new(windy_server_world::chunk::ChunkHeightmaps::default()),
        x,
        z,
        block_ticks: windy_server_world::tick::scheduler::ChunkTickScheduler::default(),
        fluid_ticks: windy_server_world::tick::scheduler::ChunkTickScheduler::default(),
        block_entity_snapshot_revision: std::sync::atomic::AtomicU64::new(0),
        pending_block_entities: std::sync::Mutex::new(std::collections::HashMap::default()),
        light_engine: std::sync::Mutex::new(windy_server_world::chunk::ChunkLight::default()),
        light_populated: std::sync::atomic::AtomicBool::new(false),
        status: windy_server_data::chunk::ChunkStatus::Empty,
        blending_data: None,
        dirty: std::sync::atomic::AtomicBool::new(false),
        inhabited_time: std::sync::atomic::AtomicU64::new(0),
        custom_data: std::sync::Mutex::new(windy_server_nbt::compound::NbtCompound::new()),
        sky_light_height_cache: std::sync::atomic::AtomicU32::new(0),
        preserved_tags: std::sync::Mutex::new(windy_server_nbt::compound::NbtCompound::new()),
        structure_spawn_bounds: windy_server_world::chunk::StructureSpawnCache::empty(),
    }
}
