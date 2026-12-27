use std::sync::Arc;
use windy_server_data::item_stack::ItemStack;
use windy_server_macros::{Event, cancellable};
use windy_server_util::math::position::BlockPos;

use crate::world::World;

/// An event that occurs when a block dispenses loot (e.g. vault, trial spawner).
#[cancellable]
#[derive(Event, Clone)]
#[event(cancel_only)]
pub struct BlockDispenseLootEvent {
    pub block_pos: BlockPos,
    pub world: Arc<World>,
    pub items: Vec<ItemStack>,
}

impl BlockDispenseLootEvent {
    #[must_use]
    pub const fn new(block_pos: BlockPos, world: Arc<World>, items: Vec<ItemStack>) -> Self {
        Self {
            block_pos,
            world,
            items,
            cancelled: false,
        }
    }
}
