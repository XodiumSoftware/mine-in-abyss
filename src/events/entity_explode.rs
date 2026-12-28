//! Keeps custom explosions from damaging the hand-built layer maps.

use pumpkin_plugin_api::events::{EntityExplodeEvent, EventHandler, EventRef};
use pumpkin_plugin_api::{Context, Server};

use crate::entities::mobs::hostile::vineblaster::Vineblaster;
use crate::events::event::Event;
use crate::utils::identity::{ENTITY_KEY, id_of};

/// Removes Vineblaster's affected blocks without cancelling explosion damage.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct EntityExplode;

impl Event for EntityExplode {
    const BLOCKING: bool = true;

    async fn register(context: &Context) {
        context.register_event_handler::<EntityExplodeEvent, _>(
            EntityExplode,
            Self::PRIORITY,
            Self::BLOCKING,
        );
    }
}

impl EventHandler<EntityExplodeEvent> for EntityExplode {
    async fn handle(&self, _server: Server, event: EventRef<'_, EntityExplodeEvent>) {
        let Ok(mut data) = event.get() else {
            return;
        };
        if data.cancelled {
            return;
        }

        let Some(entity) = data.target_world.get_entity_by_id(data.entity_id) else {
            return;
        };
        if id_of(&entity, ENTITY_KEY).await != Some(Vineblaster::ID) {
            return;
        }

        data.affected_blocks.clear();
        if let Err(error) = event.set(data) {
            tracing::error!("Failed to protect blocks from the Vineblaster explosion: {error}");
        }
    }
}
