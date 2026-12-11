//! Tags, Weaponsmith, a trader of Orth.

use pumpkin_plugin_api::EntityType;
use pumpkin_plugin_api::Villager;
use pumpkin_plugin_api::VillagerProfession;
use pumpkin_plugin_api::World;
use pumpkin_plugin_api::mobs::EntityCastExt;
use pumpkin_plugin_api::text::TextComponent;

use crate::entities::entity_builder::{EntityBuilder, SpawnFuture};
use crate::utils::rgb;

/// Tags, Weaponsmith.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Tags;

impl Tags {
    /// Spawns Tags, Weaponsmith in `world` at `position`.
    pub(crate) fn entity(world: &World, position: (f64, f64, f64)) -> SpawnFuture<'_> {
        Box::pin(async move {
            EntityBuilder::of(94, EntityType::Villager)
                .name(TextComponent::text("Tags, Weaponsmith").color_rgb(rgb(0xE6, 0x7E, 0x22)))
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
