//! Refuses custom player spawn points.
//!
//! The Abyss is meant to be descended and escaped on its own terms: a bed at the bottom of
//! `Seventh` would let a player skip the whole climb — and the Curse that comes with it —
//! by dying there. Setting a spawn point is therefore refused, so dying sends the player
//! back to the world spawn instead.
//!
//! # What is refused
//!
//! Every new custom spawn point is refused, including `/spawnpoint`, which the host marks as
//! `forced: true`. The spawn API retains a dimension but not the actual custom-world identity,
//! so an operator exception could send a player to a different world than the operator chose.
//!
//! Clearing a spawn point (`new_spawn: None`) is left alone, so anything that removes a
//! respawn point still works.
//!
//! # What the player sees
//!
//! Cancelling the event prevents the host from storing the point. For beds it also suppresses
//! the usual "Spawn point set" message, so this handler adds a short red action bar line. The
//! host's `/spawnpoint` command can still print success despite the cancelled change.

use pumpkin_plugin_api::common::NamedColor;
use pumpkin_plugin_api::events::{EventHandler, EventRef, PlayerSpawnChangeEvent};
use pumpkin_plugin_api::{Context, Server};

use crate::events::event::Event;
use crate::utils::tell;

/// Refuses a new custom spawn point, leaving cleared points alone.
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

        if data.cancelled || data.new_spawn.is_none() {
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
            tracing::error!("Failed to refuse the custom spawn point: {error}");
        }
    }
}
