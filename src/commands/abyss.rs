//! The `/abyss` command.
//!
//! Moves a player into any layer of the Abyss directly, without ascending through the Abyss in
//! between, so the Curse of the Abyss is never inflicted. `item` gives the sender one custom
//! item, so the item path can be exercised before anything else produces one. `spawn` places a
//! custom mob or trader near the sender.
//!
//! # Usage
//!
//! ```text
//! /abyss <layer> [player]
//! /abyss item <item>
//! /abyss spawn <entity>
//! ```
//!
//! - `<layer>` — `orth`, `first` … `seventh`, or `1` … `8`, case-insensitive
//! - `[player]` — who to move; only used when the command comes from **console**, since a
//!   player sender is always moved themselves
//! - `<item>` — a custom item's display name, case-insensitive, e.g. `beniguma fur`
//! - `<entity>` — a custom mob or trader's display name, case-insensitive
//!
//! Layer, item and entity tab-completion uses server-side suggestions.
//!
//! # Permissions
//!
//! | Node                          | Default                    |
//! | ----------------------------- | -------------------------- |
//! | `mine_in_abyss:command.abyss` | granted to ops at level 3+ |

use pumpkin_plugin_api::command::{
    Arg, ArgumentType, Command, CommandError, CommandNode, CommandSender, CommandSuggestion,
    CommandSuggestions, ConsumedArgs, StringType, SuggestionRequest,
};
use pumpkin_plugin_api::commands::{CommandHandler, CommandSuggestionHandler};
use pumpkin_plugin_api::text::TextComponent;
use pumpkin_plugin_api::wit::pumpkin::plugin::permission::{
    Permission, PermissionDefault, PermissionLevel,
};
use pumpkin_plugin_api::{Context, Server};

use crate::commands::command::Command as RegisterCommand;
use crate::entities::villagers::catalogue as traders;
use crate::items::catalogue;
use crate::layer::Layer;

/// Command usage shown when no executable branch was supplied.
const USAGE: &str = "Usage: /abyss <layer> [player], /abyss item <item>, or /abyss spawn <entity>.";

/// The `/abyss` command, registration and executor.
///
/// The struct is empty: it exists so the command can implement [`RegisterCommand`] and
/// [`CommandHandler`], keeping both next to the tree they describe.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Abyss;

impl RegisterCommand for Abyss {
    fn names() -> &'static [&'static str] {
        &["abyss", "mia"]
    }

    fn description() -> &'static str {
        "Move to a layer of the Abyss without the curse"
    }

    async fn register(context: &Context) {
        let names: Vec<String> = Self::names().iter().map(ToString::to_string).collect();

        let layer_leaf =
            CommandNode::argument("layer", &ArgumentType::String(StringType::SingleWord)).suggest(
                ValueSuggestions {
                    values: layer_values,
                },
            );
        let layer_with_player =
            CommandNode::argument("layer", &ArgumentType::String(StringType::SingleWord)).suggest(
                ValueSuggestions {
                    values: layer_values,
                },
            );
        let player = CommandNode::argument("player", &ArgumentType::Players);

        let item = CommandNode::argument("item", &ArgumentType::String(StringType::Greedy))
            .suggest(ValueSuggestions {
                values: item_values,
            });

        let entity = CommandNode::argument("entity", &ArgumentType::String(StringType::Greedy))
            .suggest(ValueSuggestions {
                values: entity_values,
            });

        let command = Command::new(&names, Self::description())
            .then(layer_with_player.then(player).execute(Abyss))
            .then(layer_leaf.execute(Abyss))
            .then(
                CommandNode::literal("item")
                    .then(item.execute(Abyss))
                    .execute(Abyss),
            )
            .then(
                CommandNode::literal("spawn")
                    .then(entity.execute(Abyss))
                    .execute(Abyss),
            )
            .execute(Abyss);

        context
            .register_command(command, Self::permission_node())
            .await;

        context
            .register_permission(&Permission {
                node: Self::permission_node(),
                description: Self::description().to_string(),
                default: PermissionDefault::Op(PermissionLevel::Three),
                children: vec![],
            })
            .unwrap_or_else(|_| Self::fail("Abyss"));
    }
}

impl CommandHandler for Abyss {
    async fn handle(
        &self,
        sender: CommandSender,
        server: Server,
        args: ConsumedArgs,
    ) -> Result<i32, CommandError> {
        if let Arg::Msg(item) = args.get_value("item") {
            return Ok(give(&sender, &item).await);
        }

        if let Arg::Msg(entity) = args.get_value("entity") {
            return Ok(spawn(&sender, &entity).await);
        }

        let Arg::Simple(layer) = args.get_value("layer") else {
            return Err(CommandError::InvalidConsumption(None));
        };

        if layer.is_empty() {
            sender.send_error(TextComponent::text(USAGE));
            return Ok(0);
        }

        let Some(layer) = Layer::from_id(&layer) else {
            sender.send_error(TextComponent::text(&format!(
                "Unknown layer '{layer}'. Expected one of: {}.",
                Layer::id_list()
            )));
            return Ok(0);
        };

        let target = match sender.as_player() {
            Some(player) => Some(player),
            None => match args.get_value("player") {
                Arg::Players(players) if players.len() == 1 => players.into_iter().next(),
                Arg::Players(players) if players.len() > 1 => {
                    sender.send_error(TextComponent::text("Select exactly one player."));
                    return Ok(0);
                }
                _ => None,
            },
        };

        let Some(player) = target else {
            sender.send_error(TextComponent::text("Console must name the player to move."));
            return Ok(0);
        };

        let Some(world) = server.get_world_by_name(&layer.world()) else {
            sender.send_error(TextComponent::text(&format!(
                "The world for {} is not available.",
                layer.id()
            )));
            return Ok(0);
        };

        let (x, _, z) = player.get_position();
        player
            .teleport(
                (x, Layer::entry_y(f64::from(world.get_max_y())), z),
                None,
                None,
                world,
            )
            .await;

        sender.send_message(TextComponent::text(&format!(
            "Moved {} to {}.",
            player.get_name(),
            layer.id()
        )));
        Ok(1)
    }
}

/// Gives the sender one item named `name`.
///
/// Only a player can be given one: the console has no inventory, and the argument names an
/// item rather than a recipient, so there is nothing to hand it to.
///
/// The host fills matching partial stacks and empty slots. A full inventory is reported rather
/// than silently dropping the item.
async fn give(sender: &CommandSender, name: &str) -> i32 {
    let Some(player) = sender.as_player() else {
        sender.send_error(TextComponent::text("Only a player can be given an item."));
        return 0;
    };

    let Some(stack) = catalogue::stack(name).await else {
        sender.send_error(TextComponent::text(&format!(
            "Unknown item '{name}'. Expected one of: {}.",
            catalogue::names().join(", "),
        )));
        return 0;
    };

    let inventory = player.get_inventory();
    if inventory.give_item(stack, false).await.is_some() {
        sender.send_error(TextComponent::text("Your inventory is full."));
        return 0;
    }

    sender.send_message(TextComponent::text(&format!("Gave one {name}.")));
    1
}

/// Spawns a mob or trader named `name` near the sender.
///
/// Mobs come from [`mob_kinds`](crate::mob_kinds), which already knows every kind, and
/// traders from their own catalogue. A mob kind's `LAYERS` is not
/// consulted: this places one wherever the sender stands, deliberately, the way a spawn egg
/// or `/summon` would — the layer list only gates the natural spawn rule.
///
/// The entity is placed two blocks along both +X and +Z from the sender, so it does not appear
/// inside them.
async fn spawn(sender: &CommandSender, name: &str) -> i32 {
    let Some(player) = sender.as_player() else {
        sender.send_error(TextComponent::text("Only a player can spawn an entity."));
        return 0;
    };

    let world = player.as_entity().get_world();

    let (x, y, z) = player.get_position();
    let position = (x + 2.0, y, z + 2.0);

    if let Some(kind) = crate::mob_kinds().into_iter().find(|k| k.is_named(name)) {
        (kind.spawn)(&world, position).await;
        sender.send_message(TextComponent::text(&format!("Spawned {}.", kind.name)));
        return 1;
    }

    if let Some(constructor) = traders::spawn(name) {
        constructor(&world, position).await;
        sender.send_message(TextComponent::text(&format!("Spawned {name}.")));
        return 1;
    }

    sender.send_error(TextComponent::text(&format!(
        "Unknown entity '{name}'. Expected a mob ({}) or a trader ({}).",
        mob_names().join(", "),
        traders::names().join(", "),
    )));
    0
}

/// Every mob name `/abyss spawn` accepts, for the unknown-entity message.
fn mob_names() -> Vec<&'static str> {
    crate::mob_kinds()
        .into_iter()
        .map(|kind| kind.name)
        .collect()
}

/// Supplies case-insensitive suggestions from a function returning candidate values.
#[derive(Debug, Clone, Copy)]
struct ValueSuggestions {
    /// Returns every candidate, before filtering by the current input.
    values: fn() -> Vec<String>,
}

impl CommandSuggestionHandler for ValueSuggestions {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "CommandSuggestionHandler::suggest is async by the trait; filtering is synchronous"
    )]
    async fn suggest(
        &self,
        _sender: CommandSender,
        _server: Server,
        request: SuggestionRequest,
    ) -> CommandSuggestions {
        suggestions(&request, (self.values)())
    }
}

/// Filters candidates by the request prefix and computes its replacement range.
fn suggestions(request: &SuggestionRequest, candidates: Vec<String>) -> CommandSuggestions {
    let prefix = request.remaining.to_ascii_lowercase();
    let values = candidates
        .into_iter()
        .filter(|candidate| candidate.to_ascii_lowercase().starts_with(&prefix))
        .map(|value| CommandSuggestion {
            value,
            tooltip: None,
        })
        .collect();
    let length = u32::try_from(request.input.len())
        .unwrap_or(0)
        .saturating_sub(request.start);

    CommandSuggestions {
        start: request.start,
        length,
        values,
    }
}

/// Every layer identifier and number accepted by `/abyss`.
fn layer_values() -> Vec<String> {
    Layer::ALL
        .into_iter()
        .flat_map(|layer| [layer.id().to_string(), layer.number().to_string()])
        .collect()
}

/// Every custom item name accepted by `/abyss item`.
fn item_values() -> Vec<String> {
    catalogue::names().into_iter().map(String::from).collect()
}

/// Every custom mob and trader name accepted by `/abyss spawn`.
fn entity_values() -> Vec<String> {
    mob_names()
        .into_iter()
        .chain(traders::names())
        .map(String::from)
        .collect()
}

#[cfg(test)]
mod tests {
    use pumpkin_plugin_api::command::SuggestionRequest;

    use super::suggestions;

    #[test]
    fn suggestions_filter_case_insensitively_and_cover_the_argument() {
        let request = SuggestionRequest {
            input: "abyss item ORB".to_string(),
            cursor: 14,
            start: 11,
            remaining: "ORB".to_string(),
        };
        let candidates = [
            "Orb Piercer Spike",
            "Orb Piercer Face Fragments",
            "Beniguma Fur",
        ]
        .map(String::from)
        .to_vec();

        let result = suggestions(&request, candidates);
        let values: Vec<_> = result.values.into_iter().map(|entry| entry.value).collect();

        assert_eq!(result.start, 11);
        assert_eq!(result.length, 3);
        assert_eq!(
            values,
            vec![
                "Orb Piercer Spike".to_string(),
                "Orb Piercer Face Fragments".to_string()
            ]
        );
    }
}
