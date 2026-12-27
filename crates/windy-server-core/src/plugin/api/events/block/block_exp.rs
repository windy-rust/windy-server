use std::sync::Arc;
use windy_server_macros::Event;
use windy_server_util::math::position::BlockPos;

use crate::world::World;

/// An event that occurs when a block gives experience (e.g. mining ore).
#[derive(Event, Clone)]
#[event(writeback = "selective")]
pub struct BlockExpEvent {
    pub block_pos: BlockPos,
    pub world: Arc<World>,
    #[event(writable)]
    pub exp: i32,
}

impl BlockExpEvent {
    #[must_use]
    pub const fn new(block_pos: BlockPos, world: Arc<World>, exp: i32) -> Self {
        Self {
            block_pos,
            world,
            exp,
        }
    }
}
