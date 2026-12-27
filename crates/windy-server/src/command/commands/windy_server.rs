use windy_server_util::text::TextComponent;

use windy_server_util::PermissionLvl;
use windy_server_util::permission::{Permission, PermissionDefault, PermissionRegistry};

use crate::command::argument_builder::{ArgumentBuilder, command};
use crate::command::context::command_context::CommandContext;
use crate::command::node::dispatcher::CommandDispatcher;
use crate::command::node::{CommandExecutor, CommandExecutorResult};

const NAMES: [&str; 3] = ["windy-server", "version", "ver"];
const DESCRIPTION: &str = "Display information about windy-server.";
const PERMISSION: &str = "windy-server:command.windy-server";


struct Executor;

impl CommandExecutor for Executor {
    fn execute(&self, context: &CommandContext) -> CommandExecutorResult {
        let version = env!("CARGO_PKG_VERSION");
        let commit = env!("GIT_HASH");
        context.source.send_message(TextComponent::text(format!("windy-server {version} ({commit})\nhttps://github.com/windy-rust/windy-server")));
        Ok(1)
    }
}

pub fn register(dispatcher: &mut CommandDispatcher, registry: &PermissionRegistry) {
    registry.register_permission_or_panic(Permission::new(
        PERMISSION,
        DESCRIPTION,
        PermissionDefault::Op(PermissionLvl::Zero),
    ));

    for name in NAMES {
        dispatcher.register(
            command(name, DESCRIPTION)
                .requires(PERMISSION)
                .executes(Executor),
        );
    }
}
