//! The carried fall distance of a descent that crossed a layer boundary.

use std::cell::RefCell;
use std::collections::HashMap;

use pumpkin_plugin_api::Player;

use super::general::key;
use crate::Layer;

thread_local! {
    /// Fall distances a descent carried into the layer it arrived in, keyed by player id.
    ///
    /// Vanilla resets a player's fall distance when a descent swaps worlds, so per-world falls
    /// would never reach a damaging distance. The carry is settled when the player lands,
    /// vanilla resets the resumed fall, or the player falls below the world floor.
    ///
    /// Deliberately not persistent: an in-flight fall has no meaning across a restart, and a
    /// stale entry could injure a player with no memory of the drop.
    static FALL_CARRY: RefCell<HashMap<String, FallCarry>> = RefCell::new(HashMap::new());
}

/// How far a player had fallen when a descent swapped them into the next layer.
#[derive(Debug, Clone, Copy)]
struct FallCarry {
    /// The fall distance measured before the world change, in blocks.
    distance: f32,
    /// The layer the descent arrived in, which owns the landing.
    layer: Layer,
    /// Whether the destination fall has been observed or seeded with the carry.
    resumed: bool,
}

impl FallCarry {
    /// Resumes this carry, returning its next state and the distance to write.
    fn resume(mut self, layer: Layer, distance: f32) -> (Option<Self>, Option<f32>) {
        if self.layer != layer {
            return (Some(self), None);
        }

        if self.resumed && distance <= 0.0 {
            return (None, None);
        }

        self.resumed |= distance > 0.0;
        let carried = (self.distance > distance).then_some(self.distance + distance);
        self.resumed |= carried.is_some_and(|fallen| fallen > 0.0);
        (Some(self), carried)
    }
}

/// Records that `player` fell `distance` blocks before a descent into `layer`.
///
/// Replaces any previous carry: a player can only be in one fall at a time.
pub(crate) fn carry_fall(player: &Player, distance: f32, layer: Layer) {
    FALL_CARRY.with(|map| {
        map.borrow_mut().insert(
            key(player),
            FallCarry {
                distance,
                layer,
                resumed: false,
            },
        );
    });
}

/// Returns the fall distance `player` should have in `layer` at `y`: the part carried plus
/// whatever they have already fallen here, so the landing is the one vanilla eventually sees.
///
/// `min_y` is the floor of the world the player is in, `World::get_min_y`.
#[must_use]
pub(crate) fn resume_fall(player: &Player, layer: Layer, y: f64, min_y: f64) -> Option<f32> {
    let distance = player.as_entity().get_fall_distance();

    if fall_finished(y, min_y, player.as_entity().is_on_ground()) {
        take_fall(player);
        return None;
    }

    let id = key(player);
    FALL_CARRY.with(|map| {
        let mut map = map.borrow_mut();
        let (next, fallen) = map.get(&id).copied()?.resume(layer, distance);
        if let Some(carry) = next {
            map.insert(id, carry);
        } else {
            map.remove(&id);
        }
        fallen
    })
}

/// Ends `player`'s carried fall, if any. Called where a descent cannot continue, so a stale
/// distance is never replayed onto a later, unrelated fall.
pub(crate) fn clear_fall(player: &Player) {
    take_fall(player);
}

/// Returns `true` when landing or passing below the world floor ends a carried fall.
#[must_use]
fn fall_finished(y: f64, min_y: f64, on_ground: bool) -> bool {
    on_ground || below_floor(y, min_y)
}

/// Clears `player`'s carried fall, returning `true` if there was one.
fn take_fall(player: &Player) -> bool {
    FALL_CARRY.with(|map| map.borrow_mut().remove(&key(player)).is_some())
}

/// Returns `true` once a descent has fallen below the world floor `min_y`, where the carry
/// must stop being added: vanilla's own fall accounting takes over from there.
#[must_use]
fn below_floor(y: f64, min_y: f64) -> bool {
    y < min_y
}

#[cfg(test)]
mod tests {
    use super::{FallCarry, below_floor, fall_finished};
    use crate::Layer;

    fn carry() -> FallCarry {
        FallCarry {
            distance: 30.0,
            layer: Layer::First,
            resumed: false,
        }
    }

    #[test]
    fn the_carry_stops_at_the_floor_exclusive() {
        assert!(below_floor(-64.01, -64.0));
        assert!(!below_floor(-64.0, -64.0));
        assert!(!below_floor(-63.0, -64.0));
    }

    #[test]
    fn the_floor_is_read_from_the_world_not_the_constant() {
        let floor = 0.0;
        assert!(below_floor(-0.01, floor));
        assert!(!below_floor(0.0, floor));
        assert!(!below_floor(64.0, floor));
    }

    #[test]
    fn landing_above_the_floor_finishes_the_carry() {
        assert!(fall_finished(10.0, 0.0, true));
        assert!(!fall_finished(10.0, 0.0, false));
    }

    #[test]
    fn world_change_zero_applies_a_fresh_carry() {
        let (next, fallen) = carry().resume(Layer::First, 0.0);

        assert_eq!(fallen, Some(30.0));
        assert!(next.is_some_and(|carry| carry.resumed));
    }

    #[test]
    fn vanilla_reset_after_resume_consumes_the_carry() {
        let (next, _) = carry().resume(Layer::First, 1.0);
        let (next, fallen) = next
            .expect("the first move retains the carry")
            .resume(Layer::First, 0.0);

        assert!(next.is_none());
        assert_eq!(fallen, None);
    }
}
