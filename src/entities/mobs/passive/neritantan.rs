//! The Neritantan, a passive mob of the Abyss.

use pumpkin_plugin_api::World;
use pumpkin_plugin_api::text::TextComponent;
use pumpkin_plugin_api::wit::pumpkin::plugin::attributes::Attribute;
use pumpkin_plugin_api::wit::pumpkin::plugin::entity_types::EntityType;

use crate::entities::entity_builder::{EntityBuilder, SpawnFuture};
use crate::entities::mobs::drops::DropSpec;
use crate::entities::mobs::mob_category::MobCategory;
use crate::layer::Layer;
use crate::utils::rgb;

/// A harmless creature, met in the second layer and the third layer.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Neritantan;

impl Neritantan {
    /// The permanent custom-entity identifier shared by spawning and drops.
    pub(crate) const ID: u8 = 27;

    /// This kind's drop table, in wiki order.
    pub(crate) const DROPS: &'static [DropSpec] = &[
        DropSpec::custom("neritantan meat raw", 6_000, 1, 2),
        DropSpec::vanilla("beetroot_seeds", 3_000, 1, 2),
        DropSpec::vanilla("melon_seeds", 3_000, 1, 2),
        DropSpec::vanilla("pumpkin_seeds", 3_000, 1, 2),
        DropSpec::vanilla("sweet_berries", 3_000, 1, 2),
    ];

    /// The layers this kind may spawn in.
    pub(crate) const LAYERS: &'static [Layer] = &[Layer::Second, Layer::Third];

    /// How this kind behaves towards players.
    pub(crate) const CATEGORY: MobCategory = MobCategory::Passive;

    /// Spawns this kind in `world` at `position`.
    pub(crate) fn spawn(world: &World, position: (f64, f64, f64)) -> SpawnFuture<'_> {
        Box::pin(async move {
            EntityBuilder::of(Self::ID, EntityType::Rabbit)
                .name(TextComponent::text("Neritantan").color_rgb(rgb(0xBD, 0xBD, 0xBD)))
                .apply(|entity| {
                    Box::pin(async move {
                        if let Some(living) = entity.as_living() {
                            living.set_attribute_base(Attribute::MaxHealth, 7.0);
                            living.set_health(7.0);
                        }

                        Neritantan::CATEGORY.apply_ai(entity).await;
                    })
                })
                .build(world, position)
                .await
        })
    }
}
