//! The Hisoishi, a docile mob of the Abyss.

use pumpkin_plugin_api::World;
use pumpkin_plugin_api::text::TextComponent;
use pumpkin_plugin_api::wit::pumpkin::plugin::attributes::Attribute;
use pumpkin_plugin_api::wit::pumpkin::plugin::entity_types::EntityType;

use crate::entities::entity_builder::{EntityBuilder, SpawnFuture};
use crate::entities::mobs::drops::DropSpec;
use crate::entities::mobs::mob_category::MobCategory;
use crate::layer::Layer;
use crate::utils::rgb;

/// A peaceful creature that only fights when provoked, met in the second layer and the third layer.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Hisoishi;

impl Hisoishi {
    /// The permanent custom-entity identifier shared by spawning and drops.
    pub(crate) const ID: u8 = 21;

    /// This kind's drop table, in wiki order.
    pub(crate) const DROPS: &'static [DropSpec] = &[
        DropSpec::custom("hisoishi claw", 8_000, 1, 3),
        DropSpec::custom("hisoishi shell", 2_000, 1, 1),
    ];

    /// The layers this kind may spawn in.
    pub(crate) const LAYERS: &'static [Layer] = &[Layer::Second, Layer::Third];

    /// How this kind behaves towards players.
    pub(crate) const CATEGORY: MobCategory = MobCategory::Docile;

    /// Spawns this kind in `world` at `position`.
    pub(crate) fn spawn(world: &World, position: (f64, f64, f64)) -> SpawnFuture<'_> {
        Box::pin(async move {
            EntityBuilder::of(Self::ID, EntityType::Endermite)
                .name(TextComponent::text("Hisoishi").color_rgb(rgb(0x30, 0x3E, 0x77)))
                .apply(|entity| {
                    Box::pin(async move {
                        if let Some(living) = entity.as_living() {
                            living.set_attribute_base(Attribute::MaxHealth, 25.0);
                            living.set_health(25.0);
                        }

                        Hisoishi::CATEGORY.apply_ai(entity).await;
                    })
                })
                .build(world, position)
                .await
        })
    }
}
