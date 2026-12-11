//! Records teleports so they are not mistaken for climbing.
//!
//! A teleport moves a player without them having climbed or fallen the Abyss, so it must
//! not be afflicted by the curse, and any descent it interrupts must not be resumed.
//! `PlayerTeleportEvent` has no world field, so this handler only notes where the player
//! landed; [`LayerLeave`](super::layer_leave) decides whether that landing point counts as
//! an ascent. The fall carry is dropped here because the drop it described is over.

use pumpkin_plugin_api::events::{EventHandler, EventRef, PlayerTeleportEvent};
use pumpkin_plugin_api::{Context, Server};

use crate::events::event::Event;
use crate::utils::{clear_fall, note_teleport};

/// Notes the destination of every player teleport.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct LayerTeleport;

impl Event for LayerTeleport {
    async fn register(context: &Context) {
        context.register_event_handler::<PlayerTeleportEvent, _>(
            LayerTeleport,
            Self::PRIORITY,
            Self::BLOCKING,
        );
    }
}

impl EventHandler<PlayerTeleportEvent> for LayerTeleport {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerTeleportEvent>) {
        let Ok(data) = event.get() else {
            return;
        };

        note_teleport(&data.player, data.to_position.1);
        clear_fall(&data.player);
    }
}
