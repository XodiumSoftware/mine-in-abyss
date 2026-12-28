//! Gives aggressive custom mobs a nearest-player target.
//!
//! The pinned host's custom-goal predicates never start, so this uses a repeating scheduler
//! instead of `AiGoal`. Replace it with a custom goal once the host forwards both predicates.
//! Tracking starts after each custom spawn, with one recovery pass for entities already loaded
//! when the plugin starts.

use std::cell::RefCell;
use std::collections::HashMap;

use pumpkin_plugin_api::common::GameMode;
use pumpkin_plugin_api::scheduler::{schedule_delayed_task, schedule_repeating_task};
use pumpkin_plugin_api::wit::pumpkin::plugin::attributes::Attribute;
use pumpkin_plugin_api::world::Entity;
use pumpkin_plugin_api::{Player, Server};

use crate::entities::mobs::hostile::vineblaster::Vineblaster;
use crate::utils::identity::{ENTITY_KEY, id_of};

/// Ticks between target reviews.
const TARGET_PERIOD: u64 = 10;
/// Follow range used when a mob has no usable attribute value.
const DEFAULT_TARGET_RANGE: f64 = 16.0;
/// Upper bound for a targeting scan, in blocks.
const MAX_TARGET_RANGE: f64 = 64.0;

thread_local! {
    /// Aggressive custom mobs by their current runtime entity id.
    static TRACKED: RefCell<HashMap<i32, TrackedMob>> = RefCell::new(HashMap::new());
}

/// Resolution details for one aggressive custom mob.
#[derive(Debug, Clone)]
struct TrackedMob {
    /// The entity's current runtime id, rediscovered after a restart.
    entity_id: i32,
    /// The world in which the entity was spawned or recovered.
    world: String,
}

/// Tracks an aggressive custom mob after spawn or recovery.
pub(crate) fn track(entity: &Entity, id: u8) {
    if id == Vineblaster::ID || !entity.is_valid() || entity.is_dead() {
        return;
    }

    let Some(kind) = crate::mob_kinds().into_iter().find(|kind| kind.id == id) else {
        return;
    };
    if !kind.category.is_aggressive() {
        return;
    }

    let Ok(entity_id) = i32::try_from(entity.get_id()) else {
        tracing::warn!("Cannot track an entity id outside the host's signed id range");
        return;
    };

    let world = entity.get_world().get_name();
    TRACKED.with(|tracked| {
        tracked
            .borrow_mut()
            .insert(entity_id, TrackedMob { entity_id, world });
    });
}

/// Removes a mob from targeting after its confirmed death.
pub(crate) fn untrack(entity_id: i32) {
    TRACKED.with(|tracked| {
        tracked.borrow_mut().remove(&entity_id);
    });
}

/// Schedules startup recovery and the repeating target review.
pub(crate) fn schedule() -> u32 {
    schedule_delayed_task(1, |server| async move {
        recover(&server).await;
    });
    schedule_repeating_task(1, TARGET_PERIOD, |server| async move {
        update_all(&server);
    })
}

/// Recovers aggressive custom mobs that were already loaded at plugin startup.
async fn recover(server: &Server) {
    for world in server.get_all_worlds() {
        for entity in world.get_entities() {
            if !entity.is_mob() || !entity.is_valid() || entity.is_dead() {
                continue;
            }

            if let Some(id) = id_of(&entity, ENTITY_KEY).await {
                track(&entity, id);
            }
        }
    }
}

/// Reviews every tracked mob without retaining the registry borrow during host calls.
fn update_all(server: &Server) {
    let tracked: Vec<_> = TRACKED.with(|tracked| tracked.borrow().values().cloned().collect());
    let mut players_by_world: HashMap<String, Vec<Player>> = HashMap::new();

    for record in tracked {
        let Some(world) = server.get_world_by_name(&record.world) else {
            continue;
        };
        let Some(entity) = world.get_entity_by_id(record.entity_id) else {
            continue;
        };
        if !entity.is_valid() || entity.is_dead() {
            untrack(record.entity_id);
            continue;
        }

        let players = players_by_world
            .entry(record.world.clone())
            .or_insert_with(|| server.get_players_in_world(world));
        update_target(&entity, players);
    }
}

/// Preserves a valid target or replaces it with the nearest eligible player.
fn update_target(entity: &Entity, players: &[Player]) {
    let Some(mob) = entity.as_mob() else {
        return;
    };

    let origin = entity.get_position();
    let range = follow_range(entity);
    let current = mob.get_target();
    let current_is_valid = current.as_ref().is_some_and(|target| {
        players.iter().any(|player| {
            player.as_entity().get_id() == target.get_id()
                && targetable(player)
                && within_range(origin, player.get_position(), range)
        })
    });
    if current_is_valid {
        return;
    }

    let nearest = nearest_index(
        origin,
        range,
        players
            .iter()
            .map(|player| (player.get_position(), targetable(player))),
    );
    if nearest.is_none() && current.is_none() {
        return;
    }

    let target = nearest
        .and_then(|index| players.get(index))
        .map(Player::as_entity);
    mob.set_target(target);
}

/// Returns whether a player is a living, attackable survival-mode target.
fn targetable(player: &Player) -> bool {
    let entity = player.as_entity();
    matches!(
        player.get_gamemode(),
        GameMode::Survival | GameMode::Adventure
    ) && player.get_health() > 0.0
        && entity.is_valid()
        && !entity.is_dead()
}

/// Returns the mob's effective, bounded follow range.
fn follow_range(entity: &Entity) -> f64 {
    let range = entity.as_living().map_or(DEFAULT_TARGET_RANGE, |living| {
        living.get_attribute_value(Attribute::FollowRange)
    });
    if range.is_finite() && range > 0.0 {
        range.min(MAX_TARGET_RANGE)
    } else {
        DEFAULT_TARGET_RANGE
    }
}

/// Returns whether two positions are within `range` of each other.
fn within_range(origin: (f64, f64, f64), candidate: (f64, f64, f64), range: f64) -> bool {
    distance_squared(origin, candidate) <= range * range
}

/// Returns the nearest eligible candidate's index using squared distances.
fn nearest_index(
    origin: (f64, f64, f64),
    range: f64,
    candidates: impl IntoIterator<Item = ((f64, f64, f64), bool)>,
) -> Option<usize> {
    let mut nearest = None;
    let mut nearest_distance = f64::INFINITY;

    for (index, (position, eligible)) in candidates.into_iter().enumerate() {
        let distance = distance_squared(origin, position);
        if eligible && distance <= range * range && distance < nearest_distance {
            nearest = Some(index);
            nearest_distance = distance;
        }
    }

    nearest
}

/// Returns the squared distance between two positions.
fn distance_squared(origin: (f64, f64, f64), candidate: (f64, f64, f64)) -> f64 {
    let x = origin.0 - candidate.0;
    let y = origin.1 - candidate.1;
    let z = origin.2 - candidate.2;
    x * x + y * y + z * z
}

#[cfg(test)]
mod tests {
    use super::{nearest_index, within_range};

    #[test]
    fn nearest_candidate_wins_and_ineligible_candidates_are_skipped() {
        let candidates = [
            ((5.0, 0.0, 0.0), true),
            ((2.0, 0.0, 0.0), true),
            ((1.0, 0.0, 0.0), false),
        ];

        assert_eq!(nearest_index((0.0, 0.0, 0.0), 10.0, candidates), Some(1));
    }

    #[test]
    fn range_is_inclusive_and_empty_selection_clears() {
        assert!(within_range((0.0, 0.0, 0.0), (3.0, 0.0, 0.0), 3.0));
        assert!(!within_range((0.0, 0.0, 0.0), (3.1, 0.0, 0.0), 3.0));
        assert_eq!(
            nearest_index((0.0, 0.0, 0.0), 3.0, [((4.0, 0.0, 0.0), true)]),
            None
        );
    }

    #[test]
    fn equal_distance_preserves_the_first_candidate() {
        let candidates = [((2.0, 0.0, 0.0), true), ((0.0, 2.0, 0.0), true)];
        assert_eq!(nearest_index((0.0, 0.0, 0.0), 4.0, candidates), Some(0));
    }
}
