//! Building a custom item's stack, and the identity written onto it.

use pumpkin_plugin_api::item::ItemStackExt;
use pumpkin_plugin_api::text::TextComponent;
use pumpkin_plugin_api::wit::pumpkin::plugin::item_stack::ItemStack;

use crate::utils::identity::{ITEM_KEY, mark};

/// Builds a custom item's stack property by property.
///
/// `ItemStack`'s setters return nothing, so they cannot be chained; this wraps the ones a
/// kind needs. They are `async` — the name, lore and identity writes are host round trips — so
/// the name and lore the chain records are applied by [`build`](Self::build), which is where
/// the awaiting happens. Nothing is added beyond those calls, so a setter it lacks can be
/// reached through the stack directly.
#[derive(Debug)]
pub(crate) struct ItemBuilder {
    id: u8,
    stack: ItemStack,
    name: Option<TextComponent>,
    lore: Option<Vec<TextComponent>>,
}

impl ItemBuilder {
    /// Starts a stack of the vanilla item named by `base`, claiming `id` as its identity.
    ///
    /// `base` is a plain registry name such as `"gold_nugget"`; the API qualifies it to
    /// `minecraft:`. There is no `Item` enum to pick from, so the name is spelled out.
    ///
    /// The identity is a parameter so a stack cannot be left unmarked. The count is one
    /// because a custom item is a single named thing; a bundle raises its count separately.
    pub(crate) fn of(id: u8, base: &str) -> Self {
        Self {
            id,
            stack: ItemStack::of(base, 1),
            name: None,
            lore: None,
        }
    }

    /// Sets the name shown on the stack.
    #[must_use]
    pub(crate) fn name(mut self, name: TextComponent) -> Self {
        self.name = Some(name);
        self
    }

    /// Replaces the stack's lore with `lines`.
    #[must_use]
    pub(crate) fn lore(mut self, lines: Vec<TextComponent>) -> Self {
        self.lore = Some(lines);
        self
    }

    /// Returns the finished stack, stamped with the identity it was built with.
    ///
    /// Writes the name and lore first, then the identity marker last, so the marker cannot be
    /// disturbed by the styling and a caller receives a finished stack rather than a builder.
    pub(crate) async fn build(self) -> ItemStack {
        if let Some(name) = self.name {
            self.stack.set_custom_name(Some(name)).await;
        }

        if let Some(lines) = self.lore {
            self.stack.set_lore(lines).await;
        }

        mark(&self.stack, ITEM_KEY, self.id).await;
        self.stack
    }
}
