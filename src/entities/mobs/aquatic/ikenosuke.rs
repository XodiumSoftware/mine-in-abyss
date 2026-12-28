//! The Ikenosuke, an aquatic mob of the Abyss.

use pumpkin_plugin_api::World;
use pumpkin_plugin_api::text::TextComponent;
use pumpkin_plugin_api::wit::pumpkin::plugin::attributes::Attribute;
use pumpkin_plugin_api::wit::pumpkin::plugin::entity_types::EntityType;

use crate::entities::entity_builder::{EntityBuilder, SpawnFuture};
use crate::entities::mobs::drops::DropSpec;
use crate::entities::mobs::mob_category::MobCategory;
use crate::layer::Layer;
use crate::utils::rgb;

/// A creature that lives in water, met in the second layer and the third layer and the fourth layer.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Ikenosuke;

impl Ikenosuke {
    /// The permanent custom-entity identifier shared by spawning and drops.
    pub(crate) const ID: u8 = 28;

    /// This kind's drop table, in wiki order.
    pub(crate) const DROPS: &'static [DropSpec] = &[DropSpec::custom("ikenosuke raw", 6_000, 1, 2)];

    /// The layers this kind may spawn in.
    pub(crate) const LAYERS: &'static [Layer] = &[Layer::Second, Layer::Third, Layer::Fourth];

    /// How this kind behaves towards players.
    pub(crate) const CATEGORY: MobCategory = MobCategory::Aquatic;

    /// Spawns this kind in `world` at `position`.
    pub(crate) fn spawn(world: &World, position: (f64, f64, f64)) -> SpawnFuture<'_> {
        Box::pin(async move {
            EntityBuilder::of(Self::ID, EntityType::TropicalFish)
                .name(TextComponent::text("Ikenosuke").color_rgb(rgb(0x9F, 0xF3, 0xF3)))
                .apply(|entity| {
                    Box::pin(async move {
                        if let Some(living) = entity.as_living() {
                            living.set_attribute_base(Attribute::MaxHealth, 12.0);
                            living.set_health(12.0);
                        }

                        Ikenosuke::CATEGORY.apply_ai(entity).await;
                    })
                })
                .build(world, position)
                .await
        })
    }
}
