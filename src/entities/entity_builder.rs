//! Spawning a custom entity, and the identity written onto it.

use std::future::Future;
use std::pin::Pin;

use pumpkin_plugin_api::World;
use pumpkin_plugin_api::text::TextComponent;
use pumpkin_plugin_api::wit::pumpkin::plugin::entity_types::EntityType;
use pumpkin_plugin_api::world::Entity;

use crate::utils::identity::{ENTITY_KEY, mark};

/// The boxed future an [`EntityBuilder::apply`] closure returns.
///
/// The host's entity setters are partly `async` — `clear_ai_goals` is — so the closure that
/// extends an entity has to be able to await. A closure returning a boxed future is the
/// uniform shape that lets every kind write its setup the same way.
pub(crate) type ExtendFuture<'a> = Pin<Box<dyn Future<Output = ()> + 'a>>;

/// The boxed future a kind's `spawn` constructor returns.
///
/// Spawning is `async` because [`EntityBuilder::build`] awaits the host's `spawn_entity`, and a
/// plain `fn` pointer in the mob and trader tables cannot carry an `async fn`. The `Entity` it
/// resolves to is the spawned, stamped entity.
pub(crate) type SpawnFuture<'a> = Pin<Box<dyn Future<Output = Entity> + 'a>>;

/// The closure [`EntityBuilder::apply`] stores, run against the spawned entity.
type Extend = Box<dyn for<'a> FnOnce(&'a Entity) -> ExtendFuture<'a>>;

/// Builds a custom entity property by property, then spawns and stamps it.
///
/// `Entity`'s setters return nothing, so they cannot be chained; this wraps the ones a kind
/// needs. Nothing is added beyond those calls, so a setter it lacks can be reached through
/// [`apply`](Self::apply).
pub(crate) struct EntityBuilder {
    id: u8,
    base: EntityType,
    name: Option<TextComponent>,
    extend: Option<Extend>,
}

impl EntityBuilder {
    /// Starts a spawn of `base`, claiming `id` as its identity.
    ///
    /// The identity is a parameter rather than a method so a builder cannot exist without one.
    pub(crate) fn of(id: u8, base: EntityType) -> Self {
        Self {
            id,
            base,
            name: None,
            extend: None,
        }
    }

    /// Sets the name shown above the entity.
    #[must_use]
    pub(crate) fn name(mut self, name: TextComponent) -> Self {
        self.name = Some(name);
        self
    }

    /// Runs `extend` over the spawned entity.
    ///
    /// Attributes and equipment are set here. Set attributes through `set_attribute_base`:
    /// the base is the template, so repeated calls never compound, and raising `MaxHealth`
    /// means raising `set_health` to match. The closure is `async` because clearing a vanilla
    /// type's goals is.
    #[must_use]
    pub(crate) fn apply(
        mut self,
        extend: impl for<'a> FnOnce(&'a Entity) -> ExtendFuture<'a> + 'static,
    ) -> Self {
        self.extend = Some(Box::new(extend));
        self
    }

    /// Spawns the entity in `world` at `position`, stamped with this builder's identity.
    ///
    /// Placement is not checked: a caller spawning by rule gates on the kind's layer list
    /// first, and a caller placing an entity deliberately may skip it.
    pub(crate) async fn build(self, world: &World, position: (f64, f64, f64)) -> Entity {
        let entity = world.spawn_entity(self.base, position).await;

        if let Some(name) = self.name {
            entity.set_custom_name(name);
            entity.set_custom_name_visible(true);
        }

        if let Some(extend) = self.extend {
            extend(&entity).await;
        }

        mark(&entity, ENTITY_KEY, self.id).await;
        crate::entities::mobs::target_players::track(&entity, self.id);

        entity
    }
}
