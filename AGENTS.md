# mine-in-abyss — Agent Context

## Project at a Glance

- **Type:** Pumpkin Minecraft plugin (WASM), Rust 2024, target `wasm32-wasip3`
- **Output:** `mine_in_abyss.wasm` (named after the `[lib]` target, so underscores)
- **Purpose:** Recreates *Made in Abyss*. Each layer is a separate Minecraft world.
- **Worlds:** every layer is a **hand-built map** — authored world data, not generated
  terrain. Never write code that resets, regenerates or overwrites layer world data.
- **API:** the `pumpkin-plugin-api` is **async**. `Plugin::on_load`/`on_unload`, event
  handlers, command handlers, entity spawning and item building are all `async`; a `spawn` or
  item `stack` returns a future the caller `.await`s.

## Documentation Rule — read this first

**Do not update the docs as part of a code change.** The code and its rustdoc are the source
of truth; `AGENTS.md` records only what a reader cannot infer from the source. After a change,
leave the docs alone unless the user explicitly asks for them.

- **Do not** rewrite `AGENTS.md`, `GUIDE.md`, `ARCHITECTURE.md` or module docs to mirror a
  change, and do not add tables that repeat what the source already states.
- **Do** write a short `//!` or `///` note when the *reason* is not visible in the code — a
  non-obvious constraint, a workaround, a number that is a guess rather than data.
- If a doc and the code disagree, trust the code and fix the doc *only* where it would mislead.

## Quick Commands

Prefer `just`. `build` is release-only, because debug builds fail to load in the Pumpkin
runtime (a wasmtime locals limit in `handle-event`).

| Task | Command |
| ---- | ------- |
| Local validation suite: lint, format check, tests, dependency audit, release build | `just validate` |
| Dependency licenses, advisories, bans, sources | `just deps-audit` |
| Lint, pedantic, warnings-as-errors | `just lint` |
| Host-target unit tests | `just test` |
| Format / check | `just fmt` / `just fmt-check` |
| Build the release WASM | `just build` |
| Build and deploy to `.server/plugins/` | `just build-copy` |
| Generate rustdoc | `just doc` |

`rust-toolchain.toml` pins Rust `1.101.0` and `wasm32-wasip3`; rustup selects both in this
checkout. `just test` auto-detects the host with `rustc --print host-tuple`, because the WASI
plugin binaries cannot execute as local test binaries.

Builds go through `sccache`, set as `rustc-wrapper` in `.cargo/config.toml`. It caches
`cargo build`, `cargo clippy` and `cargo test` across `cargo clean` and new worktrees;
`sccache --show-stats` reports the hit rate and `sccache --stop-server` releases the daemon.
The wrapper needs the server running, so a build that warns it cannot connect wants
`sccache --start-server`.

## Conventions

- No `//` line comments. Intent goes in `//!`, `///`, or the names.
- No `mod.rs`: folder modules are declared inline in `lib.rs`.
- No config system; no `serde`/`toml`.
- `unsafe_code` is forbidden. All clippy lints warn; CI adds `-W clippy::pedantic -D warnings`.
- Permission nodes are `{PLUGIN_ID}:command.{name}`, derived through `Command::permission_node`.
- No `MiniMessage` — the API has no parser. Build `TextComponent`s directly.
- `PLUGIN_ID` is `"mine_in_abyss"`, because the crate name's hyphen is not a valid namespace.

## Registration

`on_load` is `async` and runs, in order: `layers`, `mobs`, `events`, `commands`, `worlds`.
`events` and `commands` are async too: the host's `register` calls are awaited, so each is
listed inline and the logged count comes from a const name list (`EVENTS`, `COMMANDS`) beside
the calls rather than from an iterated array.

- **Events** — add the file, its submodule in `lib.rs`, its `impl Event` (an `async fn
  register`), one `Name::register(context).await` line in `MineInAbyss::events`, and its name
  in `EVENTS`.
- **Commands** — same shape with `impl Command` and `MineInAbyss::commands`, plus `COMMANDS`.
- **Layers** — a `Layer` variant, its arms in `name`/`color`/`ALL`. `LAYERS` is `Layer::ALL`.

## Invariants worth knowing

These are the rules a change is most likely to break silently.

**Layers.** `Layer` (in `layer.rs`) owns every per-layer fact: id, world name, name, palette,
`next`/`prev`, `index`, `curse`, `game_rules`, `entry_y`/`exit_y`. There is no layer trait and
no per-layer module. Per-layer **data** belongs in methods on `Layer`; per-layer **behaviour**
belongs in the event handler that matches on the layer.

**Transitions.** `LayerLeave` compares a move against the current world's `get_min_y()` and
`get_max_y()` bounds. Below the floor → next layer at `entry_y()`; above the ceiling → previous
layer at `exit_y()`. X/Z are preserved. **Transitions are one-shot**: `utils::
begin_transition` latches a player and `LayerJoin` releases it on the world change — not
immediately after the teleport, or the following moves re-trigger. The latch is deliberately
not persistent.

**Teleports are not climbs.** `PlayerTeleportEvent` carries no world, so `LayerTeleport`
records the destination Y and `LayerLeave` consumes it once.

**Fall damage.** A world change resets `get_fall_distance`, so a descent carries its distance
one layer via `utils::carry_fall`. `FallDamage` adds it until the player passes the world floor.
Damage is never applied directly, so water and feather falling keep working. Only one layer is
carried. A teleport or respawn clears the carry.

**Curses and spawns.** Ascending adds the destination layer's depth index to a persistent strain
integer; reaching `Orth` or respawning cures it; total strain 6 is fatal. Beds cannot set a spawn
point (`BedSpawn` cancels unless `forced`, which is how `/spawnpoint` works). Death returns the player to `Orth`'s spawn,
and `LayerRespawn` must supply the world itself.

**Creative, spectator and dead players are skipped** by the movement-driven transition and fall
handlers.

**Custom entities are vanilla entities wearing an identity.** `EntityType` is a closed enum, so
nothing can be registered; an item has **no type enum at all** — a stack is built from a plain
registry key such as `"gold_nugget"`. The identity is a `u8` stored as an NBT integer in the
entity's or stack's own persistent data under `PLUGIN_ID`. A kind is a **plain constructor**, not
a trait impl —
`EntityBuilder::of(id, base).name(..).apply(..).build(world, pos).await`. Spawning and item
building are `async`: a `spawn`/`stack` returns a future the caller awaits.

- **Ids are permanent once shipped**; a new kind takes the next free number in its own id space.
  Mobs and traders share the entity key; items use a separate item key. Check the constructors
  and catalogues in the source before claiming a number.
- Attributes go through `set_attribute_base`, and raising `MaxHealth` means raising
  `set_health` to match.

**Mob AI.** `mob_kinds()` is the only spawn table: `CreatureSpawn` cancels a natural vanilla
spawn in a layer world and spawns a kind whose `LAYERS` lists that layer. `Sixth` and `Seventh`
list no kinds, so they have no natural custom-mob spawns. Entities cannot change layers, so a mob lives
and dies where it spawned.

- Goals come from `BuiltinAiGoal` via `entity.as_mob()`. A vanilla base type arrives with its
  own goals, so a kind that must not attack has to `clear_ai_goals()` first — it is `async`,
  so `apply_ai` is too.
- **Custom goals are available**: `ai::register_ai_goal(goal)` returns an id that `Mob::add_custom_ai_goal`
  takes, and `register_plugin!` exports every `handle-ai-goal-*` callback. Implement `ai::AiGoal`
  (all methods default to inert, and both predicates answer `false`), register once, then attach
  by priority. Reach for a built-in only when one already does the job.
- Pathfinding can be tuned with `set_pathfinding_malus`.

**Trades cannot be authored yet** — `villager-data` is only profession, level and experience,
and there is no setter for offers. Do not invent a trade table elsewhere; the wiki
(`wiki/src/traders/index.md`) is the record.

## Known constraints

- No entity model, texture or hitbox support; equipment is the only visual lever.
- Entity attributes cannot change a hitbox, and status effects only apply to players.
- Only players change layers: there is no entity move or world-change event.
- `NbtTree` is a plain record and `persistent_data` has a constructor per tag type (`byte_tree`,
  `int_tree`, `string_tree`, …), so typed `set_int`/`set_string` helpers are the way to store a
  value; do not reach for `set_byte` unless the value really is a byte.
- Difficulty is server-wide and has no setter; express peaceful behaviour as game rules.
- `CreatureSpawn`'s type string is a **numeric registry id**, not a name, and can renumber
  after an API upgrade.

## Testing

`just test` runs the host-target unit tests for layers, catalogues and fall-boundary logic, and
is part of `just validate`. Integration testing is a release build loaded into a Pumpkin server.
CI runs the host tests as its own job and gates the nightly release on lint, tests and the
release build. If you cannot run validation, say so rather than claiming it passed.

## Skills

Reusable procedures live in `.agents/skills/`, one `SKILL.md` per task. Read the one whose
`description` matches the job. None of them authorise rewriting the docs — see
[Documentation Rule](#documentation-rule--read-this-first).

## Workflow

- Number tasks in their names (e.g. "1. Add MOTD module").
- After each task, ask whether to commit. When all tasks are done, ask whether to push.
- Never commit or push unprompted.
