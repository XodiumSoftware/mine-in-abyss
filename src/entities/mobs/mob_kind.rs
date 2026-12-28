//! One entry of the mob catalogue.
//!
//! The catalogue serves [`CreatureSpawn`](crate::events::creature_spawn),
//! [`EntityDeath`](crate::events::entity_death::EntityDeath), and `/abyss spawn`. An entry
//! carries its permanent id, display name, layers, behavior, drops, and spawn function.
//!
//! A kind states those on itself: `ID`, `LAYERS`, `CATEGORY` and `DROPS` are constants beside its
//! `spawn` constructor, so the values are still written in one place even though the catalogue has
//! to copy them into a plain struct to iterate over.
use pumpkin_plugin_api::World;

use crate::entities::entity_builder::SpawnFuture;
use crate::entities::mobs::drops::DropSpec;
use crate::entities::mobs::mob_category::MobCategory;
use crate::layer::Layer;

/// Everything about a mob kind that spawn and death rules read, plus its spawn function.
#[derive(Debug, Clone, Copy)]
pub(crate) struct MobKind {
    /// The permanent custom-entity identifier shared by spawning and drops.
    pub(crate) id: u8,
    /// The kind's display name, as its own `spawn` sets it.
    ///
    /// Carried here so `/abyss spawn` can look a kind up by name without a second table; the
    /// spawn rule ignores it.
    pub(crate) name: &'static str,
    /// The layers the kind may spawn in, from the kind's `LAYERS`.
    pub(crate) layers: &'static [Layer],
    /// How the kind behaves towards players, from the kind's `CATEGORY`.
    ///
    /// Spawn replacement uses this to match the original creature's habitat and aggression,
    /// and to keep aggressive kinds out of worlds with monster spawning disabled.
    pub(crate) category: MobCategory,
    /// The independent drop rows this kind rolls on death.
    pub(crate) drops: &'static [DropSpec],
    /// Spawns the kind, from the kind's own `spawn` constructor.
    ///
    /// Returns a boxed future because spawning an entity is `async`, and a plain `fn`
    /// pointer cannot carry an `async fn`. The caller awaits it.
    pub(crate) spawn: fn(&World, (f64, f64, f64)) -> SpawnFuture<'_>,
}

impl MobKind {
    /// Builds the catalogue entry for one kind.
    pub(crate) const fn of(
        id: u8,
        name: &'static str,
        layers: &'static [Layer],
        category: MobCategory,
        drops: &'static [DropSpec],
        spawn: fn(&World, (f64, f64, f64)) -> SpawnFuture<'_>,
    ) -> Self {
        Self {
            id,
            name,
            layers,
            category,
            drops,
            spawn,
        }
    }

    /// Returns whether this kind answers to `name`, case-insensitively.
    #[must_use]
    pub(crate) fn is_named(&self, name: &str) -> bool {
        self.name.eq_ignore_ascii_case(name)
    }

    /// Returns whether this kind may spawn in `layer`.
    #[must_use]
    pub(crate) fn spawns_in(&self, layer: Layer) -> bool {
        self.layers.contains(&layer)
    }
}
