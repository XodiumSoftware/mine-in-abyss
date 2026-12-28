//! Clears transition state when a player disconnects.

use pumpkin_plugin_api::events::{EventHandler, EventRef, PlayerLeaveEvent};
use pumpkin_plugin_api::{Context, Server};

use crate::events::event::Event;
use crate::utils::end_transition;

/// Releases a disconnecting player's transition latch.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct PlayerLeave;

impl Event for PlayerLeave {
    async fn register(context: &Context) {
        context.register_event_handler::<PlayerLeaveEvent, _>(
            PlayerLeave,
            Self::PRIORITY,
            Self::BLOCKING,
        );
    }
}

impl EventHandler<PlayerLeaveEvent> for PlayerLeave {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerLeaveEvent>) {
        let Ok(data) = event.get() else {
            return;
        };

        end_transition(&data.player);
    }
}
