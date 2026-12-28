//! Drops the wiki's items when a marked Abyss creature dies.
//!
//! The tables are additive: `EntityDeathEvent` carries no editable loot list, and the host's
//! vanilla death-loot path does not emit `EntityDropItemEvent` for each stack.
//!
//! # Follow-up: editable death-drop tables
//!
//! When Pumpkin exposes editable entity-death drops or supported vanilla-loot cancellation,
//! suppress the base mob's vanilla loot so these complete wiki tables become the only drops.
//! Until then, do not approximate replacement through position-based `ItemSpawnEvent` deletion:
//! that event cannot identify the dying entity and could remove unrelated drops.

use pumpkin_plugin_api::events::{EntityDeathEvent, EventHandler, EventRef};
use pumpkin_plugin_api::item::ItemStackExt;
use pumpkin_plugin_api::wit::pumpkin::plugin::item_stack::ItemStack;
use pumpkin_plugin_api::{Context, Server};

use crate::entities::mobs::drops::{DropItem, plan_drops};
use crate::entities::mobs::target_players;
use crate::events::event::Event;
use crate::items::catalogue;
use crate::utils::identity::{ENTITY_KEY, id_of};

/// Produces the configured drops of a marked creature.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct EntityDeath;

impl Event for EntityDeath {
    async fn register(context: &Context) {
        context.register_event_handler::<EntityDeathEvent, _>(
            EntityDeath,
            Self::PRIORITY,
            Self::BLOCKING,
        );
    }
}

impl EventHandler<EntityDeathEvent> for EntityDeath {
    async fn handle(&self, server: Server, event: EventRef<'_, EntityDeathEvent>) {
        let Ok(data) = event.get() else {
            return;
        };
        target_players::untrack(data.entity_id);

        for world in server.get_all_worlds() {
            let Some(entity) = world.get_entity_by_id(data.entity_id) else {
                continue;
            };

            let Some(id) = id_of(&entity, ENTITY_KEY).await else {
                return;
            };
            let Some(kind) = crate::mob_kinds().into_iter().find(|kind| kind.id == id) else {
                return;
            };

            let position = entity.get_position();
            let uuid = entity.get_uuid();
            let planned = plan_drops(kind.drops, uuid.high ^ uuid.low);
            let mut stacks = Vec::with_capacity(planned.len());

            for planned_drop in planned {
                let stack = match planned_drop.item {
                    DropItem::Custom(name) => {
                        let Some(stack) = catalogue::stack(name).await else {
                            tracing::error!(
                                "Custom drop item '{name}' is missing from the catalogue"
                            );
                            continue;
                        };
                        stack.set_count(planned_drop.count).await;
                        stack
                    }
                    DropItem::Vanilla(registry_key) => {
                        ItemStack::of(registry_key, planned_drop.count)
                    }
                };
                stacks.push(stack);
            }

            for stack in stacks {
                world.drop_item_naturally(position, stack).await;
            }
            return;
        }
    }
}
