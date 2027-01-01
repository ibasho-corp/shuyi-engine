//! A pop-up menu: a short [`Menu`] that opens beside an anchor (the entry
//! that was clicked, or the pointer), flips to stay in the frame, and
//! closes by a choice, Cancel or a click outside it.
//!
//! A game opens it from its own action, a right-click bound to one or a
//! key on the focused entry, so it is never pointer-only (ADR-0134 §7):
//! the screen calls [`open_at`](PopupMenu::open_at) with the entry's
//! pixels (or [`open_at_hit`](PopupMenu::open_at_hit), or
//! [`open_at_pointer`](PopupMenu::open_at_pointer)) and from then on,
//! while [`is_open`](PopupMenu::is_open), feeds the pop-up the frame's
//! actions and pointer before its own and does nothing else with them.
//! The screen paints it after its own paint
//! ([`glyph::paint`] of [`view`](PopupMenu::view)), so it records its hits
//! last, which win, and the screen below keeps updating beside it.
//!
//! ```
//! use shuyi_assets::keymap::sample::Action;
//! use shuyi_ui::frame::glyph_buffer::Rect;
//! use shuyi_ui::widgets::{MenuItem, Popup, PopupMenu};
//!
//! let mut menu = PopupMenu::new(vec![
//!     MenuItem::new("Use").with_value(1),
//!     MenuItem::new("Drop").with_value(2),
//! ]);
//! assert_eq!(menu.handle(Action::Confirm), None, "closed: nothing");
//! menu.open_at(Rect::new(8, 16, 16, 16));
//! menu.handle(Action::CursorDown);
//! assert_eq!(menu.handle(Action::Confirm), Some(Popup::Chosen(2)));
//! assert!(!menu.is_open(), "a choice closes it");
//! ```

mod contract;
pub mod glyph;

use super::menu::{Menu, MenuEvent, MenuItem, MenuView};
use crate::frame::glyph_buffer::{PxRect, Rect};
use crate::frame::hit::{Hit, WidgetKey};
use crate::input::pointer::PointerInput;
use crate::prelude::*;
use shuyi_assets::keymap::ActionSet;

/// What a pop-up menu reports back to its screen, once, as it closes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Popup<T = ()> {
    /// A row was chosen (a click, or Confirm on the focused one): the
    /// value it stands for.
    Chosen(T),
    /// Cancel, or a click outside the menu: nothing was chosen.
    Closed,
}

/// A [`Menu`] that is closed until it is opened beside an anchor.
///
/// While open, `CursorUp` and `CursorDown` move its focus, `Confirm`
/// chooses the focused row and `Cancel` closes it; the pointer's hover and
/// clicks do the same as in a [`Menu`], and a click anywhere else closes
/// it. Every answer closes it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct PopupMenu<T = ()> {
    menu: Menu<T>,
    /// The pixels it is opened beside, while it is open.
    anchor: Option<PxRect>,
}

impl<T> PopupMenu<T> {
    /// What a pop-up reacts to ([`handle`](Self::handle)), for the screen
    /// that shows it to declare.
    pub const ACTIONS: &[shuyi_assets::keymap::UiAction] = Menu::<T>::ACTIONS;

    /// The item of the hit area covering the whole frame under the
    /// pop-up's widget key: a click on it is a click outside the menu.
    pub const OUTSIDE: u32 = Hit::OUTSIDE;

    /// A closed pop-up of `items`, whose first enabled one has the focus
    /// when it opens.
    pub fn new(items: Vec<MenuItem<T>>) -> Self {
        Self {
            menu: Menu::new(items),
            anchor: None,
        }
    }

    /// The same pop-up recording its hit areas under `key` (0 by
    /// default), so a screen with other widgets tells them apart.
    #[must_use]
    pub fn keyed(mut self, key: WidgetKey) -> Self {
        self.menu = self.menu.keyed(key);
        self
    }

    /// Its widget key ([`keyed`](Self::keyed)).
    pub fn widget(&self) -> WidgetKey {
        self.menu.widget()
    }

    /// Opens it beside `anchor`, in console pixels, with the focus on its
    /// first enabled row. Open already, it moves to the new anchor.
    pub fn open_at(&mut self, anchor: PxRect) {
        let first = self.menu.items().iter().position(|i| i.enabled);
        if let Some(first) = first {
            self.menu = core::mem::replace(&mut self.menu, Menu::new(Vec::new())).focused(first);
        }
        self.anchor = Some(anchor);
    }

    /// Opens it beside the area `hit` (the entry the pointer is over, or
    /// the focused entry's), as [`open_at`](Self::open_at).
    pub fn open_at_hit(&mut self, hit: &Hit) {
        self.open_at(hit.rect);
    }

    /// Opens it at the pointer: beside the one pixel it is on.
    pub fn open_at_pointer(&mut self, pointer: &PointerInput) {
        self.open_at(Rect::new(pointer.at.0, pointer.at.1, 1, 1));
    }

    /// Closes it, with no answer.
    pub fn close(&mut self) {
        self.anchor = None;
    }

    /// Whether it is open. A screen checks it before the frame's input
    /// and gives the pop-up all of it while it is: a click outside is
    /// then the pop-up's, and never reaches the screen below.
    pub fn is_open(&self) -> bool {
        self.anchor.is_some()
    }

    /// The items, in order.
    pub fn items(&self) -> &[MenuItem<T>] {
        self.menu.items()
    }

    /// Handles one action while open ([`Menu::handle`]): `Confirm` on an
    /// enabled row answers [`Popup::Chosen`] and `Cancel`
    /// [`Popup::Closed`], each closing it. Closed, it ignores everything.
    pub fn handle<A: ActionSet>(&mut self, action: A) -> Option<Popup<T>>
    where
        T: Clone,
    {
        if !self.is_open() {
            return None;
        }
        let event = self.menu.handle(action);
        self.answer(event)
    }

    /// Takes this frame's pointer while open ([`Menu::point`]): a click
    /// on a row answers [`Popup::Chosen`], and a click outside the menu
    /// [`Popup::Closed`], each closing it. A click on its border does
    /// nothing. Closed, it ignores everything.
    pub fn point(&mut self, pointer: Option<&PointerInput>) -> Option<Popup<T>>
    where
        T: Clone,
    {
        if !self.is_open() {
            return None;
        }
        if self.clicked_outside(pointer) {
            self.close();
            return Some(Popup::Closed);
        }
        let event = self.menu.point(pointer);
        self.answer(event)
    }

    /// Whether `pointer` clicked outside the menu.
    fn clicked_outside(&self, pointer: Option<&PointerInput>) -> bool {
        pointer
            .and_then(|p| p.clicked)
            .is_some_and(|h| h.widget == self.widget() && h.item == Self::OUTSIDE)
    }

    /// The answer of the inner menu as the pop-up's, closing on one.
    fn answer(&mut self, event: Option<MenuEvent<T>>) -> Option<Popup<T>> {
        let popup = match event? {
            MenuEvent::Chosen(value) => Popup::Chosen(value),
            MenuEvent::Cancelled => Popup::Closed,
        };
        self.close();
        Some(popup)
    }

    /// What it shows: nothing while closed.
    pub fn view(&self) -> Option<PopupView> {
        Some(PopupView {
            menu: self.menu.view(),
            anchor: self.anchor?,
        })
    }
}

/// An open pop-up menu, as plain data: its rows and the pixels it opens
/// beside. A skin places it ([`place_beside`]) and paints it.
///
/// Kind 3 of ADR-0039: build it with [`PopupView::new`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct PopupView {
    /// The menu's rows and focus, under the pop-up's widget key.
    pub menu: MenuView,
    /// The pixels it opens beside.
    pub anchor: PxRect,
}

impl PopupView {
    /// A pop-up of `menu` opening beside `anchor`.
    pub fn new(menu: MenuView, anchor: PxRect) -> Self {
        Self { menu, anchor }
    }
}

/// Where a box of `size` (width, height) goes beside `anchor`, in a frame
/// of `frame` (width, height), all in one unit (cells, for the glyph
/// look): its top-left corner.
///
/// Each axis is placed alone. The box goes after the anchor (to its right,
/// below it) when it fits there, else before it (to its left, above it),
/// else it is clamped into the frame (as it is when the anchor itself is
/// outside it): it touches the anchor's corner, and
/// when a side fits neither way, it keeps inside the frame and may cover
/// the anchor. A box bigger than the frame sits at 0.
pub fn place_beside(anchor: Rect, size: (i32, i32), frame: (i32, i32)) -> (i32, i32) {
    (
        axis(anchor.x, anchor.w, size.0, frame.0),
        axis(anchor.y, anchor.h, size.1, frame.1),
    )
}

/// [`place_beside`] on one axis: the anchor spans `start` for `len`.
fn axis(start: i32, len: i32, size: i32, frame: i32) -> i32 {
    let after = start.saturating_add(len);
    if after >= 0 && after.saturating_add(size) <= frame {
        after
    } else if start <= frame && start.saturating_sub(size) >= 0 {
        start - size
    } else {
        after.min(frame.saturating_sub(size)).max(0)
    }
}

#[cfg(test)]
mod tests;
