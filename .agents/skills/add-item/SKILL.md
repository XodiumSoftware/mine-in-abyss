---
name: add-item
description: Adds a custom item to mine-in-abyss by writing an inherent constructor that builds an `ItemBuilder` stack, and giving it a caller.
---

# Add an Item

A custom item **is a vanilla item wearing an identity**. The API has **no `Item` enum** — a
stack is created from a plain registry key such as `"gold_nugget"` — and there is no
registration call anywhere in the plugin WIT, so there is no way to add a new item type.
What makes a stack "custom" is a `u8` id stored as an NBT integer in its own persistent data,
written through `ItemBuilder::build` in [`item_builder.rs`](../../../src/items/item_builder.rs)
and read by `utils::identity::id_of`.

For mobs, use the `add-mob` skill instead — the shape is the same, but the builder trait, the
marker key and the category folders are different.

**Discover, don't assume.** Read these before writing anything:

1. `src/items/item_builder.rs` — `ItemBuilder`. It is a **struct, not a trait**.
2. `src/utils/identity.rs` — the shared `mark` and `id_of` helpers.
3. `src/items/orthcoin.rs` — the worked example; copy its structure.
4. `src/items/catalogue.rs` — the name lookup used by `/abyss item`.
5. The `mod items` block in `src/lib.rs`.

## Step 0 — Pick the values

| Value     | Rule                                                                                                                                                                                                                                                                        |
| --------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| the id    | The **next free `u8`**, passed inline to `ItemBuilder::of`, and never a used one again. Check the item constructors in the source.                                                                                                                                                                             |
| the stack | Built in the kind's `stack()` with `ItemBuilder::of(id, base)` — `base` is a plain registry key such as `"gold_nugget"` (the API qualifies it to `minecraft:`), and the count starts at one. The name and lore go on the chain: `TextComponent::text(..).color_rgb(rgb(..))` — exact RGB, not a `NamedColor`. |

There is **no trait and no `id()`, `name()` or `base()` hook**. A kind is a plain constructor
that describes itself in one chain, so the base item, its number, name and lore are all written
in one place; a kind that skips the name produces an unnamed stack that looks vanilla, while an
unmarked stack is impossible because the id is a constructor argument. A trait would only earn
its place once something is generic over item kinds (a catalogue, a `give<T>`); nothing is, so
the constructor is directly callable with no import.

**Ids are permanent once shipped.** They are what tells two kinds built on the same base item
apart, so a removed kind's number is not reclaimed. `mark` stores the `u8` as an NBT integer,
so the old signed-byte limit does not apply.

## Implementation

1. Create `src/items/<name>.rs` with `//!` module docs saying what the item is **in the
   Abyss** and a `///` on the struct:

    ```rust
    use pumpkin_plugin_api::text::TextComponent;
    use pumpkin_plugin_api::wit::pumpkin::plugin::item_stack::ItemStack;

    use super::item_builder::ItemBuilder;
    use crate::utils::rgb;

    /// A coin of Orth, built on a gold nugget.
    #[derive(Debug, Default, Clone, Copy)]
    pub(crate) struct Orthcoin;

    impl Orthcoin {
        pub(crate) async fn stack() -> ItemStack {
            ItemBuilder::of(1, "gold_nugget")
                .name(TextComponent::text("Orthcoin").color_rgb(rgb(0xF0, 0xC4, 0x38)))
                .lore(vec![
                    TextComponent::text("Currency of Orth, the City on the Edge."),
                ])
                .build()
                .await
        }
    }
    ```

2. **Declare it** in the `mod items` block in `src/lib.rs`. There is no `mod.rs` — the
   submodule list lives inline in that block.
3. **Add it to `src/items/catalogue.rs`.** Use the `item!` macro with the display name the
   constructor sets, lowercased. The catalogue is the caller, and `/abyss item <item>` uses it
   to give the stack to a player.

## What `stack()` can do

`stack()` returns a finished stack, the name and base item included. It is `async` — the
host's stack setters are host round trips — so a caller writes `Kind::stack().await`, and
`catalogue::stack(..)` is `async` to match. `ItemBuilder` covers the common properties and
`build()` ends the chain. Verify each call against `wit/item-stack.wit` in the API crate —
not memory:

- through `ItemBuilder`: `.name(..)`, `.lore(..)`, then `.build().await`
- other setters (enchantments, attribute modifiers, count) are reached by awaiting them on
the live `&ItemStack` directly — `ItemBuilder` no longer has an `apply` escape hatch, so a
kind that needs one awaits the setter itself before building

For your own state, prefer the async typed `PersistentDataHolder` helpers and await them.
`NbtTree` is a plain record with constructors such as `int_tree` and `string_tree`, so
`set_custom_data` is also available when a raw tree is needed. `mark`/`id_of` and `curse.rs` use
`set_int`/`get_int`.

## Constraints

- **No `//` line comments.** Explain intent in `///` and `//!`, or in names.
- Never log with `println!` — use `tracing::{info, warn, error}`.
- `TextComponent` is a host resource that cannot be copied, so build a fresh one per call
  (`TextComponent::text(..)` is cheap) rather than caching it.
- **There is no economy.** A marker is a label, not a wallet; it cannot be spent, minted or
  counted. A real balance is per-player persistent data (`set_long`/`get_long`), which is a
  separate feature — do not imply it exists.

## Verification

Run `just validate` (lint, fmt-check, host tests, dependency audit and release build) and
`just doc`. The release build is required: debug builds fail to load in the Pumpkin runtime.

Do not edit `AGENTS.md` or any other doc as part of this change — see its Documentation Rule.
Take the next free id from the existing item folders in the source, not from a table.

The marker can be confirmed in a running Pumpkin server by using `/abyss item <item>` and
reading the stack back with `id_of` after it has been through an inventory slot. State in the
summary that in-game confirmation is pending if you have not run the server.

After finishing, summarize the files changed and ask the user whether to commit.
