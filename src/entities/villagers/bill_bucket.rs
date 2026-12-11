//! `BucketBill`, Bucket Trader, a trader of Orth.

use pumpkin_plugin_api::EntityType;
use pumpkin_plugin_api::Villager;
use pumpkin_plugin_api::VillagerProfession;
use pumpkin_plugin_api::World;
use pumpkin_plugin_api::mobs::EntityCastExt;
use pumpkin_plugin_api::text::TextComponent;

use crate::entities::entity_builder::{EntityBuilder, SpawnFuture};
use crate::utils::rgb;

/// `BucketBill`, Bucket Trader.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct BucketBill;

impl BucketBill {
    /// Spawns `BucketBill`, Bucket Trader in `world` at `position`.
    pub(crate) fn entity(world: &World, position: (f64, f64, f64)) -> SpawnFuture<'_> {
        Box::pin(async move {
            EntityBuilder::of(88, EntityType::Villager)
                .name(
                    TextComponent::text("BucketBill, Bucket Trader")
                        .color_rgb(rgb(0x2E, 0x86, 0xC1)),
                )
                .apply(|entity| {
                    Box::pin(async move {
                        if let Some(villager) = entity.cast::<Villager>() {
                            villager.set_profession(VillagerProfession::Fisherman);
                        }
                    })
                })
                .build(world, position)
                .await
        })
    }
}
