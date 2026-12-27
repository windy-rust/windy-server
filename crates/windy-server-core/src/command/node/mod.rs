use crate::command::context::command_context::CommandContext;
use crate::command::context::command_source::CommandSource;

pub use windy_server_command::node::*;

pub mod attached {
    pub use windy_server_command::node::attached::*;
    pub type AttachedNode =
        windy_server_command::node::attached::AttachedNode<crate::command::CommandSource>;
    pub type RootAttachedNode =
        windy_server_command::node::attached::RootAttachedNode<crate::command::CommandSource>;
    pub type LiteralAttachedNode =
        windy_server_command::node::attached::LiteralAttachedNode<crate::command::CommandSource>;
    pub type CommandAttachedNode =
        windy_server_command::node::attached::CommandAttachedNode<crate::command::CommandSource>;
    pub type ArgumentAttachedNode =
        windy_server_command::node::attached::ArgumentAttachedNode<crate::command::CommandSource>;
}

pub mod detached {
    pub use windy_server_command::node::detached::*;
    pub type DetachedNode =
        windy_server_command::node::detached::DetachedNode<crate::command::CommandSource>;
    pub type LiteralDetachedNode =
        windy_server_command::node::detached::LiteralDetachedNode<crate::command::CommandSource>;
    pub type CommandDetachedNode =
        windy_server_command::node::detached::CommandDetachedNode<crate::command::CommandSource>;
    pub type ArgumentDetachedNode =
        windy_server_command::node::detached::ArgumentDetachedNode<crate::command::CommandSource>;
}

pub mod tree {
    pub use windy_server_command::node::tree::*;
    pub type Tree = windy_server_command::node::tree::Tree<crate::command::CommandSource>;
}

pub mod dispatcher {
    pub use windy_server_command::dispatcher::*;
    pub type CommandDispatcher =
        windy_server_command::dispatcher::CommandDispatcher<crate::command::CommandSource>;
}

pub type Command = windy_server_command::node::Command<CommandSource>;
pub type Requirement = windy_server_command::node::Requirement<CommandSource>;
pub type Requirements = windy_server_command::node::Requirements<CommandSource>;
pub type RedirectModifier = windy_server_command::node::RedirectModifier<CommandSource>;
pub type RedirectModifierResult = windy_server_command::node::RedirectModifierResult<CommandSource>;
pub type RedirectModifierExecutor =
    windy_server_command::node::RedirectModifierExecutor<CommandSource>;

/// A struct implementing this trait is able to run with a given context.
pub trait CommandExecutor: Sync + Send {
    /// Executes this executor for a command.
    fn execute(
        &self,
        context: &CommandContext,
    ) -> windy_server_command::node::CommandExecutorResult;
}

pub struct CommandExecutorAdapter<T>(pub T);

impl<T: CommandExecutor> windy_server_command::node::CommandExecutor<CommandSource>
    for CommandExecutorAdapter<T>
{
    fn execute(
        &self,
        context: &windy_server_command::context::command_context::CommandContext<'_, CommandSource>,
    ) -> windy_server_command::node::CommandExecutorResult {
        self.0.execute(context)
    }
}

pub struct ArcCommandExecutorAdapter(pub std::sync::Arc<dyn CommandExecutor>);

impl windy_server_command::node::CommandExecutor<CommandSource> for ArcCommandExecutorAdapter {
    fn execute(
        &self,
        context: &windy_server_command::context::command_context::CommandContext<'_, CommandSource>,
    ) -> windy_server_command::node::CommandExecutorResult {
        self.0.execute(context)
    }
}
