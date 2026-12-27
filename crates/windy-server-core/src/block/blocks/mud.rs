use windy_server_macros::windy_server_block;

use crate::block::{BlockBehaviour, PathComputationType};

#[windy_server_block("minecraft:mud")]
pub struct MudBlock;

impl BlockBehaviour for MudBlock {
    fn is_pathfindable(
        &self,
        _state: &windy_server_data::BlockState,
        _computation_type: PathComputationType,
    ) -> bool {
        false
    }
}
