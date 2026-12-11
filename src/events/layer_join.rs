//! Handles a player joining a layer world.
//!
//! This is also where a layer transition finishes: [`LayerLeave`](super::layer_leave) leaves
//! the player latched after teleporting them, and this handler releases that latch once
//! they are really in the new world.

use pumpkin_plugin_api::Context;
use pumpkin_plugin_api::Server;
use pumpkin_plugin_api::common::RgbColor;
use pumpkin_plugin_api::events::{EventHandler, EventRef, PlayerChangedWorldEvent};
use pumpkin_plugin_api::text::TextComponent;
use pumpkin_plugin_api::wit::pumpkin::plugin::sounds::{Sound, SoundCategory};

use crate::events::event::Event;
use crate::layer::Layer;
use crate::utils::{end_transition, ordinal, rgb};

/// Handles a player joining a layer's world.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct LayerJoin;

impl Event for LayerJoin {
    async fn register(context: &Context) {
        context.register_event_handler::<PlayerChangedWorldEvent, _>(
            LayerJoin,
            Self::PRIORITY,
            Self::BLOCKING,
        );
    }
}

impl EventHandler<PlayerChangedWorldEvent> for LayerJoin {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerChangedWorldEvent>) {
        let Ok(data) = event.get() else {
            return;
        };

        let world_name = data.to_world.get_name();
        if let Some(layer) = crate::layer_for_world(&world_name) {
            let subtitle = format!("Entered the {} layer", ordinal(layer.number()));
            let subtitle_colors: [RgbColor; 2] = [rgb(0xFF, 0xA7, 0x51), rgb(0xFF, 0xE2, 0x59)];

            data.player.show_title(
                TextComponent::text(layer.name())
                    .gradient(&layer.color())
                    .bold(true),
            );
            data.player
                .show_subtitle(TextComponent::text(&subtitle).gradient(&subtitle_colors));
            data.player.send_title_animation(20, 100, 30);
            data.player.play_sound(
                Sound::UiToastChallengeComplete,
                SoundCategory::Master,
                1.0,
                1.0,
            );
        }

        end_transition(&data.player);

        if world_name == Layer::Orth.world() {
            super::curse::cure(&data.player).await;
        }
    }
}
