//! Looking up a trader kind by name, for `/abyss spawn`.
//!
//! The traders are plain constructors with no trait, so this table is the only place a name
//! becomes one. Adding a trader means adding its entry here as well as its module.
//!
//! Names are stored lowercased and matched case-insensitively, so the spelling has to stay
//! identical to the `TextComponent` its module builds, minus its case (`Boy, Lord of Currency`
//! is written `"boy, lord of currency"` here). [`names`] is read off this table rather than kept
//! beside it, so a lookup and the listing a misnamed `/abyss spawn` reports cannot disagree.

use pumpkin_plugin_api::World;

use crate::entities::entity_builder::SpawnFuture;

/// The trader modules, reached under one short name so each table entry stays on one line.
use crate::entities::villagers as kinds;

/// A trader's spawn constructor, taking the world and a position.
///
/// Returns a boxed future because spawning an entity is `async`; the caller awaits it. A plain
/// `fn` pointer cannot carry an `async fn`, which is also why the table is iterated rather than
/// called directly.
pub(crate) type Spawn = fn(&World, (f64, f64, f64)) -> SpawnFuture<'_>;

/// One entry of [`TRADERS`]: a lowercased name and the constructor behind it.
struct Trader {
    /// The name `/abyss spawn` matches, lowercased.
    name: &'static str,
    /// The kind's own `entity` constructor.
    spawn: Spawn,
}

/// Builds one [`Trader`] entry from a kind's module, type and lowercased name.
macro_rules! trader {
    ($module:ident, $ty:ident, $name:literal) => {
        Trader {
            name: $name,
            spawn: kinds::$module::$ty::entity,
        }
    };
}

/// Every trader kind `/abyss spawn` accepts, in alphabetical order by name.
///
/// Each entry is `trader!(module, Type, "name")`, so the constructor path is written once and
/// fits on a line.
const TRADERS: &[Trader] = &[
    trader!(alistair, Alistair, "alistair, geomancy enjoyer"),
    trader!(benner, Benner, "benner, also lord of currency"),
    trader!(berney, Berney, "berney, enchanter"),
    trader!(bill_bee, BeeBill, "beebill, bee keeper"),
    trader!(bill_bucket, BucketBill, "bucketbill, bucket trader"),
    trader!(bilton, Bilton, "bilton, protector"),
    trader!(bob, Bob, "bob, handyman"),
    trader!(boy, Boy, "boy, lord of currency"),
    trader!(cedric, Cedric, "cedric, cementer"),
    trader!(cress, Cress, "cress, plant lover"),
    trader!(dayne, Dayne, "dayne, storage"),
    trader!(evril, Evril, "evril, void seeker"),
    trader!(frank, Frank, "frank, ocean fanatic"),
    trader!(gael, Gael, "gael, glass master"),
    trader!(hamilton, Hamilton, "hamilton, weaponsmith"),
    trader!(headmaster, Headmaster, "headmaster, the head trader"),
    trader!(heath, Heath, "heath, stone man"),
    trader!(issac, Issac, "issac, the intricate glazer"),
    trader!(jacob, Jacob, "jacob, archer"),
    trader!(jag, Jag, "jag, protector"),
    trader!(jeff, Jeff, "jeff, enchanter"),
    trader!(john, John, "john, wheat dealer"),
    trader!(john_meat, MeatJohn, "john, meat slinger"),
    trader!(larry, Larry, "larry, sculk lord"),
    trader!(mark, Mark, "mark, weaponsmith"),
    trader!(murdock, Murdock, "murdock, mudboy"),
    trader!(nereth, Nereth, "nereth, underworld merchant"),
    trader!(norah, Norah, "norah, the warped"),
    trader!(odroy, Odroy, "odroy, the apothecary"),
    trader!(pete, Pete, "pete, pothead"),
    trader!(quentin, Quentin, "quentin, keen weaver"),
    trader!(robert, Robert, "robert, enchanter"),
    trader!(rutrix, Rutrix, "rutrix, dj"),
    trader!(siggy, Siggy, "siggy, strider"),
    trader!(tags, Tags, "tags, weaponsmith"),
    trader!(veris, Veris, "veris, gem lover"),
];

/// Every trader name `/abyss spawn` accepts, read off the table.
///
/// Read from the table each call rather than stored in a second list, so the lookup and the
/// listing a misnamed `/abyss spawn` reports cannot disagree.
#[must_use]
pub(crate) fn names() -> Vec<&'static str> {
    TRADERS.iter().map(|trader| trader.name).collect()
}

/// Returns the constructor for the trader called `name`, or `None` if no kind matches.
#[must_use]
pub(crate) fn spawn(name: &str) -> Option<Spawn> {
    TRADERS
        .iter()
        .find(|trader| trader.name.eq_ignore_ascii_case(name))
        .map(|trader| trader.spawn)
}
