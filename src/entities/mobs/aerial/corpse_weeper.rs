//! The Corpse-Weeper, an aerial mob of the Abyss.

use pumpkin_plugin_api::World;
use pumpkin_plugin_api::text::TextComponent;
use pumpkin_plugin_api::wit::pumpkin::plugin::attributes::Attribute;
use pumpkin_plugin_api::wit::pumpkin::plugin::entity_types::EntityType;

use crate::entities::entity_builder::{EntityBuilder, SpawnFuture};
use crate::entities::mobs::drops::DropSpec;
use crate::entities::mobs::mob_category::MobCategory;
use crate::layer::Layer;
use crate::utils::rgb;

/// A creature that moves through open air, met in the second layer.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct CorpseWeeper;

impl CorpseWeeper {
    /// The permanent custom-entity identifier shared by spawning and drops.
    pub(crate) const ID: u8 = 17;

    /// This kind's drop table, in wiki order.
    pub(crate) const DROPS: &'static [DropSpec] = &[
        DropSpec::custom("corpse weeper meat raw", 10_000, 1, 2),
        DropSpec::custom("corpse weeper eye", 3_000, 2, 2),
        DropSpec::custom("corpse weeper feather", 9_000, 1, 3),
    ];

    /// The layers this kind may spawn in.
    pub(crate) const LAYERS: &'static [Layer] = &[Layer::Second];

    /// How this kind behaves towards players.
    pub(crate) const CATEGORY: MobCategory = MobCategory::Aerial;

    /// Spawns this kind in `world` at `position`.
    pub(crate) fn spawn(world: &World, position: (f64, f64, f64)) -> SpawnFuture<'_> {
        Box::pin(async move {
            EntityBuilder::of(Self::ID, EntityType::Phantom)
                .name(TextComponent::text("Corpse-Weeper").color_rgb(rgb(0xD1, 0x2B, 0x26)))
                .apply(|entity| {
                    Box::pin(async move {
                        if let Some(living) = entity.as_living() {
                            living.set_attribute_base(Attribute::MaxHealth, 35.0);
                            living.set_health(35.0);
                        }

                        CorpseWeeper::CATEGORY.apply_ai(entity).await;
                    })
                })
                .build(world, position)
                .await
        })
    }
}
