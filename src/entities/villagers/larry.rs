//! Larry, Sculk Lord, a trader of Orth.

use pumpkin_plugin_api::EntityType;
use pumpkin_plugin_api::Villager;
use pumpkin_plugin_api::VillagerProfession;
use pumpkin_plugin_api::World;
use pumpkin_plugin_api::mobs::EntityCastExt;
use pumpkin_plugin_api::text::TextComponent;

use crate::entities::entity_builder::{EntityBuilder, SpawnFuture};
use crate::utils::rgb;

/// Larry, Sculk Lord.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Larry;

impl Larry {
    /// Spawns Larry, Sculk Lord in `world` at `position`.
    pub(crate) fn entity(world: &World, position: (f64, f64, f64)) -> SpawnFuture<'_> {
        Box::pin(async move {
            EntityBuilder::of(76, EntityType::Villager)
                .name(TextComponent::text("Larry, Sculk Lord").color_rgb(rgb(0x1C, 0x5B, 0x5B)))
                .apply(|entity| {
                    Box::pin(async move {
                        if let Some(villager) = entity.cast::<Villager>() {
                            villager.set_profession(VillagerProfession::Mason);
                        }
                    })
                })
                .build(world, position)
                .await
        })
    }
}
