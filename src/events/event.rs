//! The trait that registers an event handler.

use pumpkin_plugin_api::Context;
use pumpkin_plugin_api::events::EventPriority;

/// An event handler that registers itself with the host.
///
/// Registration is infallible under the current API: [`Context::register_event_handler`] hands
/// back a handler id directly, so there is no failure to report and no panicking helper.
pub(crate) trait Event {
    /// The priority the host calls this handler at.
    const PRIORITY: EventPriority = EventPriority::Normal;

    /// Whether the handler may edit the event.
    ///
    /// `false` makes it notification-only: `EventRef::set` fails. A handler that edits the event
    /// must override this with `true`. This does not control operating-system threading.
    const BLOCKING: bool = false;

    /// Registers this handler for the event named in its body.
    ///
    /// The signature matches the plugin's async registration flow;
    /// `Context::register_event_handler` itself returns its handler id synchronously.
    async fn register(context: &Context);
}

#[cfg(test)]
mod tests {
    use super::Event;
    use crate::events::{
        bed_spawn::BedSpawn, creature_spawn::CreatureSpawn, entity_explode::EntityExplode,
        layer_leave::LayerLeave,
    };

    #[test]
    fn mutating_handlers_may_edit_events() {
        const {
            assert!(<BedSpawn as Event>::BLOCKING);
            assert!(<CreatureSpawn as Event>::BLOCKING);
            assert!(<EntityExplode as Event>::BLOCKING);
            assert!(<LayerLeave as Event>::BLOCKING);
        }
    }
}
