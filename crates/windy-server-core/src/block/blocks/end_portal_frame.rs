use windy_server_data::{BlockState, BlockStateId};
use windy_server_macros::windy_server_block;

use crate::{
    block::{BlockBehaviour, GetComparatorOutputArgs, OnPlaceArgs, PathComputationType},
    entity::EntityBase,
};

type EndPortalFrameProperties = windy_server_data::block_properties::EndPortalFrameLikeProperties;

#[windy_server_block("minecraft:end_portal_frame")]
pub struct EndPortalFrameBlock;

impl BlockBehaviour for EndPortalFrameBlock {
    fn on_place(&self, args: OnPlaceArgs<'_>) -> BlockStateId {
        let mut end_portal_frame_props = EndPortalFrameProperties::default(args.block);
        end_portal_frame_props.facing = args.player.get_entity().get_horizontal_facing().opposite();

        end_portal_frame_props.to_state_id(args.block)
    }

    /// A frame with an eye reads full strength.
    fn get_comparator_output(&self, args: GetComparatorOutputArgs<'_>) -> Option<u8> {
        let props = EndPortalFrameProperties::from_state_id(args.state.id);
        Some(if props.eye { 15 } else { 0 })
    }

    fn is_pathfindable(&self, _state: &BlockState, _computation_type: PathComputationType) -> bool {
        false
    }
}
