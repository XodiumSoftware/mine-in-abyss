//! The Chikyuoebi, a hostile mob of the Abyss.

use pumpkin_plugin_api::World;
use pumpkin_plugin_api::text::TextComponent;
use pumpkin_plugin_api::wit::pumpkin::plugin::attributes::Attribute;
use pumpkin_plugin_api::wit::pumpkin::plugin::entity_types::EntityType;

use crate::entities::entity_builder::{EntityBuilder, SpawnFuture};
use crate::entities::mobs::drops::DropSpec;
use crate::entities::mobs::mob_category::MobCategory;
use crate::layer::Layer;
use crate::utils::rgb;

/// A creature that attacks players on sight, met in the fifth layer.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Chikyuoebi;

impl Chikyuoebi {
    /// The permanent custom-entity identifier shared by spawning and drops.
    pub(crate) const ID: u8 = 53;

    /// The independent drops this kind can produce.
    pub(crate) const DROPS: &'static [DropSpec] = &[
        DropSpec::custom("chikyuoebi raw", 6_000, 1, 2),
        DropSpec::vanilla("soul_sand", 6_000, 2, 4),
        DropSpec::vanilla("diamond", 5_000, 1, 1),
    ];

    /// The layers this kind may spawn in.
    pub(crate) const LAYERS: &'static [Layer] = &[Layer::Fifth];

    /// How this kind behaves towards players.
    pub(crate) const CATEGORY: MobCategory = MobCategory::Hostile;

    /// Spawns this kind in `world` at `position`.
    pub(crate) fn spawn(world: &World, position: (f64, f64, f64)) -> SpawnFuture<'_> {
        Box::pin(async move {
            EntityBuilder::of(Self::ID, EntityType::Spider)
                .name(TextComponent::text("Chikyuoebi").color_rgb(rgb(0x64, 0x99, 0x84)))
                .apply(|entity| {
                    Box::pin(async move {
                        if let Some(living) = entity.as_living() {
                            living.set_attribute_base(Attribute::MaxHealth, 85.0);
                            living.set_health(85.0);
                        }

                        Chikyuoebi::CATEGORY.apply_ai(entity).await;
                    })
                })
                .build(world, position)
                .await
        })
    }
}
