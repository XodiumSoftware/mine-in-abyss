//! The Spikewalker, a docile mob of the Abyss.

use pumpkin_plugin_api::World;
use pumpkin_plugin_api::text::TextComponent;
use pumpkin_plugin_api::wit::pumpkin::plugin::attributes::Attribute;
use pumpkin_plugin_api::wit::pumpkin::plugin::entity_types::EntityType;

use crate::entities::entity_builder::{EntityBuilder, SpawnFuture};
use crate::entities::mobs::drops::DropSpec;
use crate::entities::mobs::mob_category::MobCategory;
use crate::layer::Layer;
use crate::utils::rgb;

/// A peaceful creature that only fights when provoked, met in the fifth layer.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Spikewalker;

impl Spikewalker {
    /// The permanent custom-entity identifier shared by spawning and drops.
    pub(crate) const ID: u8 = 50;

    /// This kind's drop table, in wiki order.
    pub(crate) const DROPS: &'static [DropSpec] = &[
        DropSpec::custom("spikewalker spike", 8_000, 1, 3),
        DropSpec::custom("spikewalker meat", 6_000, 1, 2),
    ];

    /// The layers this kind may spawn in.
    pub(crate) const LAYERS: &'static [Layer] = &[Layer::Fifth];

    /// How this kind behaves towards players.
    pub(crate) const CATEGORY: MobCategory = MobCategory::Docile;

    /// Spawns this kind in `world` at `position`.
    pub(crate) fn spawn(world: &World, position: (f64, f64, f64)) -> SpawnFuture<'_> {
        Box::pin(async move {
            EntityBuilder::of(Self::ID, EntityType::Silverfish)
                .name(TextComponent::text("Spikewalker").color_rgb(rgb(0x75, 0x52, 0x37)))
                .apply(|entity| {
                    Box::pin(async move {
                        if let Some(living) = entity.as_living() {
                            living.set_attribute_base(Attribute::MaxHealth, 40.0);
                            living.set_health(40.0);
                        }

                        Spikewalker::CATEGORY.apply_ai(entity).await;
                    })
                })
                .build(world, position)
                .await
        })
    }
}
