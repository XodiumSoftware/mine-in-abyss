//! Writing and reading the identity marker a custom entity or item carries.
//!
//! Custom entities and items are vanilla ones wearing an identity: the API has no way to
//! register a type, so an `Entity` or `ItemStack` is spawned from a plain vanilla base and a
//! signed byte under [`PLUGIN_ID`] records which kind it is. That byte space is shared between
//! mobs, traders and items, and [`mark`]'s `id` argument is the only thing that distinguishes
//! them.
//!
//! The two holders share this code because the marker format is one invariant, not two: a fix
//! or a format change made in one place must reach the other. They differ only in the key, so a
//! caller passes [`ENTITY_KEY`] or [`ITEM_KEY`] rather than this module guessing from the type.

use pumpkin_plugin_api::persistent_data::PersistentDataHolder;

use crate::PLUGIN_ID;

/// Key under which a custom entity's identity is stored.
pub(crate) const ENTITY_KEY: &str = "entity";

/// Key under which a custom item's identity is stored.
pub(crate) const ITEM_KEY: &str = "item";

/// Records that `holder` is a custom kind `id`, under `key`.
///
/// The byte is signed, so an id above `127` is silently not written rather than wrapped onto
/// another kind. That is deliberate: a kind past the limit should fail visibly (it never gets
/// marked, so it can never be read back) rather than impersonate kind `id - 128`.
pub(crate) async fn mark<H: PersistentDataHolder>(holder: &H, key: &str, id: u8) {
    if let Ok(id) = i8::try_from(id) {
        holder.set_byte(PLUGIN_ID, key, id).await;
    }
}

/// Returns the identifier recorded under `key` on `holder`, if it is a custom kind.
///
/// `None` means this plugin did not create it, so a handler must not assume every entity or
/// stack is custom.
#[expect(dead_code, reason = "no handler reads an identity yet")]
#[must_use]
pub(crate) async fn id_of<H: PersistentDataHolder>(holder: &H, key: &str) -> Option<u8> {
    holder
        .get_byte(PLUGIN_ID, key)
        .await
        .and_then(|id| u8::try_from(id).ok())
}
