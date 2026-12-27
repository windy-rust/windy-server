use std::borrow::Cow;
use windy_server_data::packet::CURRENT_MC_VERSION;
use windy_server_util::text::click::ClickEvent;
use windy_server_util::text::hover::HoverEvent;
use windy_server_util::text::{TextComponent, color::NamedColor};
use windy_server_util::translation::get_translation_text;

use windy_server_util::PermissionLvl;
use windy_server_util::permission::{Permission, PermissionDefault, PermissionRegistry};

use crate::command::argument_builder::{ArgumentBuilder, command, literal};
use crate::command::context::command_context::CommandContext;
use crate::command::node::dispatcher::CommandDispatcher;
use crate::command::node::{CommandExecutor, CommandExecutorResult};

use crate::{GIT_HASH, GIT_HASH_FULL};

const DESCRIPTION: &str = "Display information about windy-server.";
const PERMISSION: &str = "windy-server:command.windy-server";
struct Executor;
struct ContributorsExecutor;
const CARGO_PKG_VERSION: &str = env!("CARGO_PKG_VERSION");

impl CommandExecutor for Executor {
    fn execute(&self, context: &CommandContext) -> CommandExecutorResult {
        let locale = context.source.output.get_locale();
        let profile = if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        };
        let version_string = format!("{CARGO_PKG_VERSION} (Commit: {GIT_HASH}/{profile})");
        let mut msg = TextComponent::text("");

        let version_translation = get_translation_text(
            "windy-server:commands.windy-server.version",
            locale,
            vec![TextComponent::text(version_string).0],
        );
        msg = msg.add_child(
            TextComponent::text(version_translation.clone())
                .hover_event(HoverEvent::show_text(TextComponent::text(format!(
                    "Commit: {GIT_HASH_FULL}\n\nClick to copy version\nRun /windy-server contributors to see all contributors"
                ))))
                .click_event(ClickEvent::CopyToClipboard {
                    value: Cow::from(version_translation.replace('\n', "")),
                })
                .color_named(NamedColor::Green),
        );

        let desc_translation = get_translation_text(
            "windy-server:commands.windy-server.description",
            locale,
            vec![],
        );
        let desc_hover_translation = get_translation_text(
            "windy-server:commands.windy-server.description.hover",
            locale,
            vec![],
        );
        msg = msg.add_child(
            TextComponent::text(desc_translation.clone())
                .click_event(ClickEvent::CopyToClipboard {
                    value: Cow::from(desc_translation.replace('\n', "")),
                })
                .hover_event(HoverEvent::show_text(TextComponent::text(
                    desc_hover_translation,
                )))
                .color_named(NamedColor::White),
        );

        let mc_version_translation = get_translation_text(
            "windy-server:commands.windy-server.minecraft_version",
            locale,
            vec![
                TextComponent::text(CURRENT_MC_VERSION.to_string()).0,
                TextComponent::text(CURRENT_MC_VERSION.protocol_version().to_string()).0,
            ],
        );
        let mc_version_hover_translation = get_translation_text(
            "windy-server:commands.windy-server.minecraft_version.hover",
            locale,
            vec![],
        );
        msg = msg.add_child(
            TextComponent::text(mc_version_translation.clone())
                .click_event(ClickEvent::CopyToClipboard {
                    value: Cow::from(mc_version_translation.replace('\n', "")),
                })
                .hover_event(HoverEvent::show_text(TextComponent::text(
                    mc_version_hover_translation,
                )))
                .color_named(NamedColor::Gold),
        );

        let github_translation =
            get_translation_text("windy-server:commands.windy-server.github", locale, vec![]);
        let github_hover_translation = get_translation_text(
            "windy-server:commands.windy-server.github.hover",
            locale,
            vec![],
        );
        msg = msg.add_child(
            TextComponent::text(github_translation)
                .click_event(ClickEvent::OpenUrl {
                    url: Cow::from("https://github.com/windy-rust/windy-server"),
                })
                .hover_event(HoverEvent::show_text(TextComponent::text(
                    github_hover_translation,
                )))
                .color_named(NamedColor::Blue)
                .bold()
                .underlined(),
        );

        msg = msg.add_child(TextComponent::text("  "));

        msg = msg.add_child(
            TextComponent::text("[Contributors]")
                .click_event(ClickEvent::RunCommand {
                    command: Cow::from("/windy-server contributors"),
                })
                .hover_event(HoverEvent::show_text(TextComponent::text(
                    "Click to run /windy-server contributors",
                )))
                .color_named(NamedColor::Yellow)
                .bold()
                .underlined(),
        );

        context.source.send_message(msg);

        Ok(1)
    }
}

impl CommandExecutor for ContributorsExecutor {
    fn execute(&self, context: &CommandContext) -> CommandExecutorResult {
        let url = "https://github.com/windy-rust/windy-server/graphs/contributors";
        context.source.send_message(
            TextComponent::text(url)
                .click_event(ClickEvent::OpenUrl {
                    url: Cow::from(url),
                })
                .color_named(NamedColor::Blue)
                .underlined(),
        );
        Ok(1)
    }
}

pub fn register(dispatcher: &mut CommandDispatcher, registry: &PermissionRegistry) {
    registry.register_permission_or_panic(Permission::new(
        PERMISSION,
        DESCRIPTION,
        PermissionDefault::Op(PermissionLvl::Zero),
    ));

    dispatcher.register_with_aliases(
        command("windy-server", DESCRIPTION)
            .requires(PERMISSION)
            .then(literal("contributors").executes(ContributorsExecutor))
            .executes(Executor),
        &["version"],
    );
}
