//! A scroll bar: a column with an arrow at each end, a track and a thumb,
//! which says how long a list is and where the player is in it, and moves
//! it by the pointer alone.
//!
//! The bar owns no list. The screen keeps a [`ScrollBar`], gives it the
//! list's numbers each frame ([`set_rows`](ScrollBar::set_rows) and
//! [`with_first`](ScrollBar::with_first)), hands it the pointer
//! ([`ScrollBar::point`]) and scrolls its list to the first row that
//! comes back. [`glyph::paint`] draws [`ScrollBar::view`] in one column.
//! The bar takes no keys and no focus: the list beside it keeps both.
//!
//! - A click on an arrow steps one row.
//! - A click on the track pages by the rows shown, towards the click.
//! - A press on the thumb drags it, and the first row follows the
//!   pointer's row until the release.
//! - The wheel over the bar scrolls one row a notch.
//! - A press held on an arrow or on the track repeats
//!   ([`PointerInput::repeats`]).
//!
//! ```
//! use shuyi_ui::widgets::ScrollBar;
//!
//! // 100 rows, 10 of them shown, in a column 10 cells high.
//! let bar = ScrollBar::new(100).with_shown(10).with_first(90);
//! let view = bar.view(10);
//! assert_eq!((view.track, view.thumb, view.len), (8, 7, 1));
//! assert!(view.up && !view.down);
//! ```

mod contract;
pub mod glyph;

use crate::frame::glyph_buffer::PxRect;
use crate::frame::hit::{Hit, WidgetKey};
use crate::input::pointer::PointerInput;

/// A part of a scroll bar, from its top: what a hit area of it stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ScrollPart {
    /// The arrow to earlier rows.
    Up,
    /// The track above the thumb.
    Above,
    /// The thumb.
    Thumb,
    /// The track below the thumb.
    Below,
    /// The arrow to later rows.
    Down,
}

impl ScrollPart {
    const ALL: [Self; 5] = [Self::Up, Self::Above, Self::Thumb, Self::Below, Self::Down];
    /// The low bits of a hit's item that say the part; the rest is the
    /// track's length, which a drag needs.
    const BITS: u32 = 3;

    fn item(self, track: usize) -> u32 {
        let part = Self::ALL.iter().position(|&p| p == self).unwrap_or(0);
        let track = u32::try_from(track)
            .unwrap_or(u32::MAX)
            .min((u32::MAX >> Self::BITS) - 1);
        (track << Self::BITS) | u32::try_from(part).unwrap_or(0)
    }

    /// The part and the track's length `item` stands for.
    fn of(item: u32) -> Option<(Self, usize)> {
        let part = usize::try_from(item & ((1 << Self::BITS) - 1)).ok()?;
        let track = usize::try_from(item >> Self::BITS).ok()?;
        Some((*Self::ALL.get(part)?, track))
    }
}

/// A scroll bar as plain data: where its thumb is, and what can be done
/// with it.
///
/// Kind 4 of ADR-0039: build it with [`ScrollBarView::new`] and assign the
/// rest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is its own state: a widget can be in any mix of them"
)]
pub struct ScrollBarView {
    /// The cells of the track, between the arrows.
    pub track: usize,
    /// The thumb's first cell, from the track's top.
    pub thumb: usize,
    /// The thumb's length in cells; 0 for no thumb, when every row shows.
    pub len: usize,
    /// Whether rows are hidden above: the up arrow can move.
    pub up: bool,
    /// Whether rows are hidden below: the down arrow can move.
    pub down: bool,
    /// The pointer is over the thumb.
    pub hover: bool,
    /// The thumb is held.
    pub held: bool,
    /// The widget key its hit areas are recorded under.
    pub widget: WidgetKey,
}

impl ScrollBarView {
    /// A bar of `track` cells with every row showing: a track alone.
    pub const fn new(track: usize) -> Self {
        Self {
            track,
            thumb: 0,
            len: 0,
            up: false,
            down: false,
            hover: false,
            held: false,
            widget: WidgetKey(0),
        }
    }

    /// The hit area that makes the console pixels `rect` this bar's
    /// `part`, for a skin of its own. Record the thumb's over its own
    /// [`len`](Self::len) cells, and none for a bar with no thumb.
    pub fn hit(&self, part: ScrollPart, rect: PxRect) -> Hit {
        Hit::new(rect, self.widget, part.item(self.track))
    }
}

/// A press held on the thumb.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Drag {
    /// The pixel row the track starts at.
    top: i32,
    /// The pixels of a cell.
    cell: i32,
    /// The thumb's cell the press began on.
    grab: i32,
    /// The track's cell the press began on.
    from: i32,
    /// The cells of the track.
    track: usize,
    /// Whether the pointer has left the cell it pressed: until then the
    /// list doesn't move.
    moved: bool,
}

/// A scroll bar over `total` rows, `shown` of which show from the
/// [`first`](Self::first).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ScrollBar {
    total: usize,
    shown: usize,
    first: usize,
    widget: WidgetKey,
    hover: bool,
    drag: Option<Drag>,
}

impl ScrollBar {
    /// A bar over `total` rows, none of them shown yet, from the first:
    /// say how many show [`with_shown`](Self::with_shown).
    pub fn new(total: usize) -> Self {
        Self {
            total,
            shown: 0,
            first: 0,
            widget: WidgetKey::default(),
            hover: false,
            drag: None,
        }
    }

    /// The same bar with `shown` of its rows showing.
    #[must_use]
    pub fn with_shown(mut self, shown: usize) -> Self {
        self.set_rows(self.total, shown);
        self
    }

    /// The same bar with `first` the first row shown, at most
    /// `total - shown`.
    #[must_use]
    pub fn with_first(mut self, first: usize) -> Self {
        self.set_first(first);
        self
    }

    /// The same bar under the widget key `key` (0 by default).
    #[must_use]
    pub fn keyed(mut self, key: WidgetKey) -> Self {
        self.widget = key;
        self
    }

    /// Gives it the list's numbers, keeping the first row in range.
    pub fn set_rows(&mut self, total: usize, shown: usize) {
        (self.total, self.shown) = (total, shown);
        self.set_first(self.first);
    }

    /// Sets the first row shown, at most `total - shown`.
    pub fn set_first(&mut self, first: usize) {
        self.first = first.min(self.hidden());
    }

    /// The first row shown.
    pub fn first(&self) -> usize {
        self.first
    }

    /// Its widget key.
    pub fn widget(&self) -> WidgetKey {
        self.widget
    }

    /// The rows that don't show.
    fn hidden(&self) -> usize {
        self.total.saturating_sub(self.shown)
    }

    /// The thumb's length in a track of `track` cells: its share of the
    /// rows, rounded up, at least one cell.
    fn thumb_len(&self, track: usize) -> usize {
        if self.hidden() == 0 || track == 0 {
            return 0;
        }
        let len = wide(track)
            .saturating_mul(wide(self.shown))
            .div_ceil(wide(self.total));
        narrow(len).clamp(1, track)
    }

    /// The thumb's first cell, rounded up so that it undoes a drag's
    /// rounding down.
    fn thumb_at(&self, track: usize) -> usize {
        let hidden = self.hidden();
        if hidden == 0 {
            return 0;
        }
        let steps = track - self.thumb_len(track);
        narrow(
            wide(self.first)
                .saturating_mul(wide(steps))
                .div_ceil(wide(hidden)),
        )
    }

    /// The first row a thumb dragged to the track's cell `thumb` gives.
    fn first_at(&self, track: usize, thumb: usize) -> usize {
        let steps = track - self.thumb_len(track);
        if steps == 0 {
            return 0;
        }
        let first = wide(thumb).saturating_mul(wide(self.hidden())) / wide(steps);
        narrow(first).min(self.hidden())
    }

    /// What it shows in a column `height` cells high: the two arrows and
    /// the track between them. Lower than 3 cells, it is a track alone.
    pub fn view(&self, height: i32) -> ScrollBarView {
        let height = usize::try_from(height).unwrap_or(0);
        let mut view = ScrollBarView::new(height);
        view.widget = self.widget;
        if height < 3 || self.hidden() == 0 {
            return view;
        }
        view.track = height - 2;
        view.len = self.thumb_len(view.track);
        view.thumb = self.thumb_at(view.track);
        view.up = self.first > 0;
        view.down = self.first < self.hidden();
        view.hover = self.hover;
        view.held = self.drag.is_some();
        view
    }

    /// Takes this frame's pointer (`None`: there is none), and returns the
    /// new first row if it moved.
    pub fn point(&mut self, pointer: Option<&PointerInput>) -> Option<usize> {
        let Some(pointer) = pointer else {
            (self.hover, self.drag) = (false, None);
            return None;
        };
        let before = self.first;
        let over = pointer
            .over
            .filter(|hit| hit.widget == self.widget && self.hidden() > 0)
            .and_then(|hit| Some((hit, ScrollPart::of(hit.item)?)));
        self.hover = matches!(over, Some((_, (ScrollPart::Thumb, _))));
        if pointer.pressed {
            self.drag = None;
        }
        if let Some((hit, (part, track))) = over {
            let notches = usize::try_from(pointer.wheel.unsigned_abs()).unwrap_or(usize::MAX);
            if pointer.wheel > 0 {
                self.set_first(self.first.saturating_sub(notches));
            } else {
                self.set_first(self.first.saturating_add(notches));
            }
            let times = usize::from(pointer.pressed) + usize::from(pointer.repeats);
            match part {
                ScrollPart::Up => self.set_first(self.first.saturating_sub(times)),
                ScrollPart::Down => self.set_first(self.first.saturating_add(times)),
                ScrollPart::Above => {
                    let by = times.saturating_mul(self.shown);
                    self.set_first(self.first.saturating_sub(by));
                }
                ScrollPart::Below => {
                    let by = times.saturating_mul(self.shown);
                    self.set_first(self.first.saturating_add(by));
                }
                ScrollPart::Thumb if pointer.pressed => {
                    self.drag = self.grab(hit, track, pointer.down_at.unwrap_or(pointer.at));
                }
                ScrollPart::Thumb => {}
            }
        }
        self.follow(pointer.at.1);
        if !pointer.pressed && (pointer.released || pointer.down_at.is_none()) {
            self.drag = None;
        }
        (self.first != before).then_some(self.first)
    }

    /// The drag a press at `at` on the thumb's `hit` begins.
    fn grab(&self, hit: Hit, track: usize, at: (i32, i32)) -> Option<Drag> {
        let len = i32::try_from(self.thumb_len(track)).ok()?;
        let cell = hit.rect.h.checked_div(len)?.max(1);
        let thumb = i32::try_from(self.thumb_at(track)).ok()?;
        let grab = (at.1 - hit.rect.y).div_euclid(cell);
        Some(Drag {
            top: hit.rect.y - thumb.saturating_mul(cell),
            cell,
            grab,
            from: thumb.saturating_add(grab),
            track,
            moved: false,
        })
    }

    /// Moves the list with the thumb held, the pointer on the pixel row
    /// `y`.
    fn follow(&mut self, y: i32) {
        let Some(mut drag) = self.drag else {
            return;
        };
        let row = y.saturating_sub(drag.top).div_euclid(drag.cell);
        drag.moved |= row != drag.from;
        self.drag = Some(drag);
        if drag.moved {
            let steps = drag.track - self.thumb_len(drag.track);
            let thumb = usize::try_from(row.saturating_sub(drag.grab)).unwrap_or(0);
            let thumb = thumb.min(steps);
            // A thumb already there keeps its row: many rows share a cell.
            if thumb != self.thumb_at(drag.track) || thumb == steps {
                self.set_first(self.first_at(drag.track, thumb));
            }
        }
    }
}

/// `n` in 64 bits, where a long list's products can't overflow.
fn wide(n: usize) -> u64 {
    u64::try_from(n).unwrap_or(u64::MAX)
}

fn narrow(n: u64) -> usize {
    usize::try_from(n).unwrap_or(usize::MAX)
}

#[cfg(test)]
mod tests;
