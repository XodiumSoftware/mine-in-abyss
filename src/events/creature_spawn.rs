//! Replaces the vanilla mobs that spawn in a layer with the Abyss's own.
//!
//! A natural spawn in a layer world is cancelled and a kind from [`mob_kinds`](crate::mob_kinds)
//! spawned in its place, at the event's own position and world — this changes *what* spawns,
//! never *where*. A kind is eligible only if its `LAYERS` lists the layer and its habitat and
//! aggression match the original creature. Aggressive kinds are excluded when the world disables
//! `SpawnMonsters`; an unknown or unsupported original type has no custom replacement. Only
//! natural spawn reasons count, so a spawner, breeding, a spawn egg or a command is left alone.
//!
//! The host must dispatch `CreatureSpawnEvent` for this replacement to run. A Pumpkin version
//! whose natural-spawn path bypasses that event leaves those spawns outside this handler's reach.

use pumpkin_plugin_api::events::{CreatureSpawnEvent, EventHandler, EventRef};
use pumpkin_plugin_api::{Context, GameRule, GameRuleValue, Server};

use crate::entities::mobs::mob_category::MobCategory;
use crate::entities::mobs::mob_kind::MobKind;
use crate::events::event::Event;

/// Replaces a naturally spawned vanilla mob in a layer world with a custom kind.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct CreatureSpawn;

impl Event for CreatureSpawn {
    const BLOCKING: bool = true;

    async fn register(context: &Context) {
        context.register_event_handler::<CreatureSpawnEvent, _>(
            CreatureSpawn,
            Self::PRIORITY,
            Self::BLOCKING,
        );
    }
}

impl EventHandler<CreatureSpawnEvent> for CreatureSpawn {
    async fn handle(&self, _server: Server, event: EventRef<'_, CreatureSpawnEvent>) {
        let Ok(data) = event.get() else {
            return;
        };

        if !is_natural(&data.spawn_reason) {
            note_reason(&data.spawn_reason);
            return;
        }

        let Some(layer) = crate::layer_for_world(&data.target_world.get_name()) else {
            return;
        };

        let profile = SpawnProfile::of(&data.entity_type);
        if profile.is_none() {
            note_type(&data.entity_type);
        }

        if let Some(kind) = choose(layer, &data.position, profile, monsters_enabled(&data)) {
            let (x, y, z) = data.position;
            (kind.spawn)(&data.target_world, (x, y, z)).await;
        }

        let cancelled = CreatureSpawnEvent {
            cancelled: true,
            ..data
        };
        if let Err(error) = event.set(cancelled) {
            tracing::error!("Failed to cancel the vanilla creature spawn: {error}");
        }
    }
}

/// The spawn reasons treated as the world spawning a mob on its own.
///
/// The API carries `spawn-reason` as a bare `string` with no documented vocabulary, so these
/// are the spellings observed to mean "natural". An unrecognised reason is **not** treated as
/// natural, and is logged once by [`note_reason`] so the real spelling can be seen in game
/// rather than guessed at.
const NATURAL_REASONS: [&str; 4] = ["natural", "chunk_generation", "chunkgeneration", "default"];

/// Returns whether `reason` means the world spawned this mob on its own.
///
/// A deliberate spawn — a spawner, a breeding pair, a spawn egg or a command — is left alone,
/// so cancelling here never removes a mob a player or operator asked for.
fn is_natural(reason: &str) -> bool {
    NATURAL_REASONS
        .iter()
        .any(|known| known.eq_ignore_ascii_case(reason))
}

/// Logs a spawn reason the plugin does not recognise.
///
/// Without this the two failure modes are indistinguishable: a layer that spawns nothing
/// because no kind lives there looks exactly like a layer that spawns nothing because the
/// host words its reason differently. A debug line names the unexpected spellings, so the
/// real vocabulary can be read off a live server instead of guessed at.
///
/// Logged at `debug` rather than `warn`: this fires on every deliberate spawn in the world,
/// and an unexpected spelling is something to look up once, not a fault to report on every
/// tick of a busy server.
fn note_reason(reason: &str) {
    tracing::debug!("Unrecognised creature spawn reason '{reason}'; not replaced");
}

/// Returns whether the event's world currently permits monster spawning.
fn monsters_enabled(data: &CreatureSpawnEvent) -> bool {
    matches!(
        data.target_world.get_game_rule(GameRule::SpawnMonsters),
        GameRuleValue::Bool(true)
    )
}

/// Logs an original entity type for which no reviewed spawn profile exists.
fn note_type(entity_type: &str) {
    tracing::debug!("Unrecognised creature type '{entity_type}'; no custom replacement");
}

/// The habitat and disposition a vanilla spawn requires from its replacement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SpawnProfile {
    /// Where the creature moves.
    habitat: Habitat,
    /// Whether it may attack without provocation.
    aggressive: bool,
}

impl SpawnProfile {
    /// Resolves a reviewed vanilla registry name to its replacement requirements.
    fn of(entity_type: &str) -> Option<Self> {
        let entity_type = entity_type
            .strip_prefix("minecraft:")
            .unwrap_or(entity_type);
        let (habitat, aggressive) = match entity_type {
            "armadillo" | "camel" | "cat" | "chicken" | "cow" | "donkey" | "fox" | "horse"
            | "llama" | "mooshroom" | "mule" | "ocelot" | "panda" | "pig" | "rabbit" | "sheep"
            | "snow_golem" | "trader_llama" | "wolf" => (Habitat::Land, false),
            "cave_spider" | "creeper" | "endermite" | "evoker" | "goat" | "hoglin" | "husk"
            | "magma_cube" | "pillager" | "ravager" | "shulker" | "silverfish" | "skeleton"
            | "slime" | "spider" | "stray" | "vindicator" | "witch" | "wither_skeleton"
            | "zoglin" | "zombie" | "zombie_villager" => (Habitat::Land, true),
            "allay" | "bat" | "bee" | "parrot" => (Habitat::Air, false),
            "blaze" | "breeze" | "ghast" | "phantom" | "vex" => (Habitat::Air, true),
            "axolotl" | "cod" | "dolphin" | "glow_squid" | "salmon" | "squid" | "tadpole"
            | "tropical_fish" => (Habitat::Water, false),
            "drowned" | "elder_guardian" | "guardian" | "pufferfish" => (Habitat::Water, true),
            _ => return None,
        };
        Some(Self {
            habitat,
            aggressive,
        })
    }
}

/// The movement environment shared by an original and replacement creature.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Habitat {
    /// Walks on land.
    Land,
    /// Moves through the air.
    Air,
    /// Moves through water.
    Water,
}

/// Returns the replacement profile supplied by a custom kind's shared category behavior.
fn category_profile(category: MobCategory) -> SpawnProfile {
    let habitat = match category {
        MobCategory::Passive | MobCategory::Docile | MobCategory::Hostile => Habitat::Land,
        MobCategory::Aerial => Habitat::Air,
        MobCategory::Aquatic => Habitat::Water,
    };
    SpawnProfile {
        habitat,
        aggressive: category.is_aggressive(),
    }
}

/// Returns whether a kind satisfies the layer, original profile, and world monster rule.
fn is_eligible(
    kind: MobKind,
    layer: crate::Layer,
    profile: SpawnProfile,
    monsters_enabled: bool,
) -> bool {
    kind.spawns_in(layer)
        && category_profile(kind.category) == profile
        && (monsters_enabled || !kind.category.is_aggressive())
}

/// Picks a compatible kind at `position` in `layer`, if one is eligible.
///
/// The choice is derived from the position rather than from a random source, so it needs no
/// dependency and gives the same answer for the same spot twice. Unknown original types and
/// profiles no custom category can satisfy produce no replacement.
fn choose(
    layer: crate::Layer,
    position: &(f64, f64, f64),
    profile: Option<SpawnProfile>,
    monsters_enabled: bool,
) -> Option<MobKind> {
    let eligible: Vec<MobKind> = crate::mob_kinds()
        .into_iter()
        .filter(|kind| {
            profile.is_some_and(|profile| is_eligible(*kind, layer, profile, monsters_enabled))
        })
        .collect();

    if eligible.is_empty() {
        return None;
    }

    let (x, y, z) = *position;
    let mixed = x.to_bits().wrapping_mul(31) ^ y.to_bits() ^ z.to_bits().wrapping_mul(17);
    let index = usize::try_from(mixed % eligible.len() as u64).unwrap_or(0);

    eligible.get(index).copied()
}

#[cfg(test)]
mod tests {
    use super::{Habitat, SpawnProfile, category_profile, is_eligible};

    #[test]
    fn candidates_require_matching_habitat_and_aggression() {
        for kind in crate::mob_kinds() {
            let layer = kind.layers[0];
            let profile = category_profile(kind.category);
            assert!(is_eligible(kind, layer, profile, true));

            let wrong_aggression = SpawnProfile {
                aggressive: !profile.aggressive,
                ..profile
            };
            assert!(!is_eligible(kind, layer, wrong_aggression, true));

            let wrong_habitat = SpawnProfile {
                habitat: match profile.habitat {
                    Habitat::Land => Habitat::Water,
                    Habitat::Air | Habitat::Water => Habitat::Land,
                },
                ..profile
            };
            assert!(!is_eligible(kind, layer, wrong_habitat, true));
        }
    }

    #[test]
    fn disabled_monsters_exclude_every_aggressive_kind() {
        for kind in crate::mob_kinds() {
            let profile = category_profile(kind.category);
            let eligible = is_eligible(kind, kind.layers[0], profile, false);
            assert_eq!(eligible, !kind.category.is_aggressive());
        }
    }

    #[test]
    fn profiles_use_reviewed_registry_names() {
        assert_eq!(
            SpawnProfile::of("minecraft:zombie"),
            Some(SpawnProfile {
                habitat: Habitat::Land,
                aggressive: true,
            })
        );
        assert_eq!(
            SpawnProfile::of("cod"),
            Some(SpawnProfile {
                habitat: Habitat::Water,
                aggressive: false,
            })
        );
        assert_eq!(SpawnProfile::of("not_a_real_creature"), None);
    }

    #[test]
    fn unprovoked_special_cases_are_aggressive() {
        for entity_type in ["goat", "pufferfish"] {
            assert!(
                SpawnProfile::of(entity_type).is_some_and(|profile| profile.aggressive),
                "{entity_type} must not select a passive replacement"
            );
        }
    }

    #[test]
    fn amphibious_types_do_not_select_water_only_replacements() {
        assert_eq!(SpawnProfile::of("frog"), None);
        assert_eq!(SpawnProfile::of("turtle"), None);
    }
}
