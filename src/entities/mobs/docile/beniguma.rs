//! A docile wolf of the upper layers.
//!
//! Two parts are not obvious from the code below. The wolf's own goals are cleared first,
//! because a spawned wolf would chase and bite a player and the category says it must not.
//! And every stat but health is authored rather than wiki data: the wiki records its health, so
//! the remaining values are vanilla-wolf figures set explicitly, to be tuned by playtesting.

use pumpkin_plugin_api::World;
use pumpkin_plugin_api::text::TextComponent;
use pumpkin_plugin_api::wit::pumpkin::plugin::attributes::Attribute;
use pumpkin_plugin_api::wit::pumpkin::plugin::entity_types::EntityType;

use crate::entities::entity_builder::{EntityBuilder, SpawnFuture};
use crate::entities::mobs::drops::DropSpec;
use crate::entities::mobs::mob_category::MobCategory;
use crate::layer::Layer;
use crate::utils::rgb;

/// A docile wolf of the Depths of the Abyss.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Beniguma;

impl Beniguma {
    /// The permanent custom-entity identifier shared by spawning and drops.
    pub(crate) const ID: u8 = 1;

    /// This kind's drop table, in wiki order.
    pub(crate) const DROPS: &'static [DropSpec] = &[
        DropSpec::custom("beniguma fur", 6_000, 1, 2),
        DropSpec::vanilla("sweet_berries", 6_000, 1, 3),
    ];

    /// The layers this kind may spawn in.
    pub(crate) const LAYERS: &'static [Layer] = &[Layer::First];

    /// How this kind behaves towards players.
    pub(crate) const CATEGORY: MobCategory = MobCategory::Docile;

    /// Spawns this kind in `world` at `position`.
    ///
    /// Its goals and pathfinding come from the shared `Docile` pass in
    /// [`MobCategory::apply_ai`], so they stay identical to every other docile kind.
    pub(crate) fn spawn(world: &World, position: (f64, f64, f64)) -> SpawnFuture<'_> {
        Box::pin(async move {
            EntityBuilder::of(Self::ID, EntityType::Wolf)
                .name(TextComponent::text("Beniguma").color_rgb(rgb(0x82, 0x42, 0x43)))
                .apply(|entity| {
                    Box::pin(async move {
                        if let Some(living) = entity.as_living() {
                            living.set_attribute_base(Attribute::MaxHealth, 16.0);
                            living.set_health(16.0);
                            living.set_attribute_base(Attribute::AttackDamage, 3.0);
                            living.set_attribute_base(Attribute::MovementSpeed, 0.3);
                            living.set_attribute_base(Attribute::FollowRange, 32.0);
                        }

                        Beniguma::CATEGORY.apply_ai(entity).await;
                    })
                })
                .build(world, position)
                .await
        })
    }
}
