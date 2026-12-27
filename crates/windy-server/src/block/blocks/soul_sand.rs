use windy_server_macros::windy_server_block;

use crate::block::{BlockBehaviour, PathComputationType};

#[windy_server_block("minecraft:soul_sand")]
pub struct SoulSandBlock;

impl BlockBehaviour for SoulSandBlock {
    fn is_pathfindable(
        &self,
        _state: &windy_server_data::BlockState,
        _computation_type: PathComputationType,
    ) -> bool {
        false
    }
}
