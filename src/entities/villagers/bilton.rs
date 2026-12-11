//! Bilton, Protector, a trader of Orth.

use pumpkin_plugin_api::EntityType;
use pumpkin_plugin_api::Villager;
use pumpkin_plugin_api::VillagerProfession;
use pumpkin_plugin_api::World;
use pumpkin_plugin_api::mobs::EntityCastExt;
use pumpkin_plugin_api::text::TextComponent;

use crate::entities::entity_builder::{EntityBuilder, SpawnFuture};
use crate::utils::rgb;

/// Bilton, Protector.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Bilton;

impl Bilton {
    /// Spawns Bilton, Protector in `world` at `position`.
    pub(crate) fn entity(world: &World, position: (f64, f64, f64)) -> SpawnFuture<'_> {
        Box::pin(async move {
            EntityBuilder::of(90, EntityType::Villager)
                .name(TextComponent::text("Bilton, Protector").color_rgb(rgb(0x3F, 0x51, 0xB5)))
                .apply(|entity| {
                    Box::pin(async move {
                        if let Some(villager) = entity.cast::<Villager>() {
                            villager.set_profession(VillagerProfession::Armorer);
                        }
                    })
                })
                .build(world, position)
                .await
        })
    }
}
