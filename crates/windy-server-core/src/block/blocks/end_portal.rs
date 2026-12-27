use crate::block::BlockBehaviour;
use crate::block::GetInsideCollisionShapeArgs;
use crate::block::OnEntityCollisionArgs;
use crate::block::PlacedArgs;
use crate::block::entities::end_portal::EndPortalBlockEntity;
use windy_server_data::block_properties::COLLISION_SHAPES;
use windy_server_data::dimension::Dimension;
use windy_server_macros::windy_server_block;
use windy_server_util::math::boundingbox::BoundingBox;

#[windy_server_block("minecraft:end_portal")]
pub struct EndPortalBlock;

impl BlockBehaviour for EndPortalBlock {
    fn get_inside_collision_shape(&self, args: GetInsideCollisionShapeArgs<'_>) -> BoundingBox {
        // End portals use their single outline box for contact, despite having no collision.
        COLLISION_SHAPES[usize::from(args.state.outline_shapes[0])]
    }

    fn on_entity_collision(&self, args: OnEntityCollisionArgs<'_>) {
        if let Some(player) = args.entity.get_player() {
            player.on_inside_end_portal(args.block);
        }
        let target_world = if args.world.dimension == Dimension::THE_END {
            args.server.find_respawn_dimension()
        } else if let Some(end) = args.server.get_loaded_world(&Dimension::THE_END) {
            end
        } else {
            return;
        };
        args.entity.get_entity().try_use_portal(
            args.entity,
            target_world,
            *args.position,
            crate::world::portal::PortalType::End,
        );
    }

    fn placed(&self, args: PlacedArgs<'_>) {
        let nbt = EndPortalBlockEntity::create_nbt(*args.position);
        args.world.add_block_entity_nbt(*args.position, &nbt);
    }
}
