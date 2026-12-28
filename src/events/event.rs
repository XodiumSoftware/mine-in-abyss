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
