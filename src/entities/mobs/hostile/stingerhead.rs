//! The Stingerhead, a hostile mob of the Abyss.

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
pub(crate) struct Stingerhead;

impl Stingerhead {
    /// The permanent custom-entity identifier shared by spawning and drops.
    pub(crate) const ID: u8 = 55;

    /// The independent drops this kind can produce.
    pub(crate) const DROPS: &'static [DropSpec] = &[
        DropSpec::custom("stingerhead scale", 10_000, 1, 2),
        DropSpec::custom("stingerhead flesh", 10_000, 1, 2),
        DropSpec::custom("stingerhead eye", 4_000, 1, 2),
    ];

    /// The layers this kind may spawn in.
    pub(crate) const LAYERS: &'static [Layer] = &[Layer::Fifth];

    /// How this kind behaves towards players.
    pub(crate) const CATEGORY: MobCategory = MobCategory::Hostile;

    /// Spawns this kind in `world` at `position`.
    pub(crate) fn spawn(world: &World, position: (f64, f64, f64)) -> SpawnFuture<'_> {
        Box::pin(async move {
            EntityBuilder::of(Self::ID, EntityType::Phantom)
                .name(TextComponent::text("Stingerhead").color_rgb(rgb(0x9C, 0x0F, 0x2C)))
                .apply(|entity| {
                    Box::pin(async move {
                        if let Some(living) = entity.as_living() {
                            living.set_attribute_base(Attribute::MaxHealth, 260.0);
                            living.set_health(260.0);
                        }

                        Stingerhead::CATEGORY.apply_ai(entity).await;
                    })
                })
                .build(world, position)
                .await
        })
    }
}
