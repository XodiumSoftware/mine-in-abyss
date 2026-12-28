---
name: add-command
description: Adds a slash command (with aliases, args, and permission wiring) to an existing mine-in-abyss feature.
---

# Add a Command

Use this skill when the user wants to add a chat command to `mine-in-abyss`.

**Discover, don't assume.** There is no `cmds()`/`perms()` registration trait in this
project. Commands implement the `Command` trait in `src/commands/command.rs`, which owns the
names, the description, the permission node and the `register` body; `MineInAbyss::commands`
awaits each `register` in turn. `register` is `async` because `Context::register_command` is.

## Step 0 — Read the current pattern

1. Read `src/lib.rs` (the `MineInAbyss::commands` array and the `mod commands` block).
2. Read `src/commands/abyss.rs` — the only existing command. Copy its structure.
3. Read `src/commands/command.rs` — `Command::permission_node()` builds
   `{PLUGIN_ID}:command.{primary name}` from `names()[0]`. Never hand-format the node.

## Implementation

1. Add `src/commands/<name>.rs` with:
    - `//!` module docs including a `# Usage` block and a permissions table
    - a unit struct (`#[derive(Debug, Default, Clone, Copy)]`) representing the command
    - `impl Command for <Name>` giving `names()` (primary first, then aliases), `description()`
      and `async fn register(context)`
    - the tree built in `register`, then `context.register_command(command,
      Self::permission_node()).await` (it takes the node `String` by value and returns
      nothing), and `context.register_permission(&Permission { .. })` (this one returns a
      `Result`, so `.unwrap_or_else(..)` is fine here)
    - an executor struct implementing `pumpkin_plugin_api::commands::CommandHandler`, whose
      `handle` is `async fn handle(&self, sender, server, args) -> Result<i32, CommandError>`
2. Declare it in the `mod commands` block in `src/lib.rs` and add one
   `Name::register(context).await;` line to `MineInAbyss::commands`, plus its name to the
   `COMMANDS` const list. The logged count comes from `COMMANDS.len()`.

## API facts verified against the pinned crates.io `pumpkin-plugin-api` release

- `Command::new(&names, description)` takes `&[String]`.
- `CommandNode::argument(name, &ArgumentType::String(StringType::SingleWord))`.
- `CommandNode`/`Command` builders take `self` and are **not `Clone`** — build a
  separate node per branch when a prefix is shared (see `abyss.rs`).
- `Context::register_command(command, node)` is **async** and returns nothing — await it;
  `Context::register_permission(&Permission)` is sync and returns `Result<_, String>`. Both
  are called from `Command::register`.
- `CommandSender::has_permission_level` uses
  `wit::pumpkin::plugin::command::PermissionLevel`, **not** the `permission` interface's
  same-named enum.
- `ConsumedArgs::get_value` returns `Arg`; match `Arg::Simple(..)` and prefer
  `let ... else` (pedantic clippy rejects the `match` form).
- `TextComponent::text(..)` exists; there is no `MiniMessage` parser.

## Constraints

- Guard commands that act on a player: `sender.as_player()` is `None` for console.
- Send user-facing failures with `sender.send_error(..)` and return `Ok(0)` rather than
  `Err`, so the failure reads as a message instead of a command error.
- Return `Ok(1)` on success, matching `abyss.rs`.
- `player.teleport(..)`, `inventory.set_item(..)` and item/mob spawns are `async` — await
  them inside the async `handle`.

## Verification

Run `just validate` and `just doc`. The release build is required: debug builds fail to
load in the Pumpkin runtime.

Do not edit `AGENTS.md` or any other doc as part of this change — see its Documentation Rule.
A command can only be confirmed in a running server — state in the summary if that has not
been done.

After finishing, summarize the changes and ask the user whether to commit.
