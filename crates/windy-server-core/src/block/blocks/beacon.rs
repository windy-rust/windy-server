use std::sync::Arc;
use std::sync::Mutex;

use crate::block::entities::beacon::BeaconBlockEntity;
use windy_server_data::translation;
use windy_server_inventory::beacon_screen_handler::create_beacon_handler;
use windy_server_inventory::player::player_inventory::PlayerInventory;
use windy_server_inventory::screen_handler::{
    InventoryPlayer, ScreenHandlerFactory, SharedScreenHandler,
};
use windy_server_macros::windy_server_block;
use windy_server_util::text::TextComponent;

use crate::block::registry::BlockActionResult;
use crate::block::{BlockBehaviour, GetScreenHandlerFactoryArgs, NormalUseArgs};

struct BeaconScreenFactory(Arc<BeaconBlockEntity>);

impl ScreenHandlerFactory for BeaconScreenFactory {
    fn create_screen_handler(
        &self,
        sync_id: u8,
        player_inventory: &Arc<PlayerInventory>,
        _player: &dyn InventoryPlayer,
    ) -> Option<SharedScreenHandler> {
        let concrete_handler = create_beacon_handler(sync_id, player_inventory, self.0.clone());
        let concrete_arc = Arc::new(Mutex::new(concrete_handler));

        Some(concrete_arc as SharedScreenHandler)
    }

    fn get_display_name(&self) -> TextComponent {
        windy_server_macros::translate_cross!(
            translation::java::CONTAINER_BEACON,
            translation::bedrock::CONTAINER_BEACON
        )
    }
}

#[windy_server_block("minecraft:beacon")]
pub struct BeaconBlock;

impl BlockBehaviour for BeaconBlock {
    fn normal_use(&self, args: NormalUseArgs<'_>) -> BlockActionResult {
        if let Some(factory) = self.get_screen_handler_factory(GetScreenHandlerFactoryArgs {
            server: args.server,
            world: args.world,
            block: args.block,
            position: args.position,
            player: args.player,
        }) {
            args.player
                .open_handled_screen(factory.as_ref(), Some(*args.position));
            args.player.increment_stat(
                windy_server_data::statistic::StatisticCategory::Custom,
                windy_server_data::statistic::CustomStatistic::InteractWithBeacon as i32,
                1,
            );
        }
        BlockActionResult::Success
    }

    fn get_screen_handler_factory(
        &self,
        args: GetScreenHandlerFactoryArgs<'_>,
    ) -> Option<Box<dyn ScreenHandlerFactory>> {
        let block_entity = args.world.get_block_entity(args.position)?;
        let entity: Arc<dyn std::any::Any + Send + Sync> = block_entity;
        let beacon = entity.downcast::<BeaconBlockEntity>().ok()?;
        Some(Box::new(BeaconScreenFactory(beacon)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entity::{EntityBase, ai::test_support};
    use crate::test_support::TestServer;
    use windy_server_command::{snbt::SnbtParser, string_reader::StringReader};
    use windy_server_data::{Block, dimension::Dimension, item_stack::ItemStack};
    use windy_server_util::math::position::BlockPos;
    use windy_server_world::{chunk::ChunkData, world::BlockFlags};

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn beacon_lock_checks_the_held_key_before_opening()
    -> Result<(), Box<dyn std::error::Error>> {
        let server = TestServer::new();
        let world = server.get_world_from_dimension(&Dimension::OVERWORLD);
        let (player, _peer) = test_support::java_sound_recipient(&server, &world, "Key")?;
        let pos = BlockPos::new(8, 64, 8);
        player.get_entity().set_pos(pos.to_centered_f64());
        world
            .level
            .loaded_chunks
            .insert(pos.chunk_position(), ChunkData::empty_sync(0, 0));
        world.set_block_state(&pos, Block::BEACON.default_state.id, BlockFlags::NOTIFY_ALL);
        let lock = SnbtParser::parse_for_commands(&mut StringReader::new(
            r#"{lock:{items:"minecraft:diamond_pickaxe",predicates:{"minecraft:damage":{damage:{max:10}},"minecraft:enchantments":[{enchantments:"minecraft:fortune",levels:3}]}}}"#,
        )).unwrap();
        let beacon = world.get_block_entity(&pos).ok_or("missing beacon")?;
        beacon
            .as_any()
            .downcast_ref::<BeaconBlockEntity>()
            .ok_or("wrong entity")?
            .load_additional(lock.extract_compound().ok_or("invalid lock")?);
        let factory = BeaconBlock
            .get_screen_handler_factory(GetScreenHandlerFactoryArgs {
                server: &server,
                world: &world,
                block: &Block::BEACON,
                position: &pos,
                player: &player,
            })
            .ok_or("no beacon menu")?;
        let open = || {
            player
                .open_handled_screen(factory.as_ref(), Some(pos))
                .is_some()
        };
        let mut key = ItemStack::new(1, &windy_server_data::item::Item::DIAMOND_PICKAXE);
        player.inventory().set_held_item(key.clone());
        assert!(!open());
        let enchanted = SnbtParser::parse_for_commands(&mut StringReader::new(
            r#"{id:"minecraft:diamond_pickaxe",components:{"minecraft:enchantments":{"minecraft:fortune":3,"minecraft:efficiency":2}}}"#,
        )).unwrap();
        key = ItemStack::read_item_stack(enchanted.extract_compound().unwrap())
            .ok_or("invalid key")?;
        key.set_damage(11);
        player.inventory().set_held_item(key.clone());
        assert!(!open());
        key.set_damage(10);
        player.inventory().set_held_item(key);
        assert!(open());
        Ok(())
    }
}
