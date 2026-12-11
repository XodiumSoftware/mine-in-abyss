---
name: add-event
description: Adds a new event handler to mine-in-abyss by creating a module under src/events, implementing Event beside its EventHandler, and adding it to the MineInAbyss::events registration.
---

# Add an Event Handler

Handlers live in `src/events/<name>.rs` and implement
`pumpkin_plugin_api::events::EventHandler<E>`. Each one is registered once in
`MineInAbyss::events` (`src/lib.rs`).

**Discover, don't assume.** Read `src/lib.rs` (the `mod events` block, the `EVENTS` name
list and `MineInAbyss::events`) and `src/events/layer_teleport.rs` (the smallest complete
handler) before writing anything. Event names and data shapes come from the crate's WIT,
not from memory.

The plugin API is **async**: `EventHandler::handle` is `async`, receives an `EventRef`,
and registration returns a handler id synchronously. The `Event` trait here is `async fn
register` only because registering a command is awaited elsewhere; registering an event
handler itself does not await.

## Step 0 — Find the event

1. Find the event module in the pinned API checkout:

    ```bash
    ls ~/.cargo/git/checkouts/pumpkin-*/*/crates/pumpkin-plugin-api/src/events/
    ```

2. Read the event's kind in `events/kinds.rs`. It gives the record type and the path, both
   re-exported flat from `pumpkin_plugin_api::events` — e.g.
   `pumpkin_plugin_api::events::PlayerRespawnEvent`. The record **is** the event: there is
   no separate `*EventData` type any more.

3. Read the matching `record …-event` in `pumpkin-plugin-wit/v0.2/event.wit` for the fields,
   and check whether it has a `cancelled` field — only then can the handler suppress the
   action.

## Implementation

1. Create `src/events/<name>.rs` with `//!` module docs saying what the handler does and why,
   then two impls: `Event` (registering it) and `EventHandler` (the body), so the event type
   and the priority/blocking flags stay in the file that defines the handler.

    ```rust
    use pumpkin_plugin_api::events::{EventHandler, EventRef, PlayerTeleportEvent};
    use pumpkin_plugin_api::{Context, Server};

    use crate::events::event::Event;

    #[derive(Debug, Default, Clone, Copy)]
    pub(crate) struct Name;

    impl Event for Name {
        async fn register(context: &Context) {
            context.register_event_handler::<PlayerTeleportEvent, _>(
                Name,
                Self::PRIORITY,
                Self::BLOCKING,
            );
        }
    }

    impl EventHandler<PlayerTeleportEvent> for Name {
        async fn handle(&self, _server: Server, event: EventRef<'_, PlayerTeleportEvent>) {
            let Ok(data) = event.get() else {
                return;
            };
            let _ = &data;
        }
    }
    ```

2. Declare it in the `mod events` block in `src/lib.rs`.
3. Add one `Name::register(context).await;` line to `MineInAbyss::events`, and add its name
   to the `EVENTS` const list. The logged count comes from `EVENTS.len()`, so it cannot
   drift from the list.

## Editing and reading the event

- **Read** the record with `event.get()`, which returns `Result<Record, _>` — `let Ok(data)
  = event.get() else { return };`.
- **Write** back with `event.set(record)` (returns `Result`), or `event.update(|data| ..)`
  to read-modify-write in one step.
- **Set `cancelled: true`** only to suppress the action: `let _ = event.set(Record {
  cancelled: true, ..data });` — see `layer_leave.rs` and `bed_spawn.rs`.
- A handler registered with `BLOCKING = false` (a notification handler) cannot edit the
  event: `set` fails with an access error. Every handler here is `BLOCKING = true`.

## Defaults on `Event`

- `PRIORITY` — `EventPriority::Normal`. Override only when the handler must run before or
  after another handler of the same event.
- `BLOCKING` — `true` for handlers that touch the world or edit the event. The handlers here
  read and write the world, which is not thread-safe, so keep it `true`; only a handler that
  merely observes may set `false`.

There is no panic tail any more: `register_event_handler` returns the handler id directly and
cannot fail.

## Constraints

- **One handler for all layers.** Look the layer up with `crate::layer_of(..)` and match on it,
  rather than registering a handler per layer — see `layer_leave.rs`.
- Skip players who should not be affected, through `crate::utils::ignores_transitions(..)`
  (creative, spectator and dead), rather than re-implementing the check per handler.
- Per-layer **behaviour** goes in a handler; per-layer **data** belongs on `Layer` in
  `src/layer.rs`.
- Teleport or other async player changes must be `.await`ed; `player.teleport(..)` is async
  now. Teleporting inside a handler does not update the event record, so `get()` returns the
  host's still-original positions.
- **No `//` line comments.** Explain intent in `///` and `//!`, or in names.
- Never log with `println!` — use `tracing::{info, warn, error}`.
- `layer_join.rs` and `layer_leave.rs` share invariants (the transition latch, the teleport
  record). Read both before changing either.

## Verification

Run `just validate` and `just doc`. The release build is required: debug builds fail to load in
the Pumpkin runtime. Do not edit `AGENTS.md` or any other doc as part of this change — see its
Documentation Rule.

Event behaviour can only be confirmed in a running Pumpkin server, so state in the summary
which assumptions are untested.

After finishing, summarize the files changed and ask the user whether to commit.
