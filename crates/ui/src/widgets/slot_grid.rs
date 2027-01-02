//! A slot grid: a long list of one-cell entries laid out in columns, as an
//! inventory, a chest or a card collection is, of which only the rows in
//! view are asked for, painted and hit.
//!
//! The grid owns no slots. The screen tells it the list with
//! [`arrange`](SlotGrid::arrange) (how many entries, each one's key, which
//! to show and in what order), and hands [`view`](SlotGrid::view) a
//! function that says what one slot shows ([`SlotView`]). It is called for
//! the slots in view alone, so a frame costs the same however long the list
//! is; `arrange` reads the whole list, so call it when the list, the filter
//! or the order changes, not every frame. The focus stays on the entry of
//! the same key through each.
//!
//! The keys and a pad move the focus by one slot with the keymap's repeat,
//! stopping at the edges. The wheel scrolls one row a notch, a click
//! chooses, and the focus is always in view. [`glyph::paint`] draws the
//! view, and [`with_slots`](SlotGrid::with_slots) makes the grid a
//! [`Widget`](super::Widget).
//!
//! ```
//! use shuyi_assets::keymap::sample::Action;
//! use shuyi_ui::widgets::{Size, SlotGrid, SlotView};
//!
//! // Slots of 6 x 3 cells in a room of 25 x 6: 4 columns, 2 rows.
//! let mut grid = SlotGrid::new(Size { w: 6, h: 3 }, Size { w: 25, h: 6 });
//! let counts = [3, 0, 12, 7, 1];
//! // The entries there are some of, the most first; each is its own key.
//! grid.arrange(counts.len(), |i| i, |i| counts[i] > 0, |i| u32::MAX - counts[i]);
//! let slot = |i: usize| {
//!     let mut slot = SlotView::new();
//!     slot.count = counts[i].to_string();
//!     slot
//! };
//! assert_eq!(grid.focus(), Some(2));
//! grid.handle(Action::CursorRight, slot);
//! assert_eq!(grid.focus(), Some(3));
//! assert_eq!(grid.view(slot).slots.len(), 4);
//! let chosen = grid.handle(Action::Confirm, slot);
//! assert_eq!(chosen.map(|press| press.value), Some(3));
//! ```

mod contract;
pub mod glyph;
#[cfg(test)]
mod tests;

pub use contract::Slotted;

use core::ops::Range;

use shuyi_assets::image::Picture;
use shuyi_assets::keymap::{ActionSet, UiAction};
use shuyi_core::Dir;

use super::contract::Size;
use super::grid_cursor::GridCursor;
use super::press::Press;
use super::scroll_bar::{ScrollBar, ScrollBarView};
use crate::frame::color::EngineColor;
use crate::frame::hit::{WidgetKey, grid_cell};
use crate::input::pointer::{ActionBits, PointerInput};
use crate::prelude::*;

/// What one slot shows, as plain data.
///
/// Kind 3 of ADR-0039: start from [`SlotView::new`] and assign what differs.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct SlotView {
    /// Centred in the slot, at its own size.
    pub picture: Option<Picture>,
    /// How many there are, say: on the slot's last row, at the right.
    pub count: String,
    /// A short mark (`new`, a level): on the slot's first row, at the
    /// right.
    pub badge: String,
    /// The role of the slot's background, if not the panel's: a rarity,
    /// say.
    pub tint: Option<EngineColor>,
    /// Marked by the screen, apart from the focus: a border around the slot.
    pub selected: bool,
    /// A disabled slot is drawn dim and can't be chosen; the focus still
    /// stops on it.
    pub enabled: bool,
}

impl SlotView {
    /// An empty, enabled slot.
    pub const fn new() -> Self {
        Self {
            picture: None,
            count: String::new(),
            badge: String::new(),
            tint: None,
            selected: false,
            enabled: true,
        }
    }
}

impl Default for SlotView {
    fn default() -> Self {
        Self::new()
    }
}

/// A slot in view and where it is.
///
/// Kind 3 of ADR-0039: build it with [`ShownSlot::new`] and assign the rest.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ShownSlot {
    /// Its row among all the grid's rows, the first 0.
    pub row: usize,
    /// Its column.
    pub col: usize,
    /// Whether the focus is on it.
    pub focused: bool,
    /// What it shows.
    pub slot: SlotView,
}

impl ShownSlot {
    /// `slot` at the first row and column, without the focus.
    pub const fn new(slot: SlotView) -> Self {
        Self {
            row: 0,
            col: 0,
            focused: false,
            slot,
        }
    }
}

/// What a slot grid shows, as plain data: the slots in view alone.
///
/// Kind 4 of ADR-0039: build it with [`SlotGridView::new`] and assign the
/// rest.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct SlotGridView {
    /// The cells of one slot.
    pub slot: Size,
    /// The cells of the grid: its scroll marks or bar are in the last
    /// column.
    pub room: Size,
    /// The rows in view, of [`rows`](Self::rows).
    pub shown: Range<usize>,
    /// All the grid's rows.
    pub rows: usize,
    /// The slots in view, row by row.
    pub slots: Vec<ShownSlot>,
    /// The scroll bar, for a grid [`with_bar`](SlotGrid::with_bar).
    pub bar: Option<ScrollBarView>,
    /// The widget key its hit areas are recorded under.
    pub widget: WidgetKey,
}

impl SlotGridView {
    /// An empty grid of `room` cells, in slots of `slot` cells.
    pub const fn new(slot: Size, room: Size) -> Self {
        Self {
            slot,
            room,
            shown: 0..0,
            rows: 0,
            slots: Vec::new(),
            bar: None,
            widget: WidgetKey(0),
        }
    }
}

/// A focus and a scroll over a long list of one-cell entries, each told
/// from the others by a key of type `K`. See [the module](self).
///
/// An entry is named by its index, the one the screen's functions take; its
/// place in the grid is where the filter and the order put it.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct SlotGrid<K = usize> {
    slot: Size,
    room: Size,
    /// The shown entries' indices and keys, in the grid's order.
    shown: Vec<(usize, K)>,
    cursor: GridCursor,
    bar: Option<ScrollBar>,
    widget: WidgetKey,
}

impl<K: Clone + Eq> SlotGrid<K> {
    /// What a slot grid reacts to ([`handle`](Self::handle)), for the screen
    /// that shows it to declare
    /// ([`Screen::actions`](crate::screen::Screen::actions)).
    pub const ACTIONS: &[UiAction] = &[
        UiAction::Up,
        UiAction::Down,
        UiAction::Left,
        UiAction::Right,
        UiAction::Confirm,
    ];

    /// An empty grid of slots `slot` cells each in `room` cells: as many
    /// columns as fit beside the column of the scroll marks, and as many
    /// rows as fit. At least one of each, which isn't painted where it
    /// doesn't fit.
    pub fn new(slot: Size, room: Size) -> Self {
        let slot = Size {
            w: slot.w.max(1),
            h: slot.h.max(1),
        };
        Self {
            slot,
            room,
            shown: Vec::new(),
            cursor: GridCursor::new(Vec::new()),
            bar: None,
            widget: WidgetKey::default(),
        }
    }

    /// The same grid under the widget key `key` (0 by default).
    #[must_use]
    pub fn keyed(mut self, key: WidgetKey) -> Self {
        self.widget = key;
        if self.bar.is_some() {
            self = self.with_bar();
        }
        self
    }

    /// The same grid with a [`ScrollBar`] in its last column, in place of
    /// the scroll marks. The bar's hit areas are under the grid's key with
    /// its top bit flipped, which no other widget of the screen may use.
    #[must_use]
    pub fn with_bar(mut self) -> Self {
        let key = WidgetKey(self.widget.0 ^ 0x8000);
        self.bar = Some(ScrollBar::new(0).keyed(key));
        self.follow();
        self
    }

    /// Its widget key.
    pub fn widget(&self) -> WidgetKey {
        self.widget
    }

    /// Takes the list: entries `0..len`, entry `i` known by `key(i)`, shown
    /// if `keep(i)`, in the order of `order(i)` (equal ones as they come).
    /// The focus stays on the entry of the key it had; if that one isn't
    /// shown, it stays at its place in the grid, or on the last slot.
    pub fn arrange<S: Ord>(
        &mut self,
        len: usize,
        key: impl Fn(usize) -> K,
        keep: impl Fn(usize) -> bool,
        order: impl Fn(usize) -> S,
    ) {
        let place = self.place();
        let focused = self.focused_key().cloned();
        let mut indices: Vec<usize> = (0..len).filter(|&i| keep(i)).collect();
        indices.sort_by_cached_key(|&i| order(i));
        self.shown = indices.into_iter().map(|i| (i, key(i))).collect();
        let same = focused.and_then(|k| self.shown.iter().position(|(_, o)| *o == k));
        self.lay_out(same.unwrap_or(place));
    }

    /// Gives it the cells it is painted in, after they changed. The focus
    /// stays on its entry.
    pub fn set_room(&mut self, room: Size) {
        let place = self.place();
        self.room = room;
        self.lay_out(place);
    }

    /// The columns of slots.
    pub fn columns(&self) -> usize {
        fit(self.room.w.saturating_sub(1), self.slot.w)
    }

    /// The rows of slots the room shows at once.
    pub fn rows_shown(&self) -> usize {
        fit(self.room.h, self.slot.h)
    }

    /// The rows in view.
    pub fn shown_rows(&self) -> Range<usize> {
        let rows = self.cursor.widths().len();
        let first = self.cursor.first_shown().min(rows);
        first..rows.min(first + self.rows_shown())
    }

    /// The index of the focused entry, `None` while none is shown.
    pub fn focus(&self) -> Option<usize> {
        self.shown.get(self.place()).map(|(index, _)| *index)
    }

    /// The key of the focused entry.
    pub fn focused_key(&self) -> Option<&K> {
        self.shown.get(self.place()).map(|(_, key)| key)
    }

    /// Handles one action, by what the game [takes it for](ActionSet::ui):
    /// [`UiAction::Up`], [`Down`](UiAction::Down), [`Left`](UiAction::Left)
    /// and [`Right`](UiAction::Right) move the focus by one slot, stopping
    /// at the edges, and [`UiAction::Confirm`] chooses the focused entry if
    /// `slot` says it is enabled: its index.
    pub fn handle<A: ActionSet>(
        &mut self,
        action: A,
        slot: impl Fn(usize) -> SlotView,
    ) -> Option<Press<usize>> {
        let dir = match action.ui()? {
            UiAction::Up => Dir::Up,
            UiAction::Down => Dir::Down,
            UiAction::Left => Dir::Left,
            UiAction::Right => Dir::Right,
            UiAction::Confirm => return self.chosen(slot, ActionBits::EMPTY),
            _ => return None,
        };
        if self.cursor.step(dir, false, |_, _| true) {
            self.follow();
        }
        None
    }

    /// Takes this frame's pointer
    /// ([`FrameInput::pointer`](crate::input::FrameInput::pointer)), beside
    /// the actions: a pointer that moved over a slot takes the focus there,
    /// the wheel over the grid scrolls one row a notch, and a click chooses
    /// an enabled slot, with the actions held as its press went down
    /// ([`Press::held`]): a shift-click has the game's Shift-like action
    /// among them.
    pub fn point(
        &mut self,
        pointer: Option<&PointerInput>,
        slot: impl Fn(usize) -> SlotView,
    ) -> Option<Press<usize>> {
        let moved = self.bar.as_mut().and_then(|bar| bar.point(pointer));
        if let Some(first) = moved {
            let by = i64::try_from(first).unwrap_or(i64::MAX)
                - i64::try_from(self.shown_rows().start).unwrap_or(i64::MAX);
            let by = i32::try_from(by).unwrap_or(if by > 0 { i32::MAX } else { i32::MIN });
            self.scroll(by);
        }
        let pointer = pointer?;
        if let Some((row, col)) = self.cell(pointer.clicked) {
            self.put(row, col);
            return self.chosen(slot, pointer.held);
        }
        if pointer.moved
            && let Some((row, col)) = self.cell(pointer.over)
        {
            self.put(row, col);
        }
        if pointer.wheel != 0 && pointer.over.is_some_and(|h| h.widget == self.widget) {
            self.scroll(pointer.wheel.saturating_neg());
        }
        None
    }

    /// What it shows: `slot` is asked for each entry in view, and no other.
    pub fn view(&self, slot: impl Fn(usize) -> SlotView) -> SlotGridView {
        let mut view = SlotGridView::new(self.slot, self.room);
        view.widget = self.widget;
        view.rows = self.cursor.widths().len();
        view.shown = self.shown_rows();
        view.bar = self.bar.as_ref().map(|bar| bar.view(self.room.h));
        let (cols, focus) = (self.columns(), self.place());
        let first = view.shown.start * cols;
        let end = self.shown.len().min(view.shown.end * cols);
        view.slots = (first..end)
            .map(|place| {
                let slot = slot(self.shown[place].0);
                let mut shown = ShownSlot::new(slot);
                (shown.row, shown.col) = (place / cols, place % cols);
                shown.focused = place == focus;
                shown
            })
            .collect();
        view
    }

    /// The focused place in the grid's order.
    fn place(&self) -> usize {
        let (row, col) = self.cursor.focus();
        row * self.columns() + col
    }

    /// The row and column of the slot of this grid at `hit`.
    fn cell(&self, hit: Option<crate::frame::hit::Hit>) -> Option<(usize, usize)> {
        let hit = hit.filter(|h| h.widget == self.widget)?;
        let (row, col) = grid_cell(hit.item)?;
        (row * self.columns() + col < self.shown.len()).then_some((row, col))
    }

    fn put(&mut self, row: usize, col: usize) {
        self.cursor.set_focus(row, col);
        self.follow();
    }

    /// Rows of the entries shown, the focus at `place` or the last one.
    fn lay_out(&mut self, place: usize) {
        let (len, cols) = (self.shown.len(), self.columns());
        let widths = (0..len.div_ceil(cols))
            .map(|row| cols.min(len - row * cols))
            .collect();
        self.cursor.set_widths(widths);
        let place = place.min(len.saturating_sub(1));
        self.put(place / cols, place % cols);
    }

    fn scroll(&mut self, rows: i32) {
        if self.cursor.scroll_by(rows, self.rows_shown()) {
            self.follow();
        }
    }

    /// Keeps the window on the focus, and the bar on the window.
    fn follow(&mut self) {
        let rows = self.rows_shown();
        let first = self.cursor.window(rows).start;
        if let Some(bar) = &mut self.bar {
            bar.set_rows(self.cursor.widths().len(), rows);
            bar.set_first(first);
        }
    }

    /// A press of the focused entry, if it is enabled.
    fn chosen(&self, slot: impl Fn(usize) -> SlotView, held: ActionBits) -> Option<Press<usize>> {
        let index = self.focus()?;
        slot(index).enabled.then(|| {
            let mut press = Press::new(index);
            press.held = held;
            press
        })
    }
}

/// The whole slots of `size` cells in `room`, at least one.
fn fit(room: i32, size: i32) -> usize {
    usize::try_from(room / size).unwrap_or(0).max(1)
}
