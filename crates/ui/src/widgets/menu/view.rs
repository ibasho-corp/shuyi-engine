//! What a [`Menu`](super::Menu) shows, as plain data: its items with their
//! labels and which one is focused, and its widget key, no cells or
//! positions. A screen puts
//! the [`MenuView`] in its own view and its skin paints it
//! ([`super::glyph::paint`] on the cell grid, [`super::text::paint`] in
//! pixels).

use crate::frame::hit::WidgetKey;
use crate::prelude::*;
use crate::text::Label;
use shuyi_assets::image::Picture;

/// The whole menu, as it is this frame.
///
/// Kind 3 of ADR-0039: build it with [`MenuView::new`] and assign the rest.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct MenuView {
    /// The items, top to bottom: all of them, also those scrolled out of
    /// the box.
    pub items: Vec<MenuItemView>,
    /// The first item the box shows (0 unless the menu has scrolled).
    pub first_shown: usize,
    /// How many items the box shows from `first_shown` (all of them unless
    /// the menu scrolls).
    pub shown: usize,
    /// The menu's widget key, under which the skin records its hit areas
    /// ([`GlyphBuffer::hit`](crate::frame::GlyphBuffer::hit)): 0 unless
    /// the menu is [`keyed`](super::Menu::keyed).
    pub widget: WidgetKey,
    /// Whether the menu has its screen's focus: true from
    /// [`Menu::view`](super::Menu::view) and [`MenuView::new`]. A screen
    /// with several widgets sets it false on the menus without the focus
    /// ([`crate::focus`]), and a look then paints their focused item as any
    /// other, with no note, in the same box.
    pub active: bool,
}

impl MenuView {
    /// A view of `items` that shows them all.
    pub fn new(items: Vec<MenuItemView>) -> Self {
        Self {
            shown: items.len(),
            items,
            first_shown: 0,
            widget: WidgetKey::default(),
            active: true,
        }
    }

    /// The items the box shows, top to bottom.
    pub fn shown_items(&self) -> &[MenuItemView] {
        let first = self.first_shown.min(self.items.len());
        let end = (first + self.shown).min(self.items.len());
        &self.items[first..end]
    }

    /// Whether items are scrolled out above the box, so a skin can mark it.
    pub fn more_above(&self) -> bool {
        self.first_shown > 0
    }

    /// Whether items are scrolled out below the box.
    pub fn more_below(&self) -> bool {
        self.first_shown + self.shown < self.items.len()
    }

    /// Whether a look marks `item` as the one with the focus: it is the
    /// focused one, in a menu that is [`active`](Self::active).
    pub(super) const fn marks(&self, item: &MenuItemView) -> bool {
        self.active && item.focused
    }

    /// The note a look shows: the marked item's, if it has one.
    pub(super) fn note(&self) -> Option<&String> {
        self.focused().filter(|i| self.marks(i))?.note.as_ref()
    }

    /// The focused item, if there is one, also in a menu that isn't
    /// [`active`](Self::active).
    pub fn focused(&self) -> Option<&MenuItemView> {
        self.items.iter().find(|i| i.focused)
    }
}

/// One item of a menu.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct MenuItemView {
    /// Its text, as the menu holds it: the skin puts a key in the player's
    /// language when it paints ([`Ctx::label`](crate::Ctx::label)).
    pub label: Label,
    /// The picture left of the label.
    pub picture: Option<Picture>,
    /// Text that follows the label (e.g. why it can't be chosen) and what
    /// it is.
    pub suffix: Option<(String, SuffixKind)>,
    /// What it does, shown under the list while it has the focus.
    pub note: Option<String>,
    /// Whether it can be chosen: a disabled item is dimmed (and skipped by
    /// the cursor, unless the menu browses disabled items).
    pub enabled: bool,
    /// Whether the cursor is on it.
    pub focused: bool,
}

impl MenuItemView {
    /// An item showing `label`, enabled, without the cursor, with nothing
    /// after its label and no note: assign the rest (ADR-0039, kind 3).
    pub fn new(label: Label) -> Self {
        Self {
            label,
            picture: None,
            suffix: None,
            note: None,
            enabled: true,
            focused: false,
        }
    }
}

/// What the text after an item's label is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SuffixKind {
    /// A warning: why the item can't be chosen, or that it is broken.
    Warning,
    /// A detail aside, such as what it costs.
    Aside,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An item a game's skin tests build, through its constructor.
    #[test]
    fn an_item_starts_enabled_without_the_cursor() {
        let literal = MenuItemView {
            label: Label::Text("Load".to_owned()),
            picture: None,
            suffix: None,
            note: None,
            enabled: true,
            focused: false,
        };
        assert_eq!(MenuItemView::new(Label::Text("Load".to_owned())), literal);
    }
}
