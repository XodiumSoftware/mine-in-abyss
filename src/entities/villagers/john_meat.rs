//! `MeatJohn`, Meat Slinger, a trader of Orth.

use pumpkin_plugin_api::EntityType;
use pumpkin_plugin_api::Villager;
use pumpkin_plugin_api::VillagerProfession;
use pumpkin_plugin_api::World;
use pumpkin_plugin_api::mobs::EntityCastExt;
use pumpkin_plugin_api::text::TextComponent;

use crate::entities::entity_builder::{EntityBuilder, SpawnFuture};
use crate::utils::rgb;

/// `MeatJohn`, Meat Slinger.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct MeatJohn;

impl MeatJohn {
    /// Spawns `MeatJohn`, Meat Slinger in `world` at `position`.
    pub(crate) fn entity(world: &World, position: (f64, f64, f64)) -> SpawnFuture<'_> {
        Box::pin(async move {
            EntityBuilder::of(86, EntityType::Villager)
                .name(TextComponent::text("John, Meat Slinger").color_rgb(rgb(0xB2, 0x22, 0x22)))
                .apply(|entity| {
                    Box::pin(async move {
                        if let Some(villager) = entity.cast::<Villager>() {
                            villager.set_profession(VillagerProfession::Butcher);
                        }
                    })
                })
                .build(world, position)
                .await
        })
    }
}
