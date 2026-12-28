//! The splitjaw, the heaviest flyer in the upper half of the Abyss.

use pumpkin_plugin_api::World;
use pumpkin_plugin_api::text::TextComponent;
use pumpkin_plugin_api::wit::pumpkin::plugin::attributes::Attribute;
use pumpkin_plugin_api::wit::pumpkin::plugin::entity_types::EntityType;

use crate::entities::entity_builder::{EntityBuilder, SpawnFuture};
use crate::entities::mobs::drops::DropSpec;
use crate::entities::mobs::mob_category::MobCategory;
use crate::layer::Layer;
use crate::utils::rgb;

/// A large purple flyer, met from the Top of the Abyss down to the Great Fault.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Splitjaw;

impl Splitjaw {
    /// The permanent custom-entity identifier shared by spawning and drops.
    pub(crate) const ID: u8 = 5;

    /// This kind's drop table, in wiki order.
    pub(crate) const DROPS: &'static [DropSpec] = &[
        DropSpec::custom("splitjaw scales", 7_000, 1, 3),
        DropSpec::custom("splitjaw gunk", 7_000, 2, 2),
        DropSpec::vanilla("diamond", 1_000, 1, 1),
        DropSpec::vanilla("gold_ingot", 1_500, 1, 1),
        DropSpec::vanilla("emerald", 1_000, 1, 1),
    ];

    /// The layers this kind may spawn in.
    pub(crate) const LAYERS: &'static [Layer] = &[Layer::First, Layer::Second, Layer::Third];

    /// How this kind behaves towards players.
    pub(crate) const CATEGORY: MobCategory = MobCategory::Aerial;

    /// Spawns this kind in `world` at `position`.
    pub(crate) fn spawn(world: &World, position: (f64, f64, f64)) -> SpawnFuture<'_> {
        Box::pin(async move {
            EntityBuilder::of(Self::ID, EntityType::Parrot)
                .name(TextComponent::text("Splitjaw").color_rgb(rgb(0x9A, 0x1C, 0xAD)))
                .apply(|entity| {
                    Box::pin(async move {
                        if let Some(living) = entity.as_living() {
                            living.set_attribute_base(Attribute::MaxHealth, 90.0);
                            living.set_health(90.0);
                        }

                        Splitjaw::CATEGORY.apply_ai(entity).await;
                    })
                })
                .build(world, position)
                .await
        })
    }
}
