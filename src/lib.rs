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
/// a marker in its persistent data. Each kind declares its own `LAYERS` and `CATEGORY` beside
/// its `spawn`, and mobs are filed one folder per [`MobCategory`].
mod entities {
    pub(crate) mod entity_builder;

    /// Mobs, the creatures of the Abyss.
    pub(crate) mod mobs {
        pub(crate) mod mob_category;
        pub(crate) mod mob_kind;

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
/// persistent data. `item_builder` is the chainable builder and where that marker is written
/// and read back; `orthcoin` is the worked example, an inherent `stack()` rather than a trait
/// impl — see `item_builder` for why there is no trait.
///
/// Every other kind is a drop of a creature of the Abyss, filed in a folder named after the
/// creature that leaves it behind — `abyssal_snail/abyssal_snail_gunk.rs`, and so on — so a
/// creature's drops sit together the way its mob kind does under `entities/mobs`. A drop's name
/// colour is its mob's, so a stack reads as belonging to the creature it came from. Ids run
/// from `2` upward in the order the catalogue below lists them — the number space is shared
/// with the mobs' and must not repeat.
///
/// `item_builder` and `orthcoin` stay at the root: the builder is machinery rather than a
/// creature's drop, and a coin of Orth belongs to the city, not to a mob. A drop two creatures
/// share — `Hammerbeak Beak`, `Plant Matter`, `Swarmshocker Charged Powder` — is filed under the
/// first one that lists it.
///
/// [`catalogue`] is the only caller of a kind's `stack`, and is what `/abyss item` reads.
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
/// the state and the functions that maintain it cannot drift apart. Every submodule is
/// re-exported here, so a caller writes `use crate::utils::{carry_fall, layer_of};` and
/// does not have to know which file a helper ended up in; reach for `utils::fall::…`
/// directly only when the grouping is what you are looking for.
mod utils {
    pub(crate) mod fall;
    pub(crate) mod general;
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
    pub(crate) mod event;
    pub(crate) mod fall_damage;
    pub(crate) mod layer_join;
    pub(crate) mod layer_leave;
    pub(crate) mod layer_respawn;
    pub(crate) mod layer_teleport;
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

/// Every mob kind the plugin defines, in id order.
///
/// Each entry names a kind's own `LAYERS`, `CATEGORY` and `spawn`, so the values stay
/// written once in the kind's file and this list only has to name them. Adding a kind means
/// adding it here as well as to its folder's module list.
///
/// Villagers are **not** listed: they share the identity marker but not the question a mob
/// catalogue answers — where a layer's wild life comes from — so a trader is placed where
/// its shop stands rather than drawn by the creature-spawn rule.
///
/// It is long by nature — one entry per kind — so the line limit is waived here rather than
/// by splitting the list into several functions that would each still need this attribute.
#[expect(
    clippy::too_many_lines,
    reason = "a catalogue is one entry per kind by design"
)]
#[must_use]
pub(crate) fn mob_kinds() -> [entities::mobs::mob_kind::MobKind; 65] {
    [
        entities::mobs::mob_kind::MobKind::of(
            "Beniguma",
            entities::mobs::docile::beniguma::Beniguma::LAYERS,
            entities::mobs::docile::beniguma::Beniguma::CATEGORY,
            entities::mobs::docile::beniguma::Beniguma::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Cyatoria",
            entities::mobs::aerial::cyatoria::Cyatoria::LAYERS,
            entities::mobs::aerial::cyatoria::Cyatoria::CATEGORY,
            entities::mobs::aerial::cyatoria::Cyatoria::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Small Hammerbeak",
            entities::mobs::aerial::small_hammerbeak::SmallHammerbeak::LAYERS,
            entities::mobs::aerial::small_hammerbeak::SmallHammerbeak::CATEGORY,
            entities::mobs::aerial::small_hammerbeak::SmallHammerbeak::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Giant Hammerbeak",
            entities::mobs::aerial::giant_hammerbeak::GiantHammerbeak::LAYERS,
            entities::mobs::aerial::giant_hammerbeak::GiantHammerbeak::CATEGORY,
            entities::mobs::aerial::giant_hammerbeak::GiantHammerbeak::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Splitjaw",
            entities::mobs::aerial::splitjaw::Splitjaw::LAYERS,
            entities::mobs::aerial::splitjaw::Splitjaw::CATEGORY,
            entities::mobs::aerial::splitjaw::Splitjaw::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Woodcrier",
            entities::mobs::hostile::woodcrier::Woodcrier::LAYERS,
            entities::mobs::hostile::woodcrier::Woodcrier::CATEGORY,
            entities::mobs::hostile::woodcrier::Woodcrier::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Man-toyer",
            entities::mobs::hostile::man_toyer::ManToyer::LAYERS,
            entities::mobs::hostile::man_toyer::ManToyer::CATEGORY,
            entities::mobs::hostile::man_toyer::ManToyer::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Silkfang",
            entities::mobs::hostile::silkfang::Silkfang::LAYERS,
            entities::mobs::hostile::silkfang::Silkfang::CATEGORY,
            entities::mobs::hostile::silkfang::Silkfang::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Spittleshrub",
            entities::mobs::hostile::spittleshrub::Spittleshrub::LAYERS,
            entities::mobs::hostile::spittleshrub::Spittleshrub::CATEGORY,
            entities::mobs::hostile::spittleshrub::Spittleshrub::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Vinebinder",
            entities::mobs::hostile::vinebinder::Vinebinder::LAYERS,
            entities::mobs::hostile::vinebinder::Vinebinder::CATEGORY,
            entities::mobs::hostile::vinebinder::Vinebinder::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Vineblaster",
            entities::mobs::hostile::vineblaster::Vineblaster::LAYERS,
            entities::mobs::hostile::vineblaster::Vineblaster::CATEGORY,
            entities::mobs::hostile::vineblaster::Vineblaster::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Vinepoofer",
            entities::mobs::hostile::vinepoofer::Vinepoofer::LAYERS,
            entities::mobs::hostile::vinepoofer::Vinepoofer::CATEGORY,
            entities::mobs::hostile::vinepoofer::Vinepoofer::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Fuwagi",
            entities::mobs::passive::fuwagi::Fuwagi::LAYERS,
            entities::mobs::passive::fuwagi::Fuwagi::CATEGORY,
            entities::mobs::passive::fuwagi::Fuwagi::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Okibo",
            entities::mobs::passive::okibo::Okibo::LAYERS,
            entities::mobs::passive::okibo::Okibo::CATEGORY,
            entities::mobs::passive::okibo::Okibo::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Spiralsquid",
            entities::mobs::aquatic::spiralsquid::Spiralsquid::LAYERS,
            entities::mobs::aquatic::spiralsquid::Spiralsquid::CATEGORY,
            entities::mobs::aquatic::spiralsquid::Spiralsquid::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Chimokami",
            entities::mobs::docile::chimokami::Chimokami::LAYERS,
            entities::mobs::docile::chimokami::Chimokami::CATEGORY,
            entities::mobs::docile::chimokami::Chimokami::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Corpse-Weeper",
            entities::mobs::aerial::corpse_weeper::CorpseWeeper::LAYERS,
            entities::mobs::aerial::corpse_weeper::CorpseWeeper::CATEGORY,
            entities::mobs::aerial::corpse_weeper::CorpseWeeper::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Dosetori",
            entities::mobs::aerial::dosetori::Dosetori::LAYERS,
            entities::mobs::aerial::dosetori::Dosetori::CATEGORY,
            entities::mobs::aerial::dosetori::Dosetori::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Ottobas",
            entities::mobs::hostile::ottobas::Ottobas::LAYERS,
            entities::mobs::hostile::ottobas::Ottobas::CATEGORY,
            entities::mobs::hostile::ottobas::Ottobas::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Tesuchi",
            entities::mobs::passive::tesuchi::Tesuchi::LAYERS,
            entities::mobs::passive::tesuchi::Tesuchi::CATEGORY,
            entities::mobs::passive::tesuchi::Tesuchi::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Hisoishi",
            entities::mobs::docile::hisoishi::Hisoishi::LAYERS,
            entities::mobs::docile::hisoishi::Hisoishi::CATEGORY,
            entities::mobs::docile::hisoishi::Hisoishi::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Rockwalker",
            entities::mobs::docile::rockwalker::Rockwalker::LAYERS,
            entities::mobs::docile::rockwalker::Rockwalker::CATEGORY,
            entities::mobs::docile::rockwalker::Rockwalker::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Rohana",
            entities::mobs::aerial::rohana::Rohana::LAYERS,
            entities::mobs::aerial::rohana::Rohana::CATEGORY,
            entities::mobs::aerial::rohana::Rohana::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Stinger",
            entities::mobs::aerial::stinger::Stinger::LAYERS,
            entities::mobs::aerial::stinger::Stinger::CATEGORY,
            entities::mobs::aerial::stinger::Stinger::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Inbyo",
            entities::mobs::hostile::inbyo::Inbyo::LAYERS,
            entities::mobs::hostile::inbyo::Inbyo::CATEGORY,
            entities::mobs::hostile::inbyo::Inbyo::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Billabonk",
            entities::mobs::passive::billabonk::Billabonk::LAYERS,
            entities::mobs::passive::billabonk::Billabonk::CATEGORY,
            entities::mobs::passive::billabonk::Billabonk::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Neritantan",
            entities::mobs::passive::neritantan::Neritantan::LAYERS,
            entities::mobs::passive::neritantan::Neritantan::CATEGORY,
            entities::mobs::passive::neritantan::Neritantan::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Ikenosuke",
            entities::mobs::aquatic::ikenosuke::Ikenosuke::LAYERS,
            entities::mobs::aquatic::ikenosuke::Ikenosuke::CATEGORY,
            entities::mobs::aquatic::ikenosuke::Ikenosuke::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Daikonchu",
            entities::mobs::docile::daikonchu::Daikonchu::LAYERS,
            entities::mobs::docile::daikonchu::Daikonchu::CATEGORY,
            entities::mobs::docile::daikonchu::Daikonchu::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Rinsipede",
            entities::mobs::docile::rinsipede::Rinsipede::LAYERS,
            entities::mobs::docile::rinsipede::Rinsipede::CATEGORY,
            entities::mobs::docile::rinsipede::Rinsipede::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Buroguro",
            entities::mobs::aerial::buroguro::Buroguro::LAYERS,
            entities::mobs::aerial::buroguro::Buroguro::CATEGORY,
            entities::mobs::aerial::buroguro::Buroguro::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Madokajack",
            entities::mobs::aerial::madokajack::Madokajack::LAYERS,
            entities::mobs::aerial::madokajack::Madokajack::CATEGORY,
            entities::mobs::aerial::madokajack::Madokajack::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Squidfly",
            entities::mobs::aerial::squidfly::Squidfly::LAYERS,
            entities::mobs::aerial::squidfly::Squidfly::CATEGORY,
            entities::mobs::aerial::squidfly::Squidfly::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Himushi",
            entities::mobs::hostile::himushi::Himushi::LAYERS,
            entities::mobs::hostile::himushi::Himushi::CATEGORY,
            entities::mobs::hostile::himushi::Himushi::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Yomotsubi",
            entities::mobs::hostile::yomotsubi::Yomotsubi::LAYERS,
            entities::mobs::hostile::yomotsubi::Yomotsubi::CATEGORY,
            entities::mobs::hostile::yomotsubi::Yomotsubi::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Kakatsumuri",
            entities::mobs::passive::kakatsumuri::Kakatsumuri::LAYERS,
            entities::mobs::passive::kakatsumuri::Kakatsumuri::CATEGORY,
            entities::mobs::passive::kakatsumuri::Kakatsumuri::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Sakuranbo",
            entities::mobs::passive::sakuranbo::Sakuranbo::LAYERS,
            entities::mobs::passive::sakuranbo::Sakuranbo::CATEGORY,
            entities::mobs::passive::sakuranbo::Sakuranbo::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Hashofu",
            entities::mobs::aerial::hashofu::Hashofu::LAYERS,
            entities::mobs::aerial::hashofu::Hashofu::CATEGORY,
            entities::mobs::aerial::hashofu::Hashofu::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Onitsuchi",
            entities::mobs::aerial::onitsuchi::Onitsuchi::LAYERS,
            entities::mobs::aerial::onitsuchi::Onitsuchi::CATEGORY,
            entities::mobs::aerial::onitsuchi::Onitsuchi::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Horncrier",
            entities::mobs::hostile::horncrier::Horncrier::LAYERS,
            entities::mobs::hostile::horncrier::Horncrier::CATEGORY,
            entities::mobs::hostile::horncrier::Horncrier::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Kuongatari",
            entities::mobs::hostile::kuongatari::Kuongatari::LAYERS,
            entities::mobs::hostile::kuongatari::Kuongatari::CATEGORY,
            entities::mobs::hostile::kuongatari::Kuongatari::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Orb Piercer",
            entities::mobs::hostile::orb_piercer::OrbPiercer::LAYERS,
            entities::mobs::hostile::orb_piercer::OrbPiercer::CATEGORY,
            entities::mobs::hostile::orb_piercer::OrbPiercer::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Swarmshocker",
            entities::mobs::hostile::swarmshocker::Swarmshocker::LAYERS,
            entities::mobs::hostile::swarmshocker::Swarmshocker::CATEGORY,
            entities::mobs::hostile::swarmshocker::Swarmshocker::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Tachikatana",
            entities::mobs::hostile::tachikatana::Tachikatana::LAYERS,
            entities::mobs::hostile::tachikatana::Tachikatana::CATEGORY,
            entities::mobs::hostile::tachikatana::Tachikatana::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Uibuta",
            entities::mobs::hostile::uibuta::Uibuta::LAYERS,
            entities::mobs::hostile::uibuta::Uibuta::CATEGORY,
            entities::mobs::hostile::uibuta::Uibuta::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Shroombear",
            entities::mobs::passive::shroombear::Shroombear::LAYERS,
            entities::mobs::passive::shroombear::Shroombear::CATEGORY,
            entities::mobs::passive::shroombear::Shroombear::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Hagamizukin",
            entities::mobs::aquatic::hagamizukin::Hagamizukin::LAYERS,
            entities::mobs::aquatic::hagamizukin::Hagamizukin::CATEGORY,
            entities::mobs::aquatic::hagamizukin::Hagamizukin::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Kazura",
            entities::mobs::aquatic::kazura::Kazura::LAYERS,
            entities::mobs::aquatic::kazura::Kazura::CATEGORY,
            entities::mobs::aquatic::kazura::Kazura::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Makihige",
            entities::mobs::aquatic::makihige::Makihige::LAYERS,
            entities::mobs::aquatic::makihige::Makihige::CATEGORY,
            entities::mobs::aquatic::makihige::Makihige::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Spikewalker",
            entities::mobs::docile::spikewalker::Spikewalker::LAYERS,
            entities::mobs::docile::spikewalker::Spikewalker::CATEGORY,
            entities::mobs::docile::spikewalker::Spikewalker::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Titanjaw",
            entities::mobs::docile::titanjaw::Titanjaw::LAYERS,
            entities::mobs::docile::titanjaw::Titanjaw::CATEGORY,
            entities::mobs::docile::titanjaw::Titanjaw::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Kagi-Tachikiri",
            entities::mobs::aerial::kagi_tachikiri::KagiTachikiri::LAYERS,
            entities::mobs::aerial::kagi_tachikiri::KagiTachikiri::CATEGORY,
            entities::mobs::aerial::kagi_tachikiri::KagiTachikiri::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Chikyuoebi",
            entities::mobs::hostile::chikyuoebi::Chikyuoebi::LAYERS,
            entities::mobs::hostile::chikyuoebi::Chikyuoebi::CATEGORY,
            entities::mobs::hostile::chikyuoebi::Chikyuoebi::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Octoliar",
            entities::mobs::hostile::octoliar::Octoliar::LAYERS,
            entities::mobs::hostile::octoliar::Octoliar::CATEGORY,
            entities::mobs::hostile::octoliar::Octoliar::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Stingerhead",
            entities::mobs::hostile::stingerhead::Stingerhead::LAYERS,
            entities::mobs::hostile::stingerhead::Stingerhead::CATEGORY,
            entities::mobs::hostile::stingerhead::Stingerhead::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Swarmhoarder",
            entities::mobs::hostile::swarmhoarder::Swarmhoarder::LAYERS,
            entities::mobs::hostile::swarmhoarder::Swarmhoarder::CATEGORY,
            entities::mobs::hostile::swarmhoarder::Swarmhoarder::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Spore Manta",
            entities::mobs::aerial::spore_manta::SporeManta::LAYERS,
            entities::mobs::aerial::spore_manta::SporeManta::CATEGORY,
            entities::mobs::aerial::spore_manta::SporeManta::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Virinsipede",
            entities::mobs::hostile::virinsipede::Virinsipede::LAYERS,
            entities::mobs::hostile::virinsipede::Virinsipede::CATEGORY,
            entities::mobs::hostile::virinsipede::Virinsipede::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Shiratsubi",
            entities::mobs::hostile::shiratsubi::Shiratsubi::LAYERS,
            entities::mobs::hostile::shiratsubi::Shiratsubi::CATEGORY,
            entities::mobs::hostile::shiratsubi::Shiratsubi::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Abyssal Snail",
            entities::mobs::passive::abyssal_snail::AbyssalSnail::LAYERS,
            entities::mobs::passive::abyssal_snail::AbyssalSnail::CATEGORY,
            entities::mobs::passive::abyssal_snail::AbyssalSnail::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Ashimite",
            entities::mobs::passive::ashimite::Ashimite::LAYERS,
            entities::mobs::passive::ashimite::Ashimite::CATEGORY,
            entities::mobs::passive::ashimite::Ashimite::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Ikonia",
            entities::mobs::passive::ikonia::Ikonia::LAYERS,
            entities::mobs::passive::ikonia::Ikonia::CATEGORY,
            entities::mobs::passive::ikonia::Ikonia::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Demonfish",
            entities::mobs::aquatic::demonfish::Demonfish::LAYERS,
            entities::mobs::aquatic::demonfish::Demonfish::CATEGORY,
            entities::mobs::aquatic::demonfish::Demonfish::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Edusan",
            entities::mobs::aquatic::edusan::Edusan::LAYERS,
            entities::mobs::aquatic::edusan::Edusan::CATEGORY,
            entities::mobs::aquatic::edusan::Edusan::spawn,
        ),
        entities::mobs::mob_kind::MobKind::of(
            "Hisomukuro",
            entities::mobs::aquatic::hisomukuro::Hisomukuro::LAYERS,
            entities::mobs::aquatic::hisomukuro::Hisomukuro::CATEGORY,
            entities::mobs::aquatic::hisomukuro::Hisomukuro::spawn,
        ),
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
