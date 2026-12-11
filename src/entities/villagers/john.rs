//! John, Wheat Dealer, a trader of Orth.

use pumpkin_plugin_api::EntityType;
use pumpkin_plugin_api::Villager;
use pumpkin_plugin_api::VillagerProfession;
use pumpkin_plugin_api::World;
use pumpkin_plugin_api::mobs::EntityCastExt;
use pumpkin_plugin_api::text::TextComponent;

use crate::entities::entity_builder::{EntityBuilder, SpawnFuture};
use crate::utils::rgb;

/// John, Wheat Dealer.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct John;

impl John {
    /// Spawns John, Wheat Dealer in `world` at `position`.
    pub(crate) fn entity(world: &World, position: (f64, f64, f64)) -> SpawnFuture<'_> {
        Box::pin(async move {
            EntityBuilder::of(69, EntityType::Villager)
                .name(TextComponent::text("John, Wheat Dealer").color_rgb(rgb(0xD4, 0xA5, 0x17)))
                .apply(|entity| {
                    Box::pin(async move {
                        if let Some(villager) = entity.cast::<Villager>() {
                            villager.set_profession(VillagerProfession::Farmer);
                        }
                    })
                })
                .build(world, position)
                .await
        })
    }
}
