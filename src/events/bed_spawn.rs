//! Refuses the spawn points a player tries to set for themselves.
//!
//! The Abyss is meant to be descended and escaped on its own terms: a bed at the bottom of
//! `Seventh` would let a player skip the whole climb — and the Curse that comes with it —
//! by dying there. Setting a spawn point is therefore refused, so dying sends the player
//! back to the world spawn instead.
//!
//! # What is refused
//!
//! Only a spawn point the player sets **by using a block**, which the host marks by calling
//! `set_respawn_point` with `forced: false`. That covers beds and respawn anchors, and it
//! deliberately excludes `/spawnpoint`, which passes `forced: true` because an operator
//! asked for it. Operators keep their escape hatch; players do not get a free one.
//!
//! Clearing a spawn point (`new_spawn: None`) is left alone, so anything that removes a
//! respawn point still works.
//!
//! # What the player sees
//!
//! Cancelling the event is enough: the host never stores the point, and never sends its
//! usual "Spawn point set" message, so this handler adds a short red action bar line —
//! using a bed should not silently do nothing.

use pumpkin_plugin_api::common::NamedColor;
use pumpkin_plugin_api::events::{EventHandler, EventRef, PlayerSpawnChangeEvent};
use pumpkin_plugin_api::{Context, Server};

use crate::events::event::Event;
use crate::utils::tell;

/// Refuses a player-set spawn point, leaving cleared and operator-set points alone.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct BedSpawn;

impl Event for BedSpawn {
    const BLOCKING: bool = true;

    async fn register(context: &Context) {
        context.register_event_handler::<PlayerSpawnChangeEvent, _>(
            BedSpawn,
            Self::PRIORITY,
            Self::BLOCKING,
        );
    }
}

impl EventHandler<PlayerSpawnChangeEvent> for BedSpawn {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "EventHandler::handle is async by the trait; this body only edits the event"
    )]
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerSpawnChangeEvent>) {
        let Ok(data) = event.get() else {
            return;
        };

        if data.forced || data.new_spawn.is_none() {
            return;
        }

        tell(
            &data.player,
            "The Abyss does not let you set a spawn point.",
            NamedColor::Red,
        );

        let cancelled = PlayerSpawnChangeEvent {
            cancelled: true,
            ..data
        };
        if let Err(error) = event.set(cancelled) {
            tracing::error!("Failed to refuse the player-set spawn point: {error}");
        }
    }
}
