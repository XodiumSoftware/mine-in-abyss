---
name: add-layer
description: Adds a new layer to mine-in-abyss by adding a Layer variant, its name, palette and world entry.
---

# Add a Layer

A layer **is** a `Layer` variant. There is no per-layer struct or trait — identifiers,
display names, palettes and world names all live on `Layer` in `src/layer.rs`.

**Discover, don't assume.** Read `src/layer.rs` and `src/lib.rs` before writing
anything. An earlier version of this skill described a `Layer` trait in `src/layers/`
plus a config system (`src/config.rs`, `enabled()`, `cmds()`/`perms()`); **none of that
exists**.

## Steps

1. **`src/layer.rs`** — add the variant to the `Layer` enum **in depth order**
   (`next`/`prev`/`index`/`curse` all derive from variant order), then fill in its arm in:
    - `Layer::ALL`
    - `Layer::name()`
    - `Layer::color()`
    - `Layer::game_rules()` (see below)

2. **`src/lib.rs`** — `LAYERS` is `Layer::ALL`, so there is usually nothing to change.

3. **Behaviour**, if the layer needs any: implement `EventHandler<T>` in a module under
   `src/events/`, implement `Event` beside it, add one awaited registration in
   `MineInAbyss::events`, and add its name to `EVENTS`. Prefer one handler that covers all layers
   (as `LayerLeave` does) over per-layer registration — see the `add-event` skill.

## Per-layer game rules

`Layer::game_rules()` returns the rules that layer's world runs with, applied by
`Worlds::setup` on **every** startup — so a world folder saved with different rules cannot
override them. An empty slice means vanilla defaults.

```rust
Self::Second => &[(GameRule::SpawnMonsters, GameRuleValue::Bool(false))],
```

- `GameRule` / `GameRuleValue` come from `pumpkin_plugin_api` (re-exported at the root).
- `GameRuleValue` is either `Int(i32)` or `Bool(bool)` — check `wit/game-rules.wit` for what a
  given rule expects.
- **Minecraft difficulty is server-wide** and the plugin API has no setter. Express "peaceful"
  as game rules (`spawn-monsters`, `natural-health-regeneration`), not as a difficulty call.
- Spell out every variant in the `match` rather than using `_`, so adding a layer forces a
  conscious decision about its rules.

## Constraints

- **No `//` line comments.** Explain intent with `///` and `//!`, or in names.
- Never log with `println!` — use `tracing::{info, warn, error}`.
- Names and colours belong to `Layer::name()` / `Layer::color()`, never to a second
  place that could drift from the enum.
- Transition boundaries come from each world's `get_min_y()` / `get_max_y()`; arrival heights
  are derived by `Layer::entry_y()` / `Layer::exit_y()`. Do not add per-layer height constants.
- Each layer world is a **hand-built map**. Do not assume ground at any coordinate, and
  never regenerate layer world data on startup.

## Verification

Run `just validate` and `just doc`. The release build is required: debug builds fail to load in
the Pumpkin runtime.

A new layer also resizes anything fixed to the current count: the array lengths of `Layer::ALL`
in `layer.rs` and `LAYERS` in `lib.rs` must change together. Grep for `[Layer; ` rather than
trusting any doc.

Do not edit `AGENTS.md`, `GUIDE.md`, `ARCHITECTURE.md` or any other doc as part of this
change — see the Documentation Rule in `AGENTS.md`.


After finishing, summarize the files changed and ask the user whether to commit.
