//! Replaces the vanilla mobs that spawn in a layer with the Abyss's own.
//!
//! A natural spawn in a layer world is cancelled and a kind from [`mob_kinds`](crate::mob_kinds)
//! spawned in its place, at the event's own position and world — this changes *what* spawns,
//! never *where*. A kind is eligible only if its `LAYERS` lists the layer, so that list is the
//! single answer to what lives where; a layer with no eligible kind stays empty. Only natural
//! spawn reasons count, so a spawner, breeding, a spawn egg or a command is left alone.

use pumpkin_plugin_api::events::{CreatureSpawnEvent, EventHandler, EventRef};
use pumpkin_plugin_api::{Context, Server};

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

        if let Some(kind) = choose(layer, &data.position) {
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

/// Picks the kind that spawns at `position` in `layer`, if the layer lists any.
///
/// The choice is derived from the position rather than from a random source, so it needs no
/// dependency and gives the same answer for the same spot twice — handy when a spawn looks
/// wrong in game. Only the kind list is consulted, never the world, so a layer with no
/// eligible kind costs one comparison and stops.
///
/// A trader is not in the catalogue at all, so a naturally spawned villager can never come
/// from here — one would be a shopkeeper with no counter and no map data behind it.
fn choose(layer: crate::Layer, position: &(f64, f64, f64)) -> Option<MobKind> {
    let eligible: Vec<MobKind> = crate::mob_kinds()
        .into_iter()
        .filter(|kind| kind.spawns_in(layer))
        .collect();

    if eligible.is_empty() {
        return None;
    }

    let (x, y, z) = *position;
    let mixed = x.to_bits().wrapping_mul(31) ^ y.to_bits() ^ z.to_bits().wrapping_mul(17);
    let index = usize::try_from(mixed % eligible.len() as u64).unwrap_or(0);

    eligible.get(index).copied()
}
