//! Alistair, Geomancy Enjoyer, a trader of Orth.

use pumpkin_plugin_api::EntityType;
use pumpkin_plugin_api::Villager;
use pumpkin_plugin_api::VillagerProfession;
use pumpkin_plugin_api::World;
use pumpkin_plugin_api::mobs::EntityCastExt;
use pumpkin_plugin_api::text::TextComponent;

use crate::entities::entity_builder::{EntityBuilder, SpawnFuture};
use crate::utils::rgb;

/// Alistair, Geomancy Enjoyer.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Alistair;

impl Alistair {
    /// Spawns Alistair, Geomancy Enjoyer in `world` at `position`.
    pub(crate) fn entity(world: &World, position: (f64, f64, f64)) -> SpawnFuture<'_> {
        Box::pin(async move {
            EntityBuilder::of(84, EntityType::Villager)
                .name(
                    TextComponent::text("Alistair, Geomancy Enjoyer")
                        .color_rgb(rgb(0x79, 0x55, 0x48)),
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
