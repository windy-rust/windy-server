use windy_server_data::BlockStateId;
use windy_server_macros::windy_server_block_from_tag;

use crate::block::BlockBehaviour;
use crate::block::OnPlaceArgs;

type LogProperties = windy_server_data::block_properties::PaleOakWoodLikeProperties;

#[windy_server_block_from_tag("minecraft:logs")]
pub struct LogBlock;

impl BlockBehaviour for LogBlock {
    fn on_place(&self, args: OnPlaceArgs<'_>) -> BlockStateId {
        let mut log_props = LogProperties::default(args.block);
        log_props.axis = args.direction.to_axis();

        log_props.to_state_id(args.block)
    }
}
