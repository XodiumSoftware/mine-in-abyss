//! Makes docile custom mobs retaliate against a living attacker.

use pumpkin_plugin_api::events::{EntityDamageByEntityEvent, EventHandler, EventRef};
use pumpkin_plugin_api::{Context, Server};

use crate::entities::mobs::mob_category::MobCategory;
use crate::events::event::Event;
use crate::utils::identity::{ENTITY_KEY, id_of};

/// Sets a docile custom mob's target to whatever provoked it.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct EntityDamage;

impl Event for EntityDamage {
    async fn register(context: &Context) {
        context.register_event_handler::<EntityDamageByEntityEvent, _>(
            EntityDamage,
            Self::PRIORITY,
            Self::BLOCKING,
        );
    }
}

impl EventHandler<EntityDamageByEntityEvent> for EntityDamage {
    async fn handle(&self, _server: Server, event: EventRef<'_, EntityDamageByEntityEvent>) {
        let Ok(data) = event.get() else {
            return;
        };
        if data.cancelled || data.damage.is_nan() || data.damage <= 0.0 {
            return;
        }

        let Some(entity) = data.target_world.get_entity_by_id(data.entity_id) else {
            return;
        };
        let Some(id) = id_of(&entity, ENTITY_KEY).await else {
            return;
        };
        let Some(kind) = crate::mob_kinds().into_iter().find(|kind| kind.id == id) else {
            return;
        };
        if kind.category != MobCategory::Docile {
            return;
        }

        let attacker = match data.shooter_uuid {
            Some(uuid) => data.target_world.get_entity_by_uuid(uuid),
            None => data.target_world.get_entity_by_id(data.damager_id),
        };
        let Some(attacker) = attacker else {
            return;
        };
        if attacker.get_id() == entity.get_id()
            || !attacker.is_living()
            || !attacker.is_valid()
            || attacker.is_dead()
        {
            return;
        }

        if let Some(mob) = entity.as_mob() {
            mob.set_target(Some(attacker));
        }
    }
}
