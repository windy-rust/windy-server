use std::sync::Arc;
use windy_server_data::BlockDirection;
use windy_server_macros::{Event, cancellable};
use windy_server_util::math::position::BlockPos;

use crate::{entity::EntityBase, world::World};

/// An event that occurs when a bell is rung.
#[cancellable]
#[derive(Event, Clone)]
#[event(cancel_only)]
pub struct BellRingEvent {
    pub block_pos: BlockPos,
    pub world: Arc<World>,
    pub entity: Option<Arc<dyn EntityBase>>,
    pub direction: Option<BlockDirection>,
}

impl BellRingEvent {
    #[must_use]
    pub const fn new(
        block_pos: BlockPos,
        world: Arc<World>,
        entity: Option<Arc<dyn EntityBase>>,
        direction: Option<BlockDirection>,
    ) -> Self {
        Self {
            block_pos,
            world,
            entity,
            direction,
            cancelled: false,
        }
    }
}
