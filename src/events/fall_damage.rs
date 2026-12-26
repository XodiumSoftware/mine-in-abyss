//! Settles the fall distance a descent accumulates across layer boundaries.
//!
//! Vanilla resets a player's fall distance whenever they change world, and a layer world is
//! only 384 blocks tall. A drop that spans several layers would therefore be a series of
//! separate falls, each well inside the height of the layer it happened in — so a player
//! could fall from `First` to `Sixth` and be hurt by none of them.
//!
//! [`LayerLeave`](super::layer_leave) measures the distance at the moment of each swap and
//! [`carry_fall`](crate::utils::carry_fall) keeps it. The landing itself belongs to the
//! next layer, where it no longer counts as a layer transition: this handler adds the
//! carried distance to the fall the player is making there, so that when they reach ground
//! vanilla sees one fall of the whole drop.
//!
//! Damage is never applied here. The carried distance is handed back to vanilla, which
//! then computes the impact against whatever is actually under the player — water, hay
//! bales, a bed, slow falling and feather falling all keep working exactly as vanilla
//! defines them.
//!
//! A fall that leaves the layer again before landing is **not** joined up: the next
//! segment is recorded over the carry, so only the last layer of a drop is measured in
//! full. Joining them would put the damage somewhere the player is not, and vanilla's own
//! per-world damage stays in place as the baseline. The comment on
//! [`resume_fall`](crate::utils::resume_fall) records what closing that gap would cost.

use pumpkin_plugin_api::events::{EventHandler, EventRef, PlayerMoveEvent};
use pumpkin_plugin_api::{Context, Server};

use crate::events::event::Event;
use crate::utils::{ignores_transitions, layer_of, resume_fall};

/// Adds the fall distance a descent carried into the layer a player is landing in.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct FallDamage;

impl Event for FallDamage {
    async fn register(context: &Context) {
        context.register_event_handler::<PlayerMoveEvent, _>(
            FallDamage,
            Self::PRIORITY,
            Self::BLOCKING,
        );
    }
}

impl EventHandler<PlayerMoveEvent> for FallDamage {
    #[expect(
        clippy::unused_async_trait_impl,
        reason = "EventHandler::handle is async by the trait; this body only reads sync state"
    )]
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerMoveEvent>) {
        let Ok(data) = event.get() else {
            return;
        };

        if ignores_transitions(&data.player) {
            return;
        }

        let Some(layer) = layer_of(&data.player) else {
            return;
        };

        let min_y = f64::from(data.player.get_world().get_min_y());

        if let Some(fallen) = resume_fall(&data.player, layer, data.to_position.1, min_y) {
            data.player.as_entity().set_fall_distance(fallen);
        }
    }
}
