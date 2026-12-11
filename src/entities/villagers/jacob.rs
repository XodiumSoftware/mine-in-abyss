//! Jacob, Archer, a trader of Orth.

use pumpkin_plugin_api::EntityType;
use pumpkin_plugin_api::Villager;
use pumpkin_plugin_api::VillagerProfession;
use pumpkin_plugin_api::World;
use pumpkin_plugin_api::mobs::EntityCastExt;
use pumpkin_plugin_api::text::TextComponent;

use crate::entities::entity_builder::{EntityBuilder, SpawnFuture};
use crate::utils::rgb;

/// Jacob, Archer.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Jacob;

impl Jacob {
    /// Spawns Jacob, Archer in `world` at `position`.
    pub(crate) fn entity(world: &World, position: (f64, f64, f64)) -> SpawnFuture<'_> {
        Box::pin(async move {
            EntityBuilder::of(95, EntityType::Villager)
                .name(TextComponent::text("Jacob, Archer").color_rgb(rgb(0x2E, 0x8B, 0x57)))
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
