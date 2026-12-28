//! Detects a player leaving a layer through its void or ceiling.
//!
//! Players in **creative or spectator mode** are left alone, as are **dead** players: they
//! are never teleported between layers or afflicted by the curse.
//!
//! A transition is **one-shot**: the move event fires on every movement, so a latch
//! prevents a player standing inside the void or ceiling band from being teleported (and
//! cursed) again and again. The latch is taken here and released by
//! [`LayerJoin`](super::layer_join) once the world change lands.
//!
//! A successful transition also **cancels** the move event: the teleport has already
//! placed the player, and the original move describes a position inside the band of the
//! world they just left.
//!
//! If the destination world is unavailable — because
//! [`Worlds::setup`](crate::Worlds::setup) failed for that layer — the failure is logged
//! rather than swallowed, so the player being stuck in the void leaves a trace.
//!
//! A descent **carries its fall distance** into the next layer. Vanilla resets the
//! distance when the world changes, so the descent would otherwise end the fall: the
//! player would fall out of `First` unhurt, and only the last layer would hurt them. The
//! distance is measured at the moment of the swap and handed to
//! [`FallDamage`](super::fall_damage), which adds it to the fall in the layer arrived in.
//!
//! A descent **does not carry the monsters**. Entities cannot change layers, so the mobs a
//! player leaves behind in the layer above stay there: what was chasing them does not
//! follow, and the layer they land in holds only its own inhabitants.
//!
//! Leaving the Abyss at either end — above `Orth` or below `Seventh` — does nothing: there
//! is no layer to move to. Below `Seventh` the carry is dropped instead, so the fall is
//! handed to vanilla's void damage.

use pumpkin_plugin_api::events::{EventHandler, EventRef, PlayerMoveEvent};
use pumpkin_plugin_api::{Context, Player, Server};

use crate::events::event::Event;
use crate::layer::Layer;
use crate::utils::{
    arrived_by_teleport, begin_transition, carry_fall, clear_fall, end_transition,
    ignores_transitions, layer_of, world_for,
};

/// Detects a player leaving a layer through its void or ceiling.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct LayerLeave;

impl Event for LayerLeave {
    const BLOCKING: bool = true;

    async fn register(context: &Context) {
        context.register_event_handler::<PlayerMoveEvent, _>(
            LayerLeave,
            Self::PRIORITY,
            Self::BLOCKING,
        );
    }
}

impl EventHandler<PlayerMoveEvent> for LayerLeave {
    async fn handle(&self, server: Server, event: EventRef<'_, PlayerMoveEvent>) {
        let Ok(data) = event.get() else {
            return;
        };

        if ignores_transitions(&data.player) {
            return;
        }

        let Some(layer) = layer_of(&data.player) else {
            return;
        };

        let world = data.player.get_world();
        let min_y = f64::from(world.get_min_y());
        let max_y = f64::from(world.get_max_y());
        if arrived_by_teleport(&data.player, data.to_position.1, min_y, max_y) {
            return;
        }

        let direction = match data.to_position.1 {
            y if y < min_y => Direction::Down,
            y if y > max_y => Direction::Up,
            _ => return,
        };

        if !begin_transition(&data.player) {
            return;
        }

        let moved = match direction {
            Direction::Down => {
                if let Some(layer) = layer.next() {
                    down(&server, &data.player, layer).await
                } else {
                    clear_fall(&data.player);
                    false
                }
            }
            Direction::Up => {
                if let Some(layer) = layer.prev() {
                    up(&server, &data.player, layer).await
                } else {
                    clear_fall(&data.player);
                    false
                }
            }
        };

        if !moved {
            end_transition(&data.player);
            return;
        }

        let cancelled = PlayerMoveEvent {
            cancelled: true,
            ..data
        };
        if let Err(error) = event.set(cancelled) {
            tracing::error!("Failed to cancel the layer-crossing move: {error}");
        }
    }
}

/// Which way out of a layer a player is heading.
#[derive(Debug, Clone, Copy)]
enum Direction {
    /// Fell out of the bottom of the layer.
    Down,
    /// Rose through the ceiling of the layer.
    Up,
}

/// Sends a player up to `layer`, keeping their X and Z position.
///
/// Returns `false` if the destination world is unavailable, leaving the event untouched.
async fn up(server: &Server, player: &Player, layer: Layer) -> bool {
    let Some(world) = world_for(server, layer, "it cannot be entered") else {
        return false;
    };

    super::curse::apply(player, layer).await;

    let (x, _, z) = player.get_position();
    player
        .teleport(
            (x, Layer::exit_y(f64::from(world.get_min_y())), z),
            None,
            None,
            world,
        )
        .await;
    true
}

/// Sends a player down to `layer`, keeping their X and Z position.
///
/// Returns `false` if the destination world is unavailable, leaving the event untouched.
async fn down(server: &Server, player: &Player, layer: Layer) -> bool {
    let Some(world) = world_for(server, layer, "it cannot be entered") else {
        return false;
    };

    let fallen_before_world_change = player.as_entity().get_fall_distance();

    let (x, _, z) = player.get_position();
    player
        .teleport(
            (x, Layer::entry_y(f64::from(world.get_max_y())), z),
            None,
            None,
            world,
        )
        .await;

    carry_fall(player, fallen_before_world_change, layer);
    true
}
