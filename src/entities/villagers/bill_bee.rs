//! `BeeBill`, Bee Keeper, a trader of Orth.

use pumpkin_plugin_api::EntityType;
use pumpkin_plugin_api::Villager;
use pumpkin_plugin_api::VillagerProfession;
use pumpkin_plugin_api::World;
use pumpkin_plugin_api::mobs::EntityCastExt;
use pumpkin_plugin_api::text::TextComponent;

use crate::entities::entity_builder::{EntityBuilder, SpawnFuture};
use crate::utils::rgb;

/// `BeeBill`, Bee Keeper.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct BeeBill;

impl BeeBill {
    /// Spawns `BeeBill`, Bee Keeper in `world` at `position`.
    pub(crate) fn entity(world: &World, position: (f64, f64, f64)) -> SpawnFuture<'_> {
        Box::pin(async move {
            EntityBuilder::of(101, EntityType::Villager)
                .name(TextComponent::text("BeeBill, Bee Keeper").color_rgb(rgb(0xE8, 0xB9, 0x23)))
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
