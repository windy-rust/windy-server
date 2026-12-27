use std::sync::Arc;
use windy_server_macros::{Event, cancellable};
use windy_server_util::math::position::BlockPos;

use crate::world::World;

/// An event that occurs when leaves decay naturally.
#[cancellable]
#[derive(Event, Clone)]
#[event(cancel_only)]
pub struct LeavesDecayEvent {
    pub block_pos: BlockPos,
    pub world: Arc<World>,
}

impl LeavesDecayEvent {
    #[must_use]
    pub const fn new(block_pos: BlockPos, world: Arc<World>) -> Self {
        Self {
            block_pos,
            world,
            cancelled: false,
        }
    }
}
