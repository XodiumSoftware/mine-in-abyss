//! The Curse of the Abyss.
//!
//! Ascending inflicts symptoms based on the destination layer's depth: no added strain when
//! returning to the surface, up to death when climbing from the Final Maelstrom into the Capital
//! of the Unreturned.
//!
//! The curse is **cumulative**: each ascent adds strain rather than replacing the
//! previous symptoms, so climbing back up from several layers is worse than climbing
//! up one. The strain is stored on the player as persistent data, so it survives a
//! relog, and only reaching the surface — or dying — clears it.

use pumpkin_plugin_api::persistent_data::PersistentDataHolder;
use pumpkin_plugin_api::player::Player;
use pumpkin_plugin_api::wit::pumpkin::plugin::status_effect::{
    StatusEffectInstance, StatusEffectType,
};

use crate::PLUGIN_ID;
use crate::layer::Layer;

/// Namespace key under which a player's accumulated curse strain is stored.
const STRAIN_KEY: &str = "curse";

/// Highest strain a player can carry.
///
/// The fatal tier starts at 6, and [`apply`] saturates at this value. A larger
/// [`Layer::curse`] value therefore has no additional effect and needs no extra [`inflict`] arm.
const MAX_STRAIN: u8 = 6;

/// Builds a status effect instance, showing particles and icon by default.
fn effect(kind: StatusEffectType, seconds: u32, amplifier: u8) -> StatusEffectInstance {
    StatusEffectInstance {
        effect_type: kind,
        duration: seconds * 20,
        amplifier,
        ambient: false,
        show_particles: true,
        show_icon: true,
    }
}

/// Returns the curse strain the player is currently carrying, `0` if unafflicted.
pub(crate) async fn strain(player: &Player) -> u8 {
    player
        .get_int(PLUGIN_ID, STRAIN_KEY)
        .await
        .and_then(|strain| u8::try_from(strain).ok())
        .unwrap_or(0)
}

/// Stores the player's curse strain, clearing it when `strain` is `0`.
async fn store(player: &Player, strain: u8) {
    if strain == 0 {
        player.remove_custom_data(PLUGIN_ID, STRAIN_KEY).await;
    } else {
        player
            .set_int(PLUGIN_ID, STRAIN_KEY, i32::from(strain))
            .await;
    }
}

/// Returns the strain to inflict, or `None` when `severity` adds no curse.
fn accumulated_strain(current: u8, severity: u8) -> Option<u8> {
    if severity == 0 {
        None
    } else {
        Some(current.saturating_add(severity).min(MAX_STRAIN))
    }
}

/// Applies the Curse of the Abyss to `player` using `from`'s severity.
///
/// The severity comes from [`Layer::curse`], so it scales with depth without a
/// table to keep in sync. It is added to the player's accumulated strain, which is
/// what actually decides the symptoms.
pub(crate) async fn apply(player: &Player, from: Layer) {
    let Some(strain) = accumulated_strain(strain(player).await, from.curse()) else {
        return;
    };
    store(player, strain).await;
    inflict(player, strain).await;
}

/// Clears the player's accumulated curse strain.
///
/// Called when a player reaches the surface, and when they respawn, so a death never
/// leaves a permanent debuff behind.
pub(crate) async fn cure(player: &Player) {
    store(player, 0).await;
}

/// Inflicts the symptoms of a given total `strain` on `player`.
///
/// The arms run from 1 to [`MAX_STRAIN`]; the catch-all is the fatal tier, so a strain of
/// `6` **or more** kills. Strain cannot exceed `MAX_STRAIN` while [`apply`] is the only
/// writer, so in practice that means exactly 6.
async fn inflict(player: &Player, strain: u8) {
    match strain {
        0 => {}
        1 => {
            player
                .add_effect(effect(StatusEffectType::Nausea, 5, 0))
                .await;
        }
        2 => {
            player
                .add_effect(effect(StatusEffectType::Nausea, 8, 1))
                .await;
            player
                .add_effect(effect(StatusEffectType::Weakness, 5, 0))
                .await;
        }
        3 => {
            player
                .add_effect(effect(StatusEffectType::Nausea, 12, 2))
                .await;
            player
                .add_effect(effect(StatusEffectType::Blindness, 2, 0))
                .await;
            player
                .add_effect(effect(StatusEffectType::Slowness, 8, 1))
                .await;
        }
        4 => {
            player
                .add_effect(effect(StatusEffectType::Nausea, 15, 2))
                .await;
            player
                .add_effect(effect(StatusEffectType::Blindness, 4, 0))
                .await;
            player
                .add_effect(effect(StatusEffectType::Weakness, 12, 0))
                .await;
        }
        5 => {
            player
                .add_effect(effect(StatusEffectType::Blindness, 8, 0))
                .await;
            player
                .add_effect(effect(StatusEffectType::Weakness, 20, 2))
                .await;
            player.set_health(player.get_health().min(1.0));
        }
        _ => {
            player.kill().await;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{MAX_STRAIN, accumulated_strain};

    #[test]
    fn zero_severity_does_not_reinflict_existing_strain() {
        for current in [0, 1, 5, MAX_STRAIN] {
            assert_eq!(accumulated_strain(current, 0), None);
        }
    }

    #[test]
    fn positive_severity_accumulates_and_saturates() {
        assert_eq!(accumulated_strain(0, 1), Some(1));
        assert_eq!(accumulated_strain(2, 1), Some(3));
        assert_eq!(accumulated_strain(4, 4), Some(MAX_STRAIN));
        assert_eq!(accumulated_strain(5, 7), Some(MAX_STRAIN));
    }
}
