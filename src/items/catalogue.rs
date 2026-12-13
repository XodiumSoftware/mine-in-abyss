//! Looking up a custom item kind by name, for `/abyss item`.
//!
//! The item kinds are plain constructors spread across `src/items`, with no trait, so this table
//! is the only place that turns a name into one. Adding a kind means adding its entry here as
//! well as its module.
//!
//! Names are stored lowercased and matched case-insensitively, so the spelling in this table has
//! to stay identical to the `TextComponent` its module builds, minus its case. [`names`] is read
//! off this table rather than kept beside it, so a lookup and the listing a misnamed
//! `/abyss item` reports cannot disagree.

use std::future::Future;
use std::pin::Pin;

use pumpkin_plugin_api::wit::pumpkin::plugin::item_stack::ItemStack;

/// The item modules, reached under one short name so each table entry stays on one line.
use crate::items as kinds;

/// One entry of [`ITEMS`]: a lowercased name and the constructor behind it.
struct Item {
    /// The name `/abyss item` matches, lowercased.
    name: &'static str,
    /// The kind's own `stack` constructor.
    stack: fn() -> StackFuture,
}

/// The boxed future an [`Item::stack`] constructor returns.
///
/// Every constructor is `async`, and a plain `fn` pointer cannot carry an `async fn`, so the
/// table stores a function returning a boxed future instead.
type StackFuture = Pin<Box<dyn Future<Output = ItemStack>>>;

/// A kind under `src/items/<group>/<module>.rs`, or `src/items/<module>.rs` without a group.
macro_rules! item {
    ($module:ident, $ty:ident, $name:literal) => {
        Item {
            name: $name,
            stack: || Box::pin(kinds::$module::$ty::stack()),
        }
    };
    ($group:ident, $module:ident, $ty:ident, $name:literal) => {
        Item {
            name: $name,
            stack: || Box::pin(kinds::$group::$module::$ty::stack()),
        }
    };
}

/// Every item kind `/abyss item` accepts, in alphabetical order by name.
///
/// One entry per line: three of the 124 are longer than the line limit, and keeping the
/// table flat is worth more than rewrapping those three.
#[rustfmt::skip]
const ITEMS: &[Item] = &[
    item!(abyssal_snail, abyssal_snail_gunk, AbyssalSnailGunk, "abyssal snail gunk"),
    item!(abyssal_snail, abyssal_snail_shell, AbyssalSnailShell, "abyssal snail shell"),
    item!(ashimite, ashimite_antlers, AshimiteAntlers, "ashimite antlers"),
    item!(ashimite, ashimite_hoof, AshimiteHoof, "ashimite hoof"),
    item!(ashimite, ashimite_meat_raw, AshimiteMeatRaw, "ashimite meat raw"),
    item!(beniguma, beniguma_fur, BenigumaFur, "beniguma fur"),
    item!(billabonk, billabonk_leg_raw, BillabonkLegRaw, "billabonk leg raw"),
    item!(buroguro, buroguro_lantern, BuroguroLantern, "buroguro lantern"),
    item!(buroguro, buroguro_stinger, BuroguroStinger, "buroguro stinger"),
    item!(chikyuoebi, chikyuoebi_raw, ChikyuoebiRaw, "chikyuoebi raw"),
    item!(chimokami, chimokami_fang, ChimokamiFang, "chimokami fang"),
    item!(chimokami, chimokami_tail, ChimokamiTail, "chimokami tail"),
    item!(corpse_weeper, corpse_weeper_eye, CorpseWeeperEye, "corpse weeper eye"),
    item!(corpse_weeper, corpse_weeper_feather, CorpseWeeperFeather, "corpse weeper feather"),
    item!(corpse_weeper, corpse_weeper_meat_raw, CorpseWeeperMeatRaw, "corpse weeper meat raw"),
    item!(cyatoria, cyatoria_drumstick_raw, CyatoriaDrumstickRaw, "cyatoria drumstick raw"),
    item!(cyatoria, cyatoria_feather, CyatoriaFeather, "cyatoria feather"),
    item!(daikonchu, daikonchu_carapace, DaikonchuCarapace, "daikonchu carapace"),
    item!(daikonchu, daikonchu_wing, DaikonchuWing, "daikonchu wing"),
    item!(demonfish, demonfish_raw, DemonfishRaw, "demonfish raw"),
    item!(dosetori, dosetori_bone, DosetoriBone, "dosetori bone"),
    item!(dosetori, dosetori_meat_raw, DosetoriMeatRaw, "dosetori meat raw"),
    item!(dosetori, dosetori_wing, DosetoriWing, "dosetori wing"),
    item!(edusan, edusan_scale, EdusanScale, "edusan scale"),
    item!(edusan, edusan_whisker, EdusanWhisker, "edusan whisker"),
    item!(fuwagi, fuwagi_foot, FuwagiFoot, "fuwagi foot"),
    item!(fuwagi, fuwagi_hide, FuwagiHide, "fuwagi hide"),
    item!(fuwagi, fuwagi_meat_raw, FuwagiMeatRaw, "fuwagi meat raw"),
    item!(giant_hammerbeak, hammerbeak_beak, HammerbeakBeak, "hammerbeak beak"),
    item!(giant_hammerbeak, hammerbeak_egg, HammerbeakEgg, "hammerbeak egg"),
    item!(giant_hammerbeak, hammerbeak_feather, HammerbeakFeather, "hammerbeak feather"),
    item!(giant_hammerbeak, hammerbeak_wing_raw, HammerbeakWingRaw, "hammerbeak wing raw"),
    item!(hagamizukin, hagamizukin_raw, HagamizukinRaw, "hagamizukin raw"),
    item!(hagamizukin, hagamizukin_tooth, HagamizukinTooth, "hagamizukin tooth"),
    item!(hashofu, hashofu_body, HashofuBody, "hashofu body"),
    item!(hashofu, hashofu_eye, HashofuEye, "hashofu eye"),
    item!(hashofu, hashofu_tail_raw, HashofuTailRaw, "hashofu tail raw"),
    item!(headmaster, box_head, BoxHead, "box head"),
    item!(headmaster, chest_head, ChestHead, "chest head"),
    item!(headmaster, furnace_head, FurnaceHead, "furnace head"),
    item!(headmaster, swirly_crate_head, SwirlyCrateHead, "swirly crate head"),
    item!(himushi, himushi_core, HimushiCore, "himushi core"),
    item!(hisoishi, hisoishi_claw, HisoishiClaw, "hisoishi claw"),
    item!(hisoishi, hisoishi_shell, HisoishiShell, "hisoishi shell"),
    item!(hisomukuro, hisomukuro_rib, HisomukuroRib, "hisomukuro rib"),
    item!(horncrier, horncrier_horn, HorncrierHorn, "horncrier horn"),
    item!(ikenosuke, ikenosuke_raw, IkenosukeRaw, "ikenosuke raw"),
    item!(ikonia, ikonia_plate, IkoniaPlate, "ikonia plate"),
    item!(inbyo, inbyo_fur, InbyoFur, "inbyo fur"),
    item!(inbyo, inbyo_meat_raw, InbyoMeatRaw, "inbyo meat raw"),
    item!(kagi_tachikiri, kagi_tachikiri_pincer, KagiTachikiriPincer, "kagi tachikiri pincer"),
    item!(kakatsumuri, kakatsumuri_glowing_tip, KakatsumuriGlowingTip, "kakatsumuri glowing tip"),
    item!(kakatsumuri, kakatsumuri_shell, KakatsumuriShell, "kakatsumuri shell"),
    item!(kazura, kazura_squid_ink_sac, KazuraSquidInkSac, "kazura squid ink sac"),
    item!(kuongatari, cooked_kuongatari_abdomen, CookedKuongatariAbdomen, "cooked kuongatari abdomen"),
    item!(kuongatari, kuongatari_abdomen, KuongatariAbdomen, "kuongatari abdomen"),
    item!(kuongatari, kuongatari_juice, KuongatariJuice, "kuongatari juice"),
    item!(kuongatari, kuongatari_silk, KuongatariSilk, "kuongatari silk"),
    item!(madokajack, madokajack_bone, MadokajackBone, "madokajack bone"),
    item!(madokajack, madokajack_eye, MadokajackEye, "madokajack eye"),
    item!(madokajack, madokajack_poop, MadokajackPoop, "madokajack poop"),
    item!(madokajack, madokajack_scales, MadokajackScales, "madokajack scales"),
    item!(makihige, makihige_ink_sac, MakihigeInkSac, "makihige ink sac"),
    item!(makihige, makihige_shell, MakihigeShell, "makihige shell"),
    item!(makihige, makihige_tentacle, MakihigeTentacle, "makihige tentacle"),
    item!(man_toyer, mantoyer_fur, MantoyerFur, "mantoyer fur"),
    item!(man_toyer, mantoyer_horns, MantoyerHorns, "mantoyer horns"),
    item!(neritantan, neritantan_meat_raw, NeritantanMeatRaw, "neritantan meat raw"),
    item!(octoliar, octoliar_ink_sac, OctoliarInkSac, "octoliar ink sac"),
    item!(octoliar, octoliar_tentacle, OctoliarTentacle, "octoliar tentacle"),
    item!(okibo, okibo_fur, OkiboFur, "okibo fur"),
    item!(okibo, okibo_meat_raw, OkiboMeatRaw, "okibo meat raw"),
    item!(onitsuchi, onitsuchi_egg, OnitsuchiEgg, "onitsuchi egg"),
    item!(onitsuchi, onitsuchi_feather, OnitsuchiFeather, "onitsuchi feather"),
    item!(onitsuchi, onitsuchi_skull, OnitsuchiSkull, "onitsuchi skull"),
    item!(onitsuchi, onitsuchi_wing_raw, OnitsuchiWingRaw, "onitsuchi wing raw"),
    item!(orb_piercer, orb_piercer_face_fragments, OrbPiercerFaceFragments, "orb piercer face fragments"),
    item!(orb_piercer, orb_piercer_spike, OrbPiercerSpike, "orb piercer spike"),
    item!(orthcoin, Orthcoin, "orthcoin"),
    item!(ottobas, ottobas_meat_raw, OttobasMeatRaw, "ottobas meat raw"),
    item!(pete, pot_head, PotHead, "pot head"),
    item!(rinsipede, rinsipede_segments, RinsipedeSegments, "rinsipede segments"),
    item!(rockwalker, rockwalker_mandible, RockwalkerMandible, "rockwalker mandible"),
    item!(rohana, rohana_powder, RohanaPowder, "rohana powder"),
    item!(rohana, rohana_tail, RohanaTail, "rohana tail"),
    item!(sakuranbo, sakuranbo_dust, SakuranboDust, "sakuranbo dust"),
    item!(shiratsubi, shiratsubi_wing, ShiratsubiWing, "shiratsubi wing"),
    item!(shroombear, parasitic_watershrooms, ParasiticWatershrooms, "parasitic watershrooms"),
    item!(shroombear, shroombear_meat_raw, ShroombearMeatRaw, "shroombear meat raw"),
    item!(silkfang, bundle_of_silkfang_silk, BundleOfSilkfangSilk, "bundle of silkfang silk"),
    item!(silkfang, silkfang_eye, SilkfangEye, "silkfang eye"),
    item!(silkfang, silkfang_silk, SilkfangSilk, "silkfang silk"),
    item!(spikewalker, spikewalker_meat, SpikewalkerMeat, "spikewalker meat"),
    item!(spikewalker, spikewalker_spike, SpikewalkerSpike, "spikewalker spike"),
    item!(spiralsquid, spiralsquid_raw, SpiralsquidRaw, "spiralsquid raw"),
    item!(spittleshrub, plant_matter, PlantMatter, "plant matter"),
    item!(spittleshrub, spittleshrub_root, SpittleshrubRoot, "spittleshrub root"),
    item!(splitjaw, splitjaw_gunk, SplitjawGunk, "splitjaw gunk"),
    item!(splitjaw, splitjaw_scales, SplitjawScales, "splitjaw scales"),
    item!(spore_manta, spore_manta_powder, SporeMantaPowder, "spore manta powder"),
    item!(spore_manta, spore_manta_wing, SporeMantaWing, "spore manta wing"),
    item!(squidfly, squidfly_brain_raw, SquidflyBrainRaw, "squidfly brain raw"),
    item!(stinger, stinger_horn, StingerHorn, "stinger horn"),
    item!(stinger, stinger_wing, StingerWing, "stinger wing"),
    item!(stingerhead, stingerhead_eye, StingerheadEye, "stingerhead eye"),
    item!(stingerhead, stingerhead_flesh, StingerheadFlesh, "stingerhead flesh"),
    item!(stingerhead, stingerhead_scale, StingerheadScale, "stingerhead scale"),
    item!(swarmshocker, swarmshocker_charged_powder, SwarmshockerChargedPowder, "swarmshocker charged powder"),
    item!(swarmshocker, swarmshocker_jelly, SwarmshockerJelly, "swarmshocker jelly"),
    item!(tachikatana, tachikatana_claw, TachikatanaClaw, "tachikatana claw"),
    item!(tachikatana, tachikatana_leg, TachikatanaLeg, "tachikatana leg"),
    item!(tachikatana, tachikatana_scale, TachikatanaScale, "tachikatana scale"),
    item!(tesuchi, tesuchi_scales, TesuchiScales, "tesuchi scales"),
    item!(tesuchi, tesuchi_tail, TesuchiTail, "tesuchi tail"),
    item!(titanjaw, titanjaw_pearl, TitanjawPearl, "titanjaw pearl"),
    item!(titanjaw, titanjaw_scale, TitanjawScale, "titanjaw scale"),
    item!(uibuta, uibuta_meat_raw, UibutaMeatRaw, "uibuta meat raw"),
    item!(uibuta, uibuta_tooth, UibutaTooth, "uibuta tooth"),
    item!(virinsipede, virinsipede_antlers, VirinsipedeAntlers, "virinsipede antlers"),
    item!(virinsipede, virinsipede_segments, VirinsipedeSegments, "virinsipede segments"),
    item!(woodcrier, woodcrier_horn, WoodcrierHorn, "woodcrier horn"),
    item!(yomotsubi, yomotsubi_abdomen, YomotsubiAbdomen, "yomotsubi abdomen"),
    item!(yomotsubi, yomotsubi_abdomen_raw, YomotsubiAbdomenRaw, "yomotsubi abdomen raw"),
    item!(yomotsubi, yomotsubi_wing, YomotsubiWing, "yomotsubi wing"),
];

/// Every item name `/abyss item` accepts, read off the table.
///
/// Read from the table each call rather than stored in a second list, so the lookup and the
/// listing a misnamed `/abyss item` reports cannot disagree.
#[must_use]
pub(crate) fn names() -> Vec<&'static str> {
    ITEMS.iter().map(|item| item.name).collect()
}

/// Returns the stack for a custom item called `name`, or `None` if no kind matches.
///
/// The lookup is case-insensitive; everything else has to match exactly. It is `async` because
/// building a stack writes its name, lore and identity to the host.
pub(crate) async fn stack(name: &str) -> Option<ItemStack> {
    let item = ITEMS
        .iter()
        .find(|item| item.name.eq_ignore_ascii_case(name))?;

    Some((item.stack)().await)
}
