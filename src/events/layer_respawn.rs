//! Sends a respawning player back to Orth, the city above the Abyss.
//!
//! The Abyss is escaped on its own terms, so death is not a shortcut home: the player
//! wakes up at `Orth`'s world spawn rather than wherever they died. Since
//! [`BedSpawn`](super::bed_spawn::BedSpawn) refuses custom spawn points, there is no way to
//! bank a spawn point further down and skip the climb.
//!
//! # Why this event
//!
//! `PlayerRespawnEvent` is fired once the host has already resolved a destination world and
//! position, and it is **not cancellable** — so this handler does not prevent the respawn,
//! it moves the player again immediately afterwards. The host resolves `Orth`'s position
//! only if the player died in it; anywhere else it would have used the `OVERWORLD`
//! dimension's own spawn, which is not a layer world.
//!
//! Rewriting `PlayerSpawnLocationEvent` instead would move the position but not the world,
//! which is not enough: the player has to change world.
//!
//! # What it does not do
//!
//! Respawn still happens first — the player is alive and in the resolved world for an
//! instant — so this is a teleport, not a redirection. Nothing observes that in between
//! except the respawn packet itself, which is what puts the player back in a playable
//! state.

use pumpkin_plugin_api::events::{EventHandler, EventRef, PlayerRespawnEvent};
use pumpkin_plugin_api::{Context, Server};

use crate::events::event::Event;
use crate::layer::Layer;
use crate::utils::{clear_fall, end_transition, world_for};

/// Returns a respawning player to `Orth`'s world spawn.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct LayerRespawn;

impl Event for LayerRespawn {
    async fn register(context: &Context) {
        context.register_event_handler::<PlayerRespawnEvent, _>(
            LayerRespawn,
            Self::PRIORITY,
            Self::BLOCKING,
        );
    }
}

impl EventHandler<PlayerRespawnEvent> for LayerRespawn {
    async fn handle(&self, server: Server, event: EventRef<'_, PlayerRespawnEvent>) {
        let Ok(data) = event.get() else {
            return;
        };

        super::curse::cure(&data.player).await;
        clear_fall(&data.player);
        end_transition(&data.player);

        let Some(world) = world_for(&server, Layer::Orth, "a respawn cannot return to Orth") else {
            return;
        };

        let spawn = world.get_spawn_location();
        data.player
            .teleport(
                (
                    f64::from(spawn.pos.x) + 0.5,
                    f64::from(spawn.pos.y),
                    f64::from(spawn.pos.z) + 0.5,
                ),
                Some(spawn.yaw),
                Some(spawn.pitch),
                world,
            )
            .await;
    }
}
