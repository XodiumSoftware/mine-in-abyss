//! The Hashofu, an aerial mob of the Abyss.

use pumpkin_plugin_api::World;
use pumpkin_plugin_api::text::TextComponent;
use pumpkin_plugin_api::wit::pumpkin::plugin::attributes::Attribute;
use pumpkin_plugin_api::wit::pumpkin::plugin::entity_types::EntityType;

use crate::entities::entity_builder::{EntityBuilder, SpawnFuture};
use crate::entities::mobs::drops::DropSpec;
use crate::entities::mobs::mob_category::MobCategory;
use crate::layer::Layer;
use crate::utils::rgb;

/// A creature that moves through open air, met in the fourth layer and the fifth layer.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Hashofu;

impl Hashofu {
    /// The permanent custom-entity identifier shared by spawning and drops.
    pub(crate) const ID: u8 = 38;

    /// This kind's drop table, in wiki order.
    pub(crate) const DROPS: &'static [DropSpec] = &[
        DropSpec::custom("hashofu tail raw", 8_000, 1, 1),
        DropSpec::custom("hashofu eye", 6_500, 2, 2),
        DropSpec::custom("hashofu body", 10_000, 1, 3),
    ];

    /// The layers this kind may spawn in.
    pub(crate) const LAYERS: &'static [Layer] = &[Layer::Fourth, Layer::Fifth];

    /// How this kind behaves towards players.
    pub(crate) const CATEGORY: MobCategory = MobCategory::Aerial;

    /// Spawns this kind in `world` at `position`.
    pub(crate) fn spawn(world: &World, position: (f64, f64, f64)) -> SpawnFuture<'_> {
        Box::pin(async move {
            EntityBuilder::of(Self::ID, EntityType::Bat)
                .name(TextComponent::text("Hashofu").color_rgb(rgb(0x45, 0x45, 0x45)))
                .apply(|entity| {
                    Box::pin(async move {
                        if let Some(living) = entity.as_living() {
                            living.set_attribute_base(Attribute::MaxHealth, 20.0);
                            living.set_health(20.0);
                        }

                        Hashofu::CATEGORY.apply_ai(entity).await;
                    })
                })
                .build(world, position)
                .await
        })
    }
}
