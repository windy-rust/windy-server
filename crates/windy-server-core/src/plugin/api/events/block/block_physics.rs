use std::sync::Arc;

use windy_server_macros::{Event, cancellable};
use windy_server_util::math::position::BlockPos;

use crate::world::World;

/// An event that occurs when a block physics check is run.
#[cancellable]
#[derive(Event, Clone)]
pub struct BlockPhysicsEvent {
    pub world: Arc<World>,
    pub block_pos: BlockPos,
    pub changed_pos: BlockPos,
}

impl BlockPhysicsEvent {
    #[must_use]
    pub const fn new(world: Arc<World>, block_pos: BlockPos, changed_pos: BlockPos) -> Self {
        Self {
            world,
            block_pos,
            changed_pos,
            cancelled: false,
        }
    }
}
