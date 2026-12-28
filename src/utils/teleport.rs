//! Recognising a move that merely reports where a teleport put the player.

use std::cell::RefCell;
use std::collections::HashMap;

use pumpkin_plugin_api::Player;

use super::general::key;

thread_local! {
    /// Players whose current out-of-bounds position came from a teleport, keyed by player id.
    ///
    /// A teleport is not a climb, so neither its arrival nor later moves outside the same
    /// world's bounds may cause a layer transition. `LayerTeleport` records the destination,
    /// and the record is cleared when the player comes back inside those bounds.
    static TELEPORTED: RefCell<HashMap<String, Teleport>> = RefCell::new(HashMap::new());
}

/// How far a move may differ from a teleport destination and still count as the same
/// arrival, in blocks. Covers the drift between the requested and applied position.
const TELEPORT_TOLERANCE: f64 = 2.0;

/// A teleport destination and whether its arrival move has been observed.
#[derive(Debug, Clone, Copy)]
struct Teleport {
    /// The requested destination Y.
    y: f64,
    /// Whether a move near `y` has confirmed the arrival.
    arrived: bool,
}

impl Teleport {
    /// Returns the next record and whether a move outside the bounds belongs to this teleport.
    fn suppress(self, y: f64, min_y: f64, max_y: f64) -> (Option<Self>, bool) {
        let bounds = min_y..=max_y;
        if bounds.contains(&self.y) || bounds.contains(&y) {
            return (None, false);
        }

        if self.arrived {
            return (Some(self), true);
        }

        if (self.y - y).abs() < TELEPORT_TOLERANCE {
            (
                Some(Self {
                    arrived: true,
                    ..self
                }),
                true,
            )
        } else {
            (None, false)
        }
    }
}

/// Records that `player` was teleported to `y`, so the next move is not read as a climb.
pub(crate) fn note_teleport(player: &Player, y: f64) {
    TELEPORTED.with(|map| {
        map.borrow_mut()
            .insert(key(player), Teleport { y, arrived: false });
    });
}

/// Returns `true` while a move continues an out-of-bounds position reached by teleport.
///
/// The first move must be near the recorded destination, which prevents a stale record from
/// swallowing an unrelated crossing. Once confirmed, moves remain suppressed until the player
/// re-enters the world's vertical bounds.
#[must_use]
pub(crate) fn arrived_by_teleport(player: &Player, y: f64, min_y: f64, max_y: f64) -> bool {
    let id = key(player);
    TELEPORTED.with(|map| {
        let mut map = map.borrow_mut();
        let Some(teleport) = map.get(&id).copied() else {
            return false;
        };
        let (next, suppress) = teleport.suppress(y, min_y, max_y);
        if let Some(teleport) = next {
            map.insert(id, teleport);
        } else {
            map.remove(&id);
        }
        suppress
    })
}

#[cfg(test)]
mod tests {
    use super::Teleport;

    #[test]
    fn out_of_bounds_teleport_suppresses_moves_until_reentry() {
        let arrival = Teleport {
            y: 400.0,
            arrived: false,
        };
        let (next, suppress) = arrival.suppress(400.0, -64.0, 320.0);
        assert!(suppress);

        let (next, suppress) = next
            .expect("the arrival remains tracked")
            .suppress(401.0, -64.0, 320.0);
        assert!(suppress);

        let (next, suppress) = next
            .expect("continued movement remains tracked")
            .suppress(320.0, -64.0, 320.0);
        assert!(!suppress);
        assert!(next.is_none());
    }

    #[test]
    fn stale_teleport_does_not_suppress_an_unrelated_crossing() {
        let arrival = Teleport {
            y: 400.0,
            arrived: false,
        };
        let (next, suppress) = arrival.suppress(321.0, -64.0, 320.0);

        assert!(!suppress);
        assert!(next.is_none());
    }

    #[test]
    fn in_bounds_teleport_does_not_suppress_a_genuine_crossing() {
        let arrival = Teleport {
            y: 319.0,
            arrived: false,
        };
        let (next, suppress) = arrival.suppress(320.5, -64.0, 320.0);

        assert!(!suppress);
        assert!(next.is_none());
    }
}
