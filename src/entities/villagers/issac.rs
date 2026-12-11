//! Issac, the Intricate Glazer, a trader of Orth.

use pumpkin_plugin_api::EntityType;
use pumpkin_plugin_api::Villager;
use pumpkin_plugin_api::VillagerProfession;
use pumpkin_plugin_api::World;
use pumpkin_plugin_api::mobs::EntityCastExt;
use pumpkin_plugin_api::text::TextComponent;

use crate::entities::entity_builder::{EntityBuilder, SpawnFuture};
use crate::utils::rgb;

/// Issac, the Intricate Glazer.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Issac;

impl Issac {
    /// Spawns Issac, the Intricate Glazer in `world` at `position`.
    pub(crate) fn entity(world: &World, position: (f64, f64, f64)) -> SpawnFuture<'_> {
        Box::pin(async move {
            EntityBuilder::of(100, EntityType::Villager)
                .name(
                    TextComponent::text("Issac, the Intricate Glazer")
                        .color_rgb(rgb(0xE5, 0x73, 0x73)),
                )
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
