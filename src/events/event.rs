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

    /// Whether the host may call this handler off the main thread.
    ///
    /// The handlers here read and write the world, which is not thread-safe, so this is
    /// `false` unless a handler never touches it.
    const BLOCKING: bool = false;

    /// Registers this handler for the event named in its body.
    ///
    /// It is `async` only because registering a command is; registering an event handler
    /// itself hands back a handler id synchronously.
    async fn register(context: &Context);
}
