//! The giant hammerbeak, which reaches from the Top of the Abyss down to the Goblets of

use pumpkin_plugin_api::World;
use pumpkin_plugin_api::text::TextComponent;
use pumpkin_plugin_api::wit::pumpkin::plugin::attributes::Attribute;
use pumpkin_plugin_api::wit::pumpkin::plugin::entity_types::EntityType;

use crate::entities::entity_builder::{EntityBuilder, SpawnFuture};
use crate::entities::mobs::drops::DropSpec;
use crate::entities::mobs::mob_category::MobCategory;
use crate::layer::Layer;
use crate::utils::rgb;

/// The larger hammerbeak, and the one that ranges furthest down the Abyss.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct GiantHammerbeak;

impl GiantHammerbeak {
    /// The permanent custom-entity identifier shared by spawning and drops.
    pub(crate) const ID: u8 = 4;

    /// This kind's drop table, in wiki order.
    pub(crate) const DROPS: &'static [DropSpec] = &[
        DropSpec::custom("hammerbeak wing raw", 10_000, 1, 3),
        DropSpec::custom("hammerbeak beak", 6_000, 1, 1),
        DropSpec::custom("hammerbeak feather", 7_000, 1, 3),
        DropSpec::custom("hammerbeak egg", 5_000, 1, 2),
    ];

    /// The layers this kind may spawn in.
    pub(crate) const LAYERS: &'static [Layer] = &[Layer::First, Layer::Second, Layer::Fourth];

    /// How this kind behaves towards players.
    pub(crate) const CATEGORY: MobCategory = MobCategory::Aerial;

    /// Spawns this kind in `world` at `position`.
    pub(crate) fn spawn(world: &World, position: (f64, f64, f64)) -> SpawnFuture<'_> {
        Box::pin(async move {
            EntityBuilder::of(Self::ID, EntityType::Parrot)
                .name(TextComponent::text("Giant Hammerbeak").color_rgb(rgb(0x61, 0x3F, 0x0C)))
                .apply(|entity| {
                    Box::pin(async move {
                        if let Some(living) = entity.as_living() {
                            living.set_attribute_base(Attribute::MaxHealth, 40.0);
                            living.set_health(40.0);
                        }

                        GiantHammerbeak::CATEGORY.apply_ai(entity).await;
                    })
                })
                .build(world, position)
                .await
        })
    }
}
