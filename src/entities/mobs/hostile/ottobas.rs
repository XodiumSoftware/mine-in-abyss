//! The Ottobas, a hostile mob of the Abyss.

use pumpkin_plugin_api::World;
use pumpkin_plugin_api::text::TextComponent;
use pumpkin_plugin_api::wit::pumpkin::plugin::attributes::Attribute;
use pumpkin_plugin_api::wit::pumpkin::plugin::entity_types::EntityType;

use crate::entities::entity_builder::{EntityBuilder, SpawnFuture};
use crate::entities::mobs::drops::DropSpec;
use crate::entities::mobs::mob_category::MobCategory;
use crate::layer::Layer;
use crate::utils::rgb;

/// A creature that attacks players on sight, met in the second layer.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Ottobas;

impl Ottobas {
    /// The permanent custom-entity identifier shared by spawning and drops.
    pub(crate) const ID: u8 = 19;

    /// The independent drops this kind can produce.
    pub(crate) const DROPS: &'static [DropSpec] =
        &[DropSpec::custom("ottobas meat raw", 10_000, 4, 15)];

    /// The layers this kind may spawn in.
    pub(crate) const LAYERS: &'static [Layer] = &[Layer::Second];

    /// How this kind behaves towards players.
    pub(crate) const CATEGORY: MobCategory = MobCategory::Hostile;

    /// Spawns this kind in `world` at `position`.
    pub(crate) fn spawn(world: &World, position: (f64, f64, f64)) -> SpawnFuture<'_> {
        Box::pin(async move {
            EntityBuilder::of(Self::ID, EntityType::Ravager)
                .name(TextComponent::text("Ottobas").color_rgb(rgb(0xD8, 0xD8, 0xD8)))
                .apply(|entity| {
                    Box::pin(async move {
                        if let Some(living) = entity.as_living() {
                            living.set_attribute_base(Attribute::MaxHealth, 90.0);
                            living.set_health(90.0);
                        }

                        Ottobas::CATEGORY.apply_ai(entity).await;
                    })
                })
                .build(world, position)
                .await
        })
    }
}
