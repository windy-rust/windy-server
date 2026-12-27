use crate::block::{
    BlockBehaviour, GetStateForNeighborUpdateArgs, OnPlaceArgs, PathComputationType,
};
use windy_server_data::{
    BlockState, BlockStateId,
    block_properties::ConduitProperties,
    fluid::Fluid,
    tag::{self, Taggable},
};
use windy_server_macros::windy_server_block;
use windy_server_world::tick::TickPriority;

#[windy_server_block("minecraft:conduit")]
pub struct ConduitBlock;

impl BlockBehaviour for ConduitBlock {
    fn on_place(&self, args: OnPlaceArgs<'_>) -> BlockStateId {
        let (fluid, state) = args.world.get_fluid_and_fluid_state(args.position);
        ConduitProperties {
            waterlogged: fluid.has_tag(&tag::Fluid::MINECRAFT_WATER)
                && state.level == Fluid::WATER.default_state().level,
        }
        .to_state_id(args.block)
    }

    fn is_pathfindable(&self, _state: &BlockState, _computation_type: PathComputationType) -> bool {
        false
    }

    fn get_state_for_neighbor_update(
        &self,
        args: GetStateForNeighborUpdateArgs<'_>,
    ) -> BlockStateId {
        if args.state_id.is_waterlogged() {
            args.world.schedule_fluid_tick(
                &Fluid::WATER,
                *args.position,
                Fluid::WATER.flow.tick_delay,
                TickPriority::Normal,
            );
        }
        args.state_id
    }
}
