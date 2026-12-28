//! The woodcrier, a hostile flyer of the upper strata.

use pumpkin_plugin_api::World;
use pumpkin_plugin_api::text::TextComponent;
use pumpkin_plugin_api::wit::pumpkin::plugin::attributes::Attribute;
use pumpkin_plugin_api::wit::pumpkin::plugin::entity_types::EntityType;

use crate::entities::entity_builder::{EntityBuilder, SpawnFuture};
use crate::entities::mobs::drops::DropSpec;
use crate::entities::mobs::mob_category::MobCategory;
use crate::layer::Layer;
use crate::utils::rgb;

/// A purple flyer that attacks players, unlike the splitjaw it resembles.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Woodcrier;

impl Woodcrier {
    /// The permanent custom-entity identifier shared by spawning and drops.
    pub(crate) const ID: u8 = 6;

    /// The independent drops this kind can produce.
    pub(crate) const DROPS: &'static [DropSpec] = &[
        DropSpec::custom("woodcrier horn", 6_000, 1, 2),
        DropSpec::vanilla("brown_wool", 6_000, 1, 3),
    ];

    /// The layers this kind may spawn in.
    pub(crate) const LAYERS: &'static [Layer] = &[Layer::First, Layer::Second];

    /// How this kind behaves towards players.
    pub(crate) const CATEGORY: MobCategory = MobCategory::Hostile;

    /// Spawns this kind in `world` at `position`.
    pub(crate) fn spawn(world: &World, position: (f64, f64, f64)) -> SpawnFuture<'_> {
        Box::pin(async move {
            EntityBuilder::of(Self::ID, EntityType::Parrot)
                .name(TextComponent::text("Woodcrier").color_rgb(rgb(0x9A, 0x1C, 0xAD)))
                .apply(|entity| {
                    Box::pin(async move {
                        if let Some(living) = entity.as_living() {
                            living.set_attribute_base(Attribute::MaxHealth, 30.0);
                            living.set_health(30.0);
                        }

                        Woodcrier::CATEGORY.apply_ai(entity).await;
                    })
                })
                .build(world, position)
                .await
        })
    }
}
