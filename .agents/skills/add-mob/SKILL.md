---
name: add-mob
description: Adds a custom mob to mine-in-abyss by writing a spawn constructor in its category folder and adding it to the mob_kinds catalogue.
---

# Add a Mob

A custom mob **is a vanilla mob wearing an identity**. `EntityType` is a closed enum and the
plugin WIT has no registration call, so there is no way to add a new entity type, model,
texture or hitbox. What makes a mob "custom" is a `u8` id stored as an NBT integer in its own
persistent data, written by [`EntityBuilder::build`](../../../src/entities/entity_builder.rs)
and read by `utils::identity::id_of`.

For items, use the `add-item` skill instead — same idea, a different marker key.

**Discover, don't assume.** Read these before writing anything:

1. `src/entities/entity_builder.rs` — the `EntityBuilder` **struct** and spawn future.
2. `src/utils/identity.rs` — the shared `mark`/`id_of` helpers.
3. `src/entities/mobs/mob_kind.rs` — `MobKind`, the catalogue entry and `spawns_in`.
4. `src/entities/mobs/mob_category.rs` — `MobCategory`.
5. `src/entities/mobs/docile/beniguma.rs` — the worked example; copy its structure.
6. The `mod entities` block **and** `mob_kinds()` in `src/lib.rs`.
7. The existing mob folders, to find the next free id.

## Step 0 — Pick the five values

| Value      | Rule                                                                                  |
| ---------- | ------------------------------------------------------------------------------------- |
| base       | A vanilla `EntityType` variant, the first argument to `EntityBuilder::of`.            |
| id         | The **next free number**, never a used one again. Grep the source folders for used ids. |
| name       | `TextComponent::text(..).color_rgb(rgb(..))` — exact RGB, not a `NamedColor`.         |
| `CATEGORY` | One of `Passive`, `Docile`, `Aerial`, `Aquatic`, `Hostile` (`MobCategory`).           |
| `LAYERS`   | Which layers it may spawn in. **There is no default — a kind must state this.**       |

**Ids are permanent once shipped.** They are what tells two kinds on the same base type apart,
so a removed kind's number is not reclaimed. The constructor takes a `u8`, which `mark` stores
as an NBT integer; the old signed-byte limit does not apply. The entity id space is **shared
with the traders** in `src/entities/villagers/`, so a mob id must not collide with one of theirs.

## Step 1 — File it in its category's folder

`src/entities/mobs/` holds `mob_kind.rs`, `mob_category.rs` plus one folder per `MobCategory`:
`aerial`, `aquatic`, `docile`, `hostile`, `passive`. A kind lives in the folder matching its
**own `CATEGORY`**.

The folder is organisation only — nothing reads it at runtime — so a kind whose category
changes must be **moved by hand** to keep the two agreeing.

## Step 2 — Write the kind

`src/entities/mobs/<category>/<snake_case_name>.rs`:

```rust
//! A docile wolf of the upper layers, showing what a custom mob can express.
//!
//! In the Abyss this is a docile wolf of the first and second layers: tougher than a plain
//! wolf, so a player can tell it apart from the vanilla mob it is built on.

use pumpkin_plugin_api::World;
use pumpkin_plugin_api::text::TextComponent;
use pumpkin_plugin_api::wit::pumpkin::plugin::attributes::Attribute;
use pumpkin_plugin_api::wit::pumpkin::plugin::entity_types::EntityType;

use crate::entities::entity_builder::{EntityBuilder, SpawnFuture};
use crate::entities::mobs::mob_category::MobCategory;
use crate::layer::Layer;
use crate::utils::rgb;

/// A docile wolf of the Depths of the Abyss and the Forest of Temptation.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Beniguma;

impl Beniguma {
    /// The layers this kind may spawn in.
    pub(crate) const LAYERS: &'static [Layer] = &[Layer::First, Layer::Second];

    /// How this kind behaves towards players.
    pub(crate) const CATEGORY: MobCategory = MobCategory::Docile;

    /// Spawns this kind in `world` at `position`.
    pub(crate) fn spawn(world: &World, position: (f64, f64, f64)) -> SpawnFuture<'_> {
        Box::pin(async move {
            EntityBuilder::of(1, EntityType::Wolf)
                .name(TextComponent::text("Beniguma").color_rgb(rgb(0x82, 0x42, 0x43)))
                .apply(|entity| {
                    Box::pin(async move {
                        if let Some(living) = entity.as_living() {
                            living.set_attribute_base(Attribute::MaxHealth, 16.0);
                            living.set_health(16.0);
                        }

                        Beniguma::CATEGORY.apply_ai(entity).await;
                    })
                })
                .build(world, position)
                .await
        })
    }
}
```

**A kind is a plain constructor, not a trait impl.** `EntityBuilder::of(id, base)` starts the
chain; `.build(world, position).await` spawns the entity and stamps the id. Spawning is
`async` — `spawn_entity`, `set_int` and `clear_ai_goals` are host round trips — so `spawn`
returns a boxed future (`SpawnFuture<'_>`) via `Box::pin(async move { .. })`, and the `apply`
closure is itself `Box::pin(async move { .. })` because it awaits `apply_ai`. There is no
`MobBuilder` trait and no `EntityBuilder` trait — do not reintroduce either.

## Step 3 — Register it in two places

1. **`pub mod <file>;`** in the matching category block of the `mod entities { mod mobs { .. } }` block in `lib.rs`.
2. **One `kind!(category, module, Type, "Display Name")` entry in `mob_kinds()`** in `lib.rs`,
   in id order. Then bump the array's length in the return type, or the build fails.

The catalogue is a **`const`-built function**: the `kind!` macro passes the display name and the
kind's three associated items to `MobKind::of`. The name lets `/abyss spawn` look the kind up;
the layer list, category and constructor answer the spawn rule's questions without a second
table.

## What `apply` can do

Everything the kind does to the spawned entity goes here — there is no fixed table. The
closure is `async` (it is `Box::pin(async move { .. })`) because clearing the vanilla goals
in `CATEGORY.apply_ai(entity).await` is a host round trip.

- `set_attribute_base(Attribute::.., value)` — the **base** value, not the current one. The
  base is the template and the visible stat derives from it, so setting a base is idempotent
  and never compounds.
- `set_equipment(EquipmentSlot::MainHand, ..)` — per slot, so equip only what the kind means
  to carry. Armour slots left untouched stay vanilla.
- Raising `MaxHealth` **also** needs `set_health(..)` to match, or the mob arrives damaged.
  Always write both, with the same number.

## Constraints

- **No `//` line comments.** Explain intent in `///` and `//!`, or in names.
- Never log with `println!` — use `tracing::{info, warn, error}`.
- `CATEGORY` is **not** derived from the base type: the vanilla type says what a mob looks
  like, the category says what it is for. They may legitimately disagree.
- `CATEGORY` supplies the shared AI goals and pathfinding through `CATEGORY.apply_ai(entity)`.
- **Monster stats do not scale with depth.** A mob is exactly what its type says at every
  layer — do not add a depth multiplier.
- What the API cannot do: no model/texture/hitbox, no resource pack, no size change, and
  status effects apply to players only. Do not design around them.
- `LAYERS` constrains **spawning**, not `spawn()` — an operator may place a mob anywhere
  deliberately. It still decides what `CreatureSpawn` may replace a vanilla spawn with, so a
  missing layer means the kind never appears naturally.
- An entity cannot change layers. Nothing carries a mob down when a player descends.

## Verification

Run `just validate` (lint, fmt-check, host tests, dependency audit and release build) and
`just doc`. The release build is required: debug builds fail to load in the Pumpkin runtime.

Do not edit `AGENTS.md` or any other doc as part of this change — see its Documentation Rule.
Hearts are **half** the `MaxHealth` the kind sets.

In game, a kind appears in a layer whose game rules allow natural spawning, through
`CreatureSpawn`; `/abyss spawn <entity>` can also place it deliberately. State in the summary
that in-game confirmation is pending if you have not run the server.

After finishing, summarize the files changed and ask the user whether to commit.
