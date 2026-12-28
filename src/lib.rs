//! `mine-in-abyss` recreates ***Made in Abyss*** inside Minecraft as a
//! [Pumpkin](https://github.com/Pumpkin-MC/Pumpkin) plugin.
//!
//! Each layer of the Abyss is its own Minecraft world, and players descend by falling through
//! the void of the layer above. See [`GUIDE.md`](../GUIDE.md) for installation.
#![allow(clippy::must_use_candidate)]

mod layer;

/// The `/abyss` command.
mod commands {
    pub(crate) mod abyss;
    pub(crate) mod command;
}

/// The plugin's own entities, built on top of the vanilla ones.
///
/// An entity here is a vanilla entity wearing an identity: a base type, a name, attributes and
/// a marker in its persistent data. Each mob kind declares its own `LAYERS` and `CATEGORY`
/// beside its `spawn`, and mobs are filed one folder per [`MobCategory`].
mod entities {
    pub(crate) mod entity_builder;

    /// Mobs, the creatures of the Abyss.
    pub(crate) mod mobs {
        pub(crate) mod drops;
        pub(crate) mod mob_category;
        pub(crate) mod mob_kind;
        pub(crate) mod target_players;

        /// Aerial mob kinds.
        pub(crate) mod aerial {
            pub(crate) mod buroguro;
            pub(crate) mod corpse_weeper;
            pub(crate) mod cyatoria;
            pub(crate) mod dosetori;
            pub(crate) mod giant_hammerbeak;
            pub(crate) mod hashofu;
            pub(crate) mod kagi_tachikiri;
            pub(crate) mod madokajack;
            pub(crate) mod onitsuchi;
            pub(crate) mod rohana;
            pub(crate) mod small_hammerbeak;
            pub(crate) mod splitjaw;
            pub(crate) mod spore_manta;
            pub(crate) mod squidfly;
            pub(crate) mod stinger;
        }

        /// Aquatic mob kinds.
        pub(crate) mod aquatic {
            pub(crate) mod demonfish;
            pub(crate) mod edusan;
            pub(crate) mod hagamizukin;
            pub(crate) mod hisomukuro;
            pub(crate) mod ikenosuke;
            pub(crate) mod kazura;
            pub(crate) mod makihige;
            pub(crate) mod spiralsquid;
        }

        /// Docile mob kinds.
        pub(crate) mod docile {
            pub(crate) mod beniguma;
            pub(crate) mod chimokami;
            pub(crate) mod daikonchu;
            pub(crate) mod hisoishi;
            pub(crate) mod rinsipede;
            pub(crate) mod rockwalker;
            pub(crate) mod spikewalker;
            pub(crate) mod titanjaw;
        }

        /// Hostile mob kinds.
        pub(crate) mod hostile {
            pub(crate) mod chikyuoebi;
            pub(crate) mod himushi;
            pub(crate) mod horncrier;
            pub(crate) mod inbyo;
            pub(crate) mod kuongatari;
            pub(crate) mod man_toyer;
            pub(crate) mod octoliar;
            pub(crate) mod orb_piercer;
            pub(crate) mod ottobas;
            pub(crate) mod shiratsubi;
            pub(crate) mod silkfang;
            pub(crate) mod spittleshrub;
            pub(crate) mod stingerhead;
            pub(crate) mod swarmhoarder;
            pub(crate) mod swarmshocker;
            pub(crate) mod tachikatana;
            pub(crate) mod uibuta;
            pub(crate) mod vinebinder;
            pub(crate) mod vineblaster;
            pub(crate) mod vinepoofer;
            pub(crate) mod virinsipede;
            pub(crate) mod woodcrier;
            pub(crate) mod yomotsubi;
        }

        /// Passive mob kinds.
        pub(crate) mod passive {
            pub(crate) mod abyssal_snail;
            pub(crate) mod ashimite;
            pub(crate) mod billabonk;
            pub(crate) mod fuwagi;
            pub(crate) mod ikonia;
            pub(crate) mod kakatsumuri;
            pub(crate) mod neritantan;
            pub(crate) mod okibo;
            pub(crate) mod sakuranbo;
            pub(crate) mod shroombear;
            pub(crate) mod tesuchi;
        }
    }

    /// Villagers, the traders of Orth.
    ///
    /// [`catalogue`] is the only caller of a trader's `entity` constructor, and is what
    /// `/abyss spawn` reads.
    pub(crate) mod villagers {
        pub(crate) mod alistair;
        pub(crate) mod benner;
        pub(crate) mod berney;
        pub(crate) mod bill_bee;
        pub(crate) mod bill_bucket;
        pub(crate) mod bilton;
        pub(crate) mod bob;
        pub(crate) mod boy;
        pub(crate) mod catalogue;
        pub(crate) mod cedric;
        pub(crate) mod cress;
        pub(crate) mod dayne;
        pub(crate) mod evril;
        pub(crate) mod frank;
        pub(crate) mod gael;
        pub(crate) mod hamilton;
        pub(crate) mod headmaster;
        pub(crate) mod heath;
        pub(crate) mod issac;
        pub(crate) mod jacob;
        pub(crate) mod jag;
        pub(crate) mod jeff;
        pub(crate) mod john;
        pub(crate) mod john_meat;
        pub(crate) mod larry;
        pub(crate) mod mark;
        pub(crate) mod murdock;
        pub(crate) mod nereth;
        pub(crate) mod norah;
        pub(crate) mod odroy;
        pub(crate) mod pete;
        pub(crate) mod quentin;
        pub(crate) mod robert;
        pub(crate) mod rutrix;
        pub(crate) mod siggy;
        pub(crate) mod tags;
        pub(crate) mod veris;
    }
}

/// The plugin's own items, built on top of the vanilla ones.
///
/// Like a custom mob, a custom item is a vanilla item wearing an identity: a base item, a
/// visible name, whatever the kind's constructor sets, and a marker in the stack's own
/// persistent data. `item_builder` is the chainable builder; `utils::identity` owns the marker
/// format and reads it back. `orthcoin` is the worked example, an inherent `stack()` rather than
/// a trait impl — see `item_builder` for why there is no trait.
///
/// Creature drops are filed in a folder named after their creature —
/// `abyssal_snail/abyssal_snail_gunk.rs`, and so on — so a creature's drops sit together the way
/// its mob kind does under `entities/mobs`. A drop's name colour is its mob's, so a stack reads
/// as belonging to the creature it came from. Trader-specific heads are grouped by trader.
///
/// `item_builder` and `orthcoin` stay at the root: the builder is machinery rather than a
/// creature's drop, and a coin of Orth belongs to the city, not to a mob. A drop two creatures
/// share — `Hammerbeak Beak`, `Plant Matter`, `Swarmshocker Charged Powder` — is filed under the
/// first one that lists it.
///
/// [`catalogue`] owns name-based lookup for `/abyss item`; gameplay handlers may call a known
/// kind's `stack` directly.
mod items {
    pub(crate) mod catalogue;
    pub(crate) mod item_builder;
    pub(crate) mod orthcoin;

    pub(crate) mod abyssal_snail {
        pub(crate) mod abyssal_snail_gunk;
        pub(crate) mod abyssal_snail_shell;
    }
    pub(crate) mod ashimite {
        pub(crate) mod ashimite_antlers;
        pub(crate) mod ashimite_hoof;
        pub(crate) mod ashimite_meat_raw;
    }
    pub(crate) mod beniguma {
        pub(crate) mod beniguma_fur;
    }
    pub(crate) mod billabonk {
        pub(crate) mod billabonk_leg_raw;
    }
    pub(crate) mod buroguro {
        pub(crate) mod buroguro_lantern;
        pub(crate) mod buroguro_stinger;
    }
    pub(crate) mod chikyuoebi {
        pub(crate) mod chikyuoebi_raw;
    }
    pub(crate) mod chimokami {
        pub(crate) mod chimokami_fang;
        pub(crate) mod chimokami_tail;
    }
    pub(crate) mod corpse_weeper {
        pub(crate) mod corpse_weeper_eye;
        pub(crate) mod corpse_weeper_feather;
        pub(crate) mod corpse_weeper_meat_raw;
    }
    pub(crate) mod cyatoria {
        pub(crate) mod cyatoria_drumstick_raw;
        pub(crate) mod cyatoria_feather;
    }
    pub(crate) mod daikonchu {
        pub(crate) mod daikonchu_carapace;
        pub(crate) mod daikonchu_wing;
    }
    pub(crate) mod demonfish {
        pub(crate) mod demonfish_raw;
    }
    pub(crate) mod dosetori {
        pub(crate) mod dosetori_bone;
        pub(crate) mod dosetori_meat_raw;
        pub(crate) mod dosetori_wing;
    }
    pub(crate) mod edusan {
        pub(crate) mod edusan_scale;
        pub(crate) mod edusan_whisker;
    }
    pub(crate) mod fuwagi {
        pub(crate) mod fuwagi_foot;
        pub(crate) mod fuwagi_hide;
        pub(crate) mod fuwagi_meat_raw;
    }
    pub(crate) mod giant_hammerbeak {
        pub(crate) mod hammerbeak_beak;
        pub(crate) mod hammerbeak_egg;
        pub(crate) mod hammerbeak_feather;
        pub(crate) mod hammerbeak_wing_raw;
    }
    pub(crate) mod hagamizukin {
        pub(crate) mod hagamizukin_raw;
        pub(crate) mod hagamizukin_tooth;
    }
    pub(crate) mod hashofu {
        pub(crate) mod hashofu_body;
        pub(crate) mod hashofu_eye;
        pub(crate) mod hashofu_tail_raw;
    }
    pub(crate) mod headmaster {
        pub(crate) mod box_head;
        pub(crate) mod chest_head;
        pub(crate) mod furnace_head;
        pub(crate) mod swirly_crate_head;
    }
    pub(crate) mod himushi {
        pub(crate) mod himushi_core;
    }
    pub(crate) mod hisoishi {
        pub(crate) mod hisoishi_claw;
        pub(crate) mod hisoishi_shell;
    }
    pub(crate) mod hisomukuro {
        pub(crate) mod hisomukuro_rib;
    }
    pub(crate) mod horncrier {
        pub(crate) mod horncrier_horn;
    }
    pub(crate) mod ikenosuke {
        pub(crate) mod ikenosuke_raw;
    }
    pub(crate) mod ikonia {
        pub(crate) mod ikonia_plate;
    }
    pub(crate) mod inbyo {
        pub(crate) mod inbyo_fur;
        pub(crate) mod inbyo_meat_raw;
    }
    pub(crate) mod kagi_tachikiri {
        pub(crate) mod kagi_tachikiri_pincer;
    }
    pub(crate) mod kakatsumuri {
        pub(crate) mod kakatsumuri_glowing_tip;
        pub(crate) mod kakatsumuri_shell;
    }
    pub(crate) mod kazura {
        pub(crate) mod kazura_squid_ink_sac;
    }
    pub(crate) mod kuongatari {
        pub(crate) mod cooked_kuongatari_abdomen;
        pub(crate) mod kuongatari_abdomen;
        pub(crate) mod kuongatari_juice;
        pub(crate) mod kuongatari_silk;
    }
    pub(crate) mod madokajack {
        pub(crate) mod madokajack_bone;
        pub(crate) mod madokajack_eye;
        pub(crate) mod madokajack_poop;
        pub(crate) mod madokajack_scales;
    }
    pub(crate) mod makihige {
        pub(crate) mod makihige_ink_sac;
        pub(crate) mod makihige_shell;
        pub(crate) mod makihige_tentacle;
    }
    pub(crate) mod man_toyer {
        pub(crate) mod mantoyer_fur;
        pub(crate) mod mantoyer_horns;
    }
    pub(crate) mod neritantan {
        pub(crate) mod neritantan_meat_raw;
    }
    pub(crate) mod octoliar {
        pub(crate) mod octoliar_ink_sac;
        pub(crate) mod octoliar_tentacle;
    }
    pub(crate) mod okibo {
        pub(crate) mod okibo_fur;
        pub(crate) mod okibo_meat_raw;
    }
    pub(crate) mod onitsuchi {
        pub(crate) mod onitsuchi_egg;
        pub(crate) mod onitsuchi_feather;
        pub(crate) mod onitsuchi_skull;
        pub(crate) mod onitsuchi_wing_raw;
    }
    pub(crate) mod orb_piercer {
        pub(crate) mod orb_piercer_face_fragments;
        pub(crate) mod orb_piercer_spike;
    }
    pub(crate) mod ottobas {
        pub(crate) mod ottobas_meat_raw;
    }
    pub(crate) mod pete {
        pub(crate) mod pot_head;
    }
    pub(crate) mod rinsipede {
        pub(crate) mod rinsipede_segments;
    }
    pub(crate) mod rockwalker {
        pub(crate) mod rockwalker_mandible;
    }
    pub(crate) mod rohana {
        pub(crate) mod rohana_powder;
        pub(crate) mod rohana_tail;
    }
    pub(crate) mod sakuranbo {
        pub(crate) mod sakuranbo_dust;
    }
    pub(crate) mod shiratsubi {
        pub(crate) mod shiratsubi_wing;
    }
    pub(crate) mod shroombear {
        pub(crate) mod parasitic_watershrooms;
        pub(crate) mod shroombear_meat_raw;
    }
    pub(crate) mod silkfang {
        pub(crate) mod bundle_of_silkfang_silk;
        pub(crate) mod silkfang_eye;
        pub(crate) mod silkfang_silk;
    }
    pub(crate) mod spikewalker {
        pub(crate) mod spikewalker_meat;
        pub(crate) mod spikewalker_spike;
    }
    pub(crate) mod spiralsquid {
        pub(crate) mod spiralsquid_raw;
    }
    pub(crate) mod spittleshrub {
        pub(crate) mod plant_matter;
        pub(crate) mod spittleshrub_root;
    }
    pub(crate) mod splitjaw {
        pub(crate) mod splitjaw_gunk;
        pub(crate) mod splitjaw_scales;
    }
    pub(crate) mod spore_manta {
        pub(crate) mod spore_manta_powder;
        pub(crate) mod spore_manta_wing;
    }
    pub(crate) mod squidfly {
        pub(crate) mod squidfly_brain_raw;
    }
    pub(crate) mod stinger {
        pub(crate) mod stinger_horn;
        pub(crate) mod stinger_wing;
    }
    pub(crate) mod stingerhead {
        pub(crate) mod stingerhead_eye;
        pub(crate) mod stingerhead_flesh;
        pub(crate) mod stingerhead_scale;
    }
    pub(crate) mod swarmshocker {
        pub(crate) mod swarmshocker_charged_powder;
        pub(crate) mod swarmshocker_jelly;
    }
    pub(crate) mod tachikatana {
        pub(crate) mod tachikatana_claw;
        pub(crate) mod tachikatana_leg;
        pub(crate) mod tachikatana_scale;
    }
    pub(crate) mod tesuchi {
        pub(crate) mod tesuchi_scales;
        pub(crate) mod tesuchi_tail;
    }
    pub(crate) mod titanjaw {
        pub(crate) mod titanjaw_pearl;
        pub(crate) mod titanjaw_scale;
    }
    pub(crate) mod uibuta {
        pub(crate) mod uibuta_meat_raw;
        pub(crate) mod uibuta_tooth;
    }
    pub(crate) mod virinsipede {
        pub(crate) mod virinsipede_antlers;
        pub(crate) mod virinsipede_segments;
    }
    pub(crate) mod woodcrier {
        pub(crate) mod woodcrier_horn;
    }
    pub(crate) mod yomotsubi {
        pub(crate) mod yomotsubi_abdomen;
        pub(crate) mod yomotsubi_abdomen_raw;
        pub(crate) mod yomotsubi_wing;
    }
}

/// The layer worlds, and the machinery that keeps them usable.
///
/// A layer world is only ever as good as the three pieces around it: it has to be created
/// ([`setup`]), it has to generate empty until its authored map exists ([`generator`]),
/// and it has to share the surface's clock with the rest of the Abyss ([`clock`]).
mod world {
    pub(crate) mod clock;
    pub(crate) mod generator;
    pub(crate) mod setup;
}

/// Small helpers shared across the plugin, split by what each module owns.
///
/// The three `thread_local` records a transition needs are each a module of their own, so
/// the state and the functions that maintain it cannot drift apart. Helpers intended for callers
/// are re-exported here, so a caller writes `use crate::utils::{carry_fall, layer_of};` and
/// does not have to know which file a helper ended up in; `general` and `identity` remain
/// module-qualified for internal machinery.
mod utils {
    pub(crate) mod fall;
    pub(crate) mod general;
    pub(crate) mod identity;
    pub(crate) mod teleport;
    pub(crate) mod text;
    pub(crate) mod transition;
    pub(crate) mod world;

    pub(crate) use fall::{carry_fall, clear_fall, resume_fall};
    pub(crate) use teleport::{arrived_by_teleport, note_teleport};
    pub(crate) use text::{ordinal, rgb, tell};
    pub(crate) use transition::{begin_transition, end_transition, ignores_transitions};
    pub(crate) use world::{layer_of, world_for};
}

/// Event handlers for `mine-in-abyss`.
mod events {
    pub(crate) mod bed_spawn;
    pub(crate) mod creature_spawn;
    pub(crate) mod curse;
    pub(crate) mod entity_damage;
    pub(crate) mod entity_death;
    pub(crate) mod entity_explode;
    pub(crate) mod event;
    pub(crate) mod fall_damage;
    pub(crate) mod layer_join;
    pub(crate) mod layer_leave;
    pub(crate) mod layer_respawn;
    pub(crate) mod layer_teleport;
    pub(crate) mod player_leave;
}

pub use layer::*;
pub use world::setup::*;

use pumpkin_plugin_api::{Context, Plugin, PluginMetadata};
use std::time::Instant;
use tracing::info;

use commands::command::Command as RegisterCommand;
use events::event::Event as RegisterEvent;

/// The plugin identifier used for namespaced ids and permission nodes.
///
/// Must be a valid Minecraft identifier, so the crate name (`mine-in-abyss`)
/// is flattened to its underscore form.
pub const PLUGIN_ID: &str = "mine_in_abyss";

/// Every layer, from the surface down.
///
/// This is the single source of truth for which layers exist: registration, world
/// creation and the entry title all read from it. Identical to [`Layer::ALL`].
pub const LAYERS: [Layer; 8] = Layer::ALL;

/// Builds one [`MobKind`](entities::mobs::mob_kind::MobKind) entry from a kind's folder, module,
/// type and display name.
///
/// The constants every kind declares — `ID`, `LAYERS`, `CATEGORY`, `DROPS` and `spawn` — are
/// read off the type here, so an entry names the type once instead of spelling its path out.
///
/// The module is matched as a sequence of identifiers rather than a `path`, because a `path`
/// fragment cannot be followed by `::` in the expansion. The folder and module are still written
/// on purpose: nothing derives a module name from its type, so `SporeManta` in `spore_manta` has
/// to say so, and a kind filed under the wrong folder would not compile.
macro_rules! kind {
    ($category:ident, $($module:ident)::+, $ty:ident, $name:literal) => {
        entities::mobs::mob_kind::MobKind::of(
            entities::mobs::$category::$($module)::+::$ty::ID,
            $name,
            entities::mobs::$category::$($module)::+::$ty::LAYERS,
            entities::mobs::$category::$($module)::+::$ty::CATEGORY,
            entities::mobs::$category::$($module)::+::$ty::DROPS,
            entities::mobs::$category::$($module)::+::$ty::spawn,
        )
    };
}

/// Every mob kind the plugin defines, in id order.
///
/// Each entry names a kind's own `ID`, `LAYERS`, `CATEGORY`, `DROPS` and `spawn`, so the values
/// stay written once in the kind's file and this list only has to name them. Adding a kind means
/// adding it here as well as to its folder's module list.
///
/// Entries are written as `kind!(category, module, Type, "Name")`. The category only files the
/// entry beside its folder: the kind's own `CATEGORY` constant is what `apply_ai` and the spawn
/// rule read, and nothing checks the two agree.
///
/// Villagers are **not** listed: they share the identity marker but not the question a mob
/// catalogue answers — where a layer's wild life comes from — so a trader is placed where
/// its shop stands rather than drawn by the creature-spawn rule.
#[must_use]
pub(crate) fn mob_kinds() -> [entities::mobs::mob_kind::MobKind; 65] {
    [
        kind!(docile, beniguma, Beniguma, "Beniguma"),
        kind!(aerial, cyatoria, Cyatoria, "Cyatoria"),
        kind!(
            aerial,
            small_hammerbeak,
            SmallHammerbeak,
            "Small Hammerbeak"
        ),
        kind!(
            aerial,
            giant_hammerbeak,
            GiantHammerbeak,
            "Giant Hammerbeak"
        ),
        kind!(aerial, splitjaw, Splitjaw, "Splitjaw"),
        kind!(hostile, woodcrier, Woodcrier, "Woodcrier"),
        kind!(hostile, man_toyer, ManToyer, "Man-toyer"),
        kind!(hostile, silkfang, Silkfang, "Silkfang"),
        kind!(hostile, spittleshrub, Spittleshrub, "Spittleshrub"),
        kind!(hostile, vinebinder, Vinebinder, "Vinebinder"),
        kind!(hostile, vineblaster, Vineblaster, "Vineblaster"),
        kind!(hostile, vinepoofer, Vinepoofer, "Vinepoofer"),
        kind!(passive, fuwagi, Fuwagi, "Fuwagi"),
        kind!(passive, okibo, Okibo, "Okibo"),
        kind!(aquatic, spiralsquid, Spiralsquid, "Spiralsquid"),
        kind!(docile, chimokami, Chimokami, "Chimokami"),
        kind!(aerial, corpse_weeper, CorpseWeeper, "Corpse-Weeper"),
        kind!(aerial, dosetori, Dosetori, "Dosetori"),
        kind!(hostile, ottobas, Ottobas, "Ottobas"),
        kind!(passive, tesuchi, Tesuchi, "Tesuchi"),
        kind!(docile, hisoishi, Hisoishi, "Hisoishi"),
        kind!(docile, rockwalker, Rockwalker, "Rockwalker"),
        kind!(aerial, rohana, Rohana, "Rohana"),
        kind!(aerial, stinger, Stinger, "Stinger"),
        kind!(hostile, inbyo, Inbyo, "Inbyo"),
        kind!(passive, billabonk, Billabonk, "Billabonk"),
        kind!(passive, neritantan, Neritantan, "Neritantan"),
        kind!(aquatic, ikenosuke, Ikenosuke, "Ikenosuke"),
        kind!(docile, daikonchu, Daikonchu, "Daikonchu"),
        kind!(docile, rinsipede, Rinsipede, "Rinsipede"),
        kind!(aerial, buroguro, Buroguro, "Buroguro"),
        kind!(aerial, madokajack, Madokajack, "Madokajack"),
        kind!(aerial, squidfly, Squidfly, "Squidfly"),
        kind!(hostile, himushi, Himushi, "Himushi"),
        kind!(hostile, yomotsubi, Yomotsubi, "Yomotsubi"),
        kind!(passive, kakatsumuri, Kakatsumuri, "Kakatsumuri"),
        kind!(passive, sakuranbo, Sakuranbo, "Sakuranbo"),
        kind!(aerial, hashofu, Hashofu, "Hashofu"),
        kind!(aerial, onitsuchi, Onitsuchi, "Onitsuchi"),
        kind!(hostile, horncrier, Horncrier, "Horncrier"),
        kind!(hostile, kuongatari, Kuongatari, "Kuongatari"),
        kind!(hostile, orb_piercer, OrbPiercer, "Orb Piercer"),
        kind!(hostile, swarmshocker, Swarmshocker, "Swarmshocker"),
        kind!(hostile, tachikatana, Tachikatana, "Tachikatana"),
        kind!(hostile, uibuta, Uibuta, "Uibuta"),
        kind!(passive, shroombear, Shroombear, "Shroombear"),
        kind!(aquatic, hagamizukin, Hagamizukin, "Hagamizukin"),
        kind!(aquatic, kazura, Kazura, "Kazura"),
        kind!(aquatic, makihige, Makihige, "Makihige"),
        kind!(docile, spikewalker, Spikewalker, "Spikewalker"),
        kind!(docile, titanjaw, Titanjaw, "Titanjaw"),
        kind!(aerial, kagi_tachikiri, KagiTachikiri, "Kagi-Tachikiri"),
        kind!(hostile, chikyuoebi, Chikyuoebi, "Chikyuoebi"),
        kind!(hostile, octoliar, Octoliar, "Octoliar"),
        kind!(hostile, stingerhead, Stingerhead, "Stingerhead"),
        kind!(hostile, swarmhoarder, Swarmhoarder, "Swarmhoarder"),
        kind!(aerial, spore_manta, SporeManta, "Spore Manta"),
        kind!(hostile, virinsipede, Virinsipede, "Virinsipede"),
        kind!(hostile, shiratsubi, Shiratsubi, "Shiratsubi"),
        kind!(passive, abyssal_snail, AbyssalSnail, "Abyssal Snail"),
        kind!(passive, ashimite, Ashimite, "Ashimite"),
        kind!(passive, ikonia, Ikonia, "Ikonia"),
        kind!(aquatic, demonfish, Demonfish, "Demonfish"),
        kind!(aquatic, edusan, Edusan, "Edusan"),
        kind!(aquatic, hisomukuro, Hisomukuro, "Hisomukuro"),
    ]
}

/// Returns the layer whose world is called `name`, if any.
pub(crate) fn layer_for_world(name: &str) -> Option<Layer> {
    LAYERS.into_iter().find(|layer| layer.world() == name)
}

/// The event handlers registered by [`MineInAbyss::events`].
///
/// Only their names: registration is `async` now, so each is awaited in the body rather than
/// called through this array, but the length still comes from one place so the logged count
/// cannot drift from the list.
const EVENTS: &[&str] = &[
    "LayerJoin",
    "LayerLeave",
    "FallDamage",
    "LayerRespawn",
    "LayerTeleport",
    "BedSpawn",
    "CreatureSpawn",
    "PlayerLeave",
    "EntityDeath",
    "EntityDamage",
    "EntityExplode",
];

/// The command handlers registered by [`MineInAbyss::commands`].
const COMMANDS: &[&str] = &["Abyss"];

/// Entry point of the plugin.
pub struct MineInAbyss {}

impl MineInAbyss {
    fn layers() {
        let started = Instant::now();

        info!(
            "Registered {} layer(s) in {:?}",
            LAYERS.len(),
            started.elapsed()
        );
    }

    fn mobs() {
        let started = Instant::now();

        let mobs = mob_kinds();
        entities::mobs::target_players::schedule();

        info!(
            "Registered {} custom mob(s) in {:?}",
            mobs.len(),
            started.elapsed()
        );
    }

    async fn events(context: &Context) {
        let started = Instant::now();

        events::layer_join::LayerJoin::register(context).await;
        events::layer_leave::LayerLeave::register(context).await;
        events::fall_damage::FallDamage::register(context).await;
        events::layer_respawn::LayerRespawn::register(context).await;
        events::layer_teleport::LayerTeleport::register(context).await;
        events::bed_spawn::BedSpawn::register(context).await;
        events::creature_spawn::CreatureSpawn::register(context).await;
        events::player_leave::PlayerLeave::register(context).await;
        events::entity_death::EntityDeath::register(context).await;
        events::entity_damage::EntityDamage::register(context).await;
        events::entity_explode::EntityExplode::register(context).await;

        info!(
            "Registered {} event(s) in {:?}",
            EVENTS.len(),
            started.elapsed()
        );
    }

    async fn commands(context: &Context) {
        let started = Instant::now();

        commands::abyss::Abyss::register(context).await;

        info!(
            "Registered {} command(s) in {:?}",
            COMMANDS.len(),
            started.elapsed()
        );
    }

    async fn worlds(context: &Context) {
        let started = Instant::now();

        Worlds::setup(context, &LAYERS).await;
        world::clock::schedule();

        info!(
            "World setup completed and world clocks are in sync in {:?}",
            started.elapsed()
        );
    }
}

impl Plugin for MineInAbyss {
    fn new() -> Self {
        Self {}
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: PLUGIN_ID.into(),
            version: env!("CARGO_PKG_VERSION").into(),
            authors: env!("CARGO_PKG_AUTHORS")
                .split(',')
                .map(ToString::to_string)
                .collect(),
            description: env!("CARGO_PKG_DESCRIPTION").into(),
            dependencies: vec![],
            permissions: vec![],
        }
    }

    async fn on_load(&self, context: Context) -> pumpkin_plugin_api::Result<()> {
        Self::layers();
        Self::mobs();
        Self::events(&context).await;
        Self::commands(&context).await;
        Self::worlds(&context).await;

        info!("Mine In Abyss loaded. NICE TO CYA!");
        Ok(())
    }

    #[expect(
        clippy::unused_async_trait_impl,
        reason = "Plugin::on_unload is async by the trait; this body only logs"
    )]
    async fn on_unload(&self, _context: Context) -> pumpkin_plugin_api::Result<()> {
        info!("Mine In Abyss unloaded. CYA NEXT TIME!");
        Ok(())
    }
}

/// The plugin entry point the host calls by export name.
///
/// The body is a macro expansion, and the macro documents the `__init_plugin` it generates,
/// so no `missing_docs` expectation is needed on this module any more.
///
/// The module is `pub` because the expansion defines `pub extern "C" fn
/// __init_plugin`, and the host calls it by export name.
pub mod entry {
    use crate::MineInAbyss;

    pumpkin_plugin_api::register_plugin!(MineInAbyss);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mob_catalogue_is_not_empty() {
        assert_eq!(
            mob_kinds().len(),
            65,
            "the catalogue length is part of its type"
        );
    }

    #[test]
    fn mob_names_are_unique() {
        let names: Vec<_> = mob_kinds().iter().map(|kind| kind.name).collect();
        let mut unique = names.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(names.len(), unique.len(), "duplicate mob name in {names:?}");
    }

    #[test]
    fn mob_ids_are_unique() {
        let ids: Vec<_> = mob_kinds().iter().map(|kind| kind.id).collect();
        let mut unique = ids.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(ids.len(), unique.len(), "duplicate mob id in {ids:?}");
    }

    #[test]
    fn every_mob_names_at_least_one_layer() {
        for kind in mob_kinds() {
            assert!(
                !kind.layers.is_empty(),
                "{} spawns nowhere, so it can never appear",
                kind.name
            );
        }
    }

    #[test]
    fn drop_tables_are_complete_and_valid() {
        let custom_names = items::catalogue::names();
        let mut rows = 0usize;

        for kind in mob_kinds() {
            assert!(!kind.drops.is_empty(), "{} has no drops", kind.name);
            let mut seen = Vec::new();

            for drop in kind.drops {
                rows += 1;
                assert!(
                    (1..=10_000).contains(&drop.chance_bp),
                    "{} has invalid chance {}",
                    kind.name,
                    drop.chance_bp
                );
                assert!(
                    drop.min_count <= drop.max_count,
                    "{} has an inverted count range",
                    kind.name
                );
                assert!(
                    !seen.contains(&drop.item),
                    "{} repeats {:?}",
                    kind.name,
                    drop.item
                );
                seen.push(drop.item);

                if let entities::mobs::drops::DropItem::Custom(name) = drop.item {
                    assert!(
                        custom_names.contains(&name),
                        "{} names unknown custom item {name}",
                        kind.name
                    );
                }
            }
        }

        assert_eq!(rows, 140, "the wiki's complete drop-table row count");
    }

    #[test]
    fn every_mob_layer_is_a_real_layer() {
        for kind in mob_kinds() {
            for layer in kind.layers {
                assert!(
                    LAYERS.contains(layer),
                    "{} lists {layer:?}, which is not in LAYERS",
                    kind.name
                );
            }
        }
    }

    #[test]
    fn layer_for_world_resolves_every_layer() {
        for layer in LAYERS {
            assert_eq!(layer_for_world(&layer.world()), Some(layer));
        }
    }

    #[test]
    fn layer_for_world_rejects_unknown_names() {
        assert_eq!(layer_for_world("not_a_layer"), None);
        assert_eq!(layer_for_world(""), None);
    }

    #[test]
    fn trader_names_are_unique() {
        let names = entities::villagers::catalogue::names();
        let mut unique = names.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(
            names.len(),
            unique.len(),
            "duplicate trader name in {names:?}"
        );
    }

    #[test]
    fn item_names_are_unique() {
        let names = items::catalogue::names();
        let mut unique = names.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(
            names.len(),
            unique.len(),
            "duplicate item name in {names:?}"
        );
    }

    #[test]
    fn no_mob_shares_a_name_with_a_trader_or_item() {
        let mobs: Vec<_> = mob_kinds()
            .iter()
            .map(|k| k.name.to_ascii_lowercase())
            .collect();
        let traders = entities::villagers::catalogue::names();
        let items = items::catalogue::names();
        for other in traders.iter().chain(&items) {
            assert!(
                !mobs.contains(&other.to_ascii_lowercase()),
                "{other:?} is listed both as a mob and as a trader or item"
            );
        }
    }
}
