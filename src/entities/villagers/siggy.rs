//! Siggy, Strider, a trader of Orth.

use pumpkin_plugin_api::EntityType;
use pumpkin_plugin_api::Villager;
use pumpkin_plugin_api::VillagerProfession;
use pumpkin_plugin_api::World;
use pumpkin_plugin_api::mobs::EntityCastExt;
use pumpkin_plugin_api::text::TextComponent;

use crate::entities::entity_builder::{EntityBuilder, SpawnFuture};
use crate::utils::rgb;

/// Siggy, Strider.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Siggy;

impl Siggy {
    /// Spawns Siggy, Strider in `world` at `position`.
    pub(crate) fn entity(world: &World, position: (f64, f64, f64)) -> SpawnFuture<'_> {
        Box::pin(async move {
            EntityBuilder::of(92, EntityType::Villager)
                .name(TextComponent::text("Siggy, Strider").color_rgb(rgb(0x26, 0xA6, 0x9A)))
                .apply(|entity| {
                    Box::pin(async move {
                        if let Some(villager) = entity.cast::<Villager>() {
                            villager.set_profession(VillagerProfession::Weaponsmith);
                        }
                    })
                })
                .build(world, position)
                .await
        })
    }
}
