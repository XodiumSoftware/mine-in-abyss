//! Benner, Also Lord of Currency, a trader of Orth.

use pumpkin_plugin_api::EntityType;
use pumpkin_plugin_api::Villager;
use pumpkin_plugin_api::VillagerProfession;
use pumpkin_plugin_api::World;
use pumpkin_plugin_api::mobs::EntityCastExt;
use pumpkin_plugin_api::text::TextComponent;

use crate::entities::entity_builder::{EntityBuilder, SpawnFuture};
use crate::utils::rgb;

/// Benner, Also Lord of Currency.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Benner;

impl Benner {
    /// Spawns Benner, Also Lord of Currency in `world` at `position`.
    pub(crate) fn entity(world: &World, position: (f64, f64, f64)) -> SpawnFuture<'_> {
        Box::pin(async move {
            EntityBuilder::of(67, EntityType::Villager)
                .name(
                    TextComponent::text("Benner, Also Lord of Currency")
                        .color_rgb(rgb(0xF0, 0xC4, 0x38)),
                )
                .apply(|entity| {
                    Box::pin(async move {
                        if let Some(villager) = entity.cast::<Villager>() {
                            villager.set_profession(VillagerProfession::Librarian);
                        }
                    })
                })
                .build(world, position)
                .await
        })
    }
}
