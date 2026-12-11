//! Gael, Glass Master, a trader of Orth.

use pumpkin_plugin_api::EntityType;
use pumpkin_plugin_api::Villager;
use pumpkin_plugin_api::VillagerProfession;
use pumpkin_plugin_api::World;
use pumpkin_plugin_api::mobs::EntityCastExt;
use pumpkin_plugin_api::text::TextComponent;

use crate::entities::entity_builder::{EntityBuilder, SpawnFuture};
use crate::utils::rgb;

/// Gael, Glass Master.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Gael;

impl Gael {
    /// Spawns Gael, Glass Master in `world` at `position`.
    pub(crate) fn entity(world: &World, position: (f64, f64, f64)) -> SpawnFuture<'_> {
        Box::pin(async move {
            EntityBuilder::of(72, EntityType::Villager)
                .name(TextComponent::text("Gael, Glass Master").color_rgb(rgb(0xA8, 0xD8, 0xE8)))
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
