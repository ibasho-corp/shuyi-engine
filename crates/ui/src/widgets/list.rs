//! A cursor over a list: the focus that moves up and down `n` rows, and
//! the window of rows a box shows when the list is longer than the box.
//!
//! The [`Menu`](super::Menu) keeps its focus in one; a screen with its own
//! list (a shop, a level select, a save list) keeps one too, instead of
//! stepping an index by hand. The cursor knows nothing of what the rows
//! are: whether a row can take the focus is a predicate the caller passes.
//!
//! The wheel scrolls it ([`ListCursor::scroll_by`]): a screen with its own
//! list hands it the pointer's [`wheel`](crate::input::PointerInput::wheel)
//! notches, negated (a notch away from the player shows earlier rows), on
//! a frame the pointer is over the list.

use core::ops::Range;

use crate::prelude::*;

/// How the window follows the focus.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Scroll {
    /// The window moves only when the focus would leave it, and then only
    /// as far as it must: by one row when the focus steps past an edge.
    #[default]
    KeepInView,
    /// The focus sits in the middle of the window, except near the ends of
    /// the list, where the window stops at the first or the last row.
    Centered,
}

/// A focus over `len` rows and the window of rows shown around it.
///
/// The window's place lives in the cursor, so it doesn't jump from frame
/// to frame: ask for it with [`window`](Self::window) (rows of one height)
/// or [`window_by_heights`](Self::window_by_heights) each time the list is
/// shown.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListCursor {
    len: usize,
    focus: usize,
    /// The first row of the window the last time it was asked for.
    first: usize,
    scroll: Scroll,
}

impl ListCursor {
    /// A cursor on the first of `len` rows, keeping the focus in view.
    pub fn new(len: usize) -> Self {
        Self {
            len,
            ..Self::default()
        }
    }

    /// The same cursor, its window following the focus by `scroll`.
    #[must_use]
    pub fn scrolling(mut self, scroll: Scroll) -> Self {
        self.scroll = scroll;
        self
    }

    /// The same cursor on row `index` (the last row, if there is no such
    /// row).
    #[must_use]
    pub fn at(mut self, index: usize) -> Self {
        self.focus = index.min(self.len.saturating_sub(1));
        self
    }

    /// The focused row. With no rows it is 0, which isn't a row.
    pub fn focus(&self) -> usize {
        self.focus
    }

    /// How many rows there are.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Whether there are no rows.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// How the window follows the focus.
    pub fn scroll(&self) -> Scroll {
        self.scroll
    }

    /// The first row of the window, as the last [`window`](Self::window)
    /// or [`window_by_heights`](Self::window_by_heights) left it.
    pub fn first_shown(&self) -> usize {
        self.first
    }

    /// Moves the focus to the next (`forward`) or previous row that
    /// `enabled` accepts, going round the ends if `wrap`, else stopping at
    /// them. Returns whether the focus moved, so the caller knows to play
    /// its move sound. With no such row it stays put.
    pub fn step(&mut self, forward: bool, wrap: bool, enabled: impl Fn(usize) -> bool) -> bool {
        let (n, at) = (self.len, self.focus);
        let next = if wrap {
            (1..n)
                .map(|k| {
                    if forward {
                        (at + k) % n
                    } else {
                        (at + n - k) % n
                    }
                })
                .find(|&i| enabled(i))
        } else if forward {
            (at + 1..n).find(|&i| enabled(i))
        } else {
            (0..at.min(n)).rev().find(|&i| enabled(i))
        };
        match next {
            Some(i) => {
                self.focus = i;
                true
            }
            None => false,
        }
    }

    /// Moves the focus off a row `enabled` rejects: to the next row it
    /// accepts, else the nearest one before. Returns whether it moved. For
    /// after the rows changed (a row was used up, or removed).
    pub fn settle(&mut self, enabled: impl Fn(usize) -> bool) -> bool {
        if self.is_empty() || enabled(self.focus) {
            return false;
        }
        self.step(true, false, &enabled) || self.step(false, false, &enabled)
    }

    /// Sets the number of rows, after some were added or removed. A focus
    /// past the new end moves to the last row; the window is clamped the
    /// next time it is asked for.
    pub fn set_len(&mut self, len: usize) {
        self.len = len;
        self.focus = self.focus.min(len.saturating_sub(1));
    }

    /// The rows a box of `rows_shown` rows shows: always the focus, placed
    /// by the cursor's [`Scroll`] rule, and never past the end of the list
    /// while there are rows before it to show instead. A box of no rows
    /// still shows the focused one. With no rows it is empty.
    pub fn window(&mut self, rows_shown: usize) -> Range<usize> {
        if self.is_empty() {
            self.first = 0;
            return 0..0;
        }
        let rows = rows_shown.max(1).min(self.len);
        let last_first = self.len - rows;
        let first = match self.scroll {
            // As little as it takes: the focus no higher than the top row
            // and no lower than the bottom one.
            Scroll::KeepInView => self
                .first
                .clamp((self.focus + 1).saturating_sub(rows), self.focus),
            Scroll::Centered => self.focus.saturating_sub((rows - 1) / 2),
        };
        self.first = first.min(last_first);
        self.first..self.first + rows
    }

    /// Scrolls a box of `rows_shown` rows by `rows`: the wheel's notches,
    /// say. A positive `rows` shows later rows, a negative one earlier
    /// ones. Returns whether anything moved; a list that fits the box, and
    /// 0 rows, move nothing.
    ///
    /// - [`Scroll::KeepInView`]: the window's first row moves by `rows`,
    ///   within the list as [`window`](Self::window) keeps it. A focus the
    ///   window left moves to the nearest row in it that `enabled`
    ///   accepts: its first when the window moved down, its last when it
    ///   moved up. A window with no such row moves nothing.
    /// - [`Scroll::Centered`]: the focus steps `rows` rows that way, over
    ///   rows `enabled` rejects, stopping at the ends, and the window
    ///   follows it.
    ///
    /// The next [`window`](Self::window) of `rows_shown` gives the moved
    /// window.
    pub fn scroll_by(
        &mut self,
        rows: i32,
        rows_shown: usize,
        enabled: impl Fn(usize) -> bool,
    ) -> bool {
        if rows == 0 || self.len <= rows_shown.max(1) {
            return false;
        }
        let down = rows.is_positive();
        if self.scroll == Scroll::Centered {
            let before = self.focus;
            for _ in 0..rows.unsigned_abs() {
                if !self.step(down, false, &enabled) {
                    break;
                }
            }
            self.window(rows_shown);
            return self.focus != before;
        }
        let shown = self.window(rows_shown);
        let last_first = self.len - shown.len();
        let by = usize::try_from(rows.unsigned_abs()).unwrap_or(usize::MAX);
        let first = if down {
            shown.start.saturating_add(by).min(last_first)
        } else {
            shown.start.saturating_sub(by)
        };
        if first == shown.start {
            return false;
        }
        let window = first..first + shown.len();
        if !window.contains(&self.focus) {
            let mut inside = window.clone().filter(|&i| enabled(i));
            let to = if down { inside.next() } else { inside.last() };
            let Some(to) = to else {
                return false;
            };
            self.focus = to;
        }
        self.first = first;
        true
    }

    /// The rows a box `room` tall shows when the rows have different
    /// heights (`heights[i]` is row `i`'s, in the box's units: a backlog of
    /// wrapped lines). As [`window`](Self::window): always the focus, even
    /// a focused row taller than the box, placed by the [`Scroll`] rule,
    /// and as many rows as fit. `heights` has one entry per row.
    pub fn window_by_heights(&mut self, heights: &[usize], room: usize) -> Range<usize> {
        let shown = window_for(
            &heights[..self.len],
            self.focus,
            room,
            self.scroll,
            self.first,
        );
        self.first = shown.start;
        shown
    }
}

/// The rows a box `room` tall shows of rows `heights` tall, the focus on
/// row `focus`, when the window's first row was `first` the last time:
/// what [`ListCursor::window_by_heights`] gives, for a painter that keeps
/// no cursor. Always the focus, even a focused row taller than the box,
/// placed by `scroll`, and as many rows as fit; never empty room at the
/// bottom while there are rows above to show.
///
/// A painter that keeps no window passes 0 as `first`: with
/// [`Scroll::KeepInView`] the list then moves up just enough that the
/// focus is on the box's last row. A `focus` past the last row is the
/// last row. With no rows it is empty.
///
/// ```
/// use shuyi_ui::widgets::list::{Scroll, window_for};
/// // Ten rows one high in a box of four, the focus on row 6.
/// assert_eq!(window_for(&[1; 10], 6, 4, Scroll::KeepInView, 0), 3..7);
/// assert_eq!(window_for(&[1; 10], 6, 4, Scroll::Centered, 0), 5..9);
/// ```
pub fn window_for(
    heights: &[usize],
    focus: usize,
    room: usize,
    scroll: Scroll,
    first: usize,
) -> Range<usize> {
    let len = heights.len();
    if len == 0 {
        return 0..0;
    }
    let focus = focus.min(len - 1);
    // A run of rows is taller the further it reaches, so each search
    // below takes the first row that fits. `before[i]` is the height of
    // the rows above row `i`, so a run's height is one subtraction and the
    // whole window takes time in proportion to the rows. The sums are
    // `u128`, which no sum of `usize` heights overflows.
    let wide = |n: usize| u128::try_from(n).unwrap_or(u128::MAX);
    let before: Vec<u128> = core::iter::once(0)
        .chain(heights.iter().scan(0, |sum: &mut u128, &h| {
            *sum += wide(h);
            Some(*sum)
        }))
        .collect();
    let height = |r: Range<usize>| -> u128 { before[r.end] - before[r.start] };
    let room = wide(room);
    let first = match scroll {
        Scroll::KeepInView => first.min(focus),
        // As many rows above the focus as fill half the room left.
        Scroll::Centered => {
            let half = room.saturating_sub(wide(heights[focus])) / 2;
            (0..focus)
                .find(|&f| height(f..focus) <= half)
                .unwrap_or(focus)
        }
    };
    // The focus in view: drop rows from the top until it fits.
    let first = (first..focus)
        .find(|&f| height(f..focus + 1) <= room)
        .unwrap_or(focus);
    // No empty room at the bottom while there are rows above to show.
    let first = (0..first)
        .find(|&f| height(f..len) <= room)
        .unwrap_or(first);
    // As many rows after the focus as fit.
    let end = (focus + 1..len)
        .find(|&e| height(first..e + 1) > room)
        .unwrap_or(len);
    first..end
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn all(_: usize) -> bool {
        true
    }

    #[test]
    fn stepping_wraps_or_stops_at_the_ends() {
        let mut c = ListCursor::new(3);
        assert!(c.step(false, true, all));
        assert_eq!(c.focus(), 2, "wrapped to the end");
        assert!(c.step(true, true, all));
        assert_eq!(c.focus(), 0, "wrapped to the start");
        assert!(!c.step(false, false, all), "stops at the start");
        assert_eq!(c.focus(), 0);
        let mut c = c.at(2);
        assert!(!c.step(true, false, all), "stops at the end");
        assert_eq!(c.focus(), 2);
        assert!(c.step(false, false, all));
        assert_eq!(c.focus(), 1);
    }

    #[test]
    fn disabled_rows_are_skipped() {
        let on = [true, false, false, true, false];
        let enabled = |i: usize| on[i];
        let mut c = ListCursor::new(5);
        assert!(c.step(true, true, enabled));
        assert_eq!(c.focus(), 3);
        assert!(c.step(true, true, enabled));
        assert_eq!(c.focus(), 0);
        // Without wrap, nothing enabled after 3: it stays.
        let mut c = c.at(3);
        assert!(!c.step(true, false, enabled));
        assert_eq!(c.focus(), 3);
    }

    #[test]
    fn every_row_disabled_but_one_keeps_the_focus() {
        let enabled = |i: usize| i == 2;
        let mut c = ListCursor::new(5).at(2);
        for (forward, wrap) in [(true, true), (false, true), (true, false), (false, false)] {
            assert!(!c.step(forward, wrap, enabled));
            assert_eq!(c.focus(), 2);
        }
        // From elsewhere, both ways find it.
        let mut c = ListCursor::new(5).at(4);
        assert!(c.step(true, true, enabled));
        assert_eq!(c.focus(), 2);
    }

    #[test]
    fn an_empty_list_never_moves() {
        let mut c = ListCursor::new(0);
        assert!(!c.step(true, true, all));
        assert!(!c.step(false, false, all));
        assert!(!c.settle(all));
        assert_eq!(c.focus(), 0);
        assert_eq!(c.window(4), 0..0);
        assert_eq!(c.window_by_heights(&[], 4), 0..0);
        assert!(c.is_empty(), "{c:?}");
    }

    #[test]
    fn a_removal_at_the_end_clamps_the_focus() {
        let mut c = ListCursor::new(6).at(5);
        assert_eq!(c.window(3), 3..6);
        c.set_len(4);
        assert_eq!((c.focus(), c.len()), (3, 4));
        assert_eq!(c.window(3), 1..4);
        c.set_len(0);
        assert_eq!(c.focus(), 0);
        assert_eq!(c.window(3), 0..0);
    }

    #[test]
    fn settle_leaves_a_disabled_row() {
        let on = [true, false, true, false];
        let mut c = ListCursor::new(4).at(1);
        assert!(c.settle(|i| on[i]));
        assert_eq!(c.focus(), 2, "the next enabled row first");
        let mut c = c.at(3);
        assert!(c.settle(|i| on[i]));
        assert_eq!(c.focus(), 2, "else the one before");
        assert!(!c.settle(|i| on[i]), "already on one");
        assert!(!c.settle(|_| false), "nowhere to go");
    }

    #[test]
    fn keep_in_view_moves_the_window_by_one_at_its_edge() {
        let mut c = ListCursor::new(10);
        assert_eq!(c.window(4), 0..4);
        for _ in 0..3 {
            c.step(true, true, all);
            assert_eq!(c.window(4), 0..4, "inside: the window stays");
        }
        c.step(true, true, all);
        assert_eq!(c.window(4), 1..5, "past the bottom edge: by one");
        c.step(true, true, all);
        assert_eq!(c.window(4), 2..6);
        // Back up inside the window: it stays, until the top edge.
        for _ in 0..3 {
            c.step(false, true, all);
            assert_eq!(c.window(4), 2..6);
        }
        c.step(false, true, all);
        assert_eq!((c.focus(), c.window(4)), (1, 1..5));
        assert_eq!(c.first_shown(), 1);
        // Wrapping round jumps to the other end.
        c.step(false, true, all);
        c.step(false, true, all);
        assert_eq!((c.focus(), c.window(4)), (9, 6..10));
    }

    #[test]
    fn centred_keeps_the_focus_in_the_middle() {
        let mut c = ListCursor::new(20).scrolling(Scroll::Centered);
        assert_eq!(c.scroll(), Scroll::Centered);
        assert_eq!(c.window(5), 0..5, "the top stops at the first row");
        let mut c = c.at(10);
        assert_eq!(c.window(5), 8..13);
        c.step(true, true, all);
        assert_eq!(c.window(5), 9..14);
        let mut c = c.at(19);
        assert_eq!(c.window(5), 15..20, "the bottom stops at the last row");
        // An even box puts the focus just above the middle.
        let mut c = c.at(10);
        assert_eq!(c.window(6), 8..14);
    }

    #[test]
    fn a_short_list_shows_every_row() {
        let mut c = ListCursor::new(3).at(2);
        assert_eq!(c.window(6), 0..3);
        assert_eq!(c.window(0), 2..3, "a box of no rows still shows the focus");
    }

    #[test]
    fn rows_of_different_heights() {
        let heights = [1, 3, 2, 1, 4, 1];
        let mut c = ListCursor::new(6);
        assert_eq!(c.window_by_heights(&heights, 6), 0..3);
        c = c.at(3);
        assert_eq!(c.window_by_heights(&heights, 6), 1..4, "drops the top row");
        c = c.at(4);
        assert_eq!(c.window_by_heights(&heights, 6), 3..6);
        // Back up inside: the window stays.
        c = c.at(3);
        assert_eq!(c.window_by_heights(&heights, 6), 3..6);
        c = c.at(2);
        assert_eq!(c.window_by_heights(&heights, 6), 2..4);
        // A row taller than the box is still shown, alone.
        c = c.at(4);
        assert_eq!(c.window_by_heights(&heights, 3), 4..5);
        // The whole list fits a tall box.
        assert_eq!(c.window_by_heights(&heights, 20), 0..6);
        // A box that grows pulls the window back up, to an exact fit.
        let mut c = ListCursor::new(3).at(2);
        assert_eq!(c.window_by_heights(&[1, 1, 1], 1), 2..3);
        assert_eq!(c.window_by_heights(&[1, 1, 1], 3), 0..3);
    }

    #[test]
    fn rows_of_different_heights_centred() {
        let heights = [1, 1, 1, 1, 1, 3, 1, 1, 1, 1, 1];
        let mut c = ListCursor::new(11).scrolling(Scroll::Centered).at(5);
        // Room 7, the focus 3 tall: 2 above, 2 below.
        assert_eq!(c.window_by_heights(&heights, 7), 3..8);
        let mut c = c.at(0);
        assert_eq!(c.window_by_heights(&heights, 7), 0..5);
    }

    #[test]
    fn window_for_is_window_by_heights_without_the_cursor() {
        let heights = [1, 3, 2, 1, 4, 1, 1, 1, 1, 1, 3, 1];
        for scroll in [Scroll::KeepInView, Scroll::Centered] {
            for room in 0..20 {
                // Each focus in turn, down and then up, as a cursor sees it.
                let mut c = ListCursor::new(heights.len()).scrolling(scroll);
                let order = (0..heights.len()).chain((0..heights.len()).rev());
                for focus in order {
                    let first = c.first_shown();
                    c = c.at(focus);
                    let expected = c.window_by_heights(&heights, room);
                    let found = window_for(&heights, focus, room, scroll, first);
                    assert_eq!(found, expected, "{scroll:?}, room {room}, focus {focus}");
                }
            }
        }
    }

    #[test]
    fn window_for_with_no_window_kept_puts_the_focus_on_the_last_row() {
        let ones = [1; 10];
        let keep = Scroll::KeepInView;
        assert_eq!(window_for(&ones, 0, 4, keep, 0), 0..4);
        assert_eq!(window_for(&ones, 3, 4, keep, 0), 0..4);
        assert_eq!(window_for(&ones, 4, 4, keep, 0), 1..5);
        assert_eq!(window_for(&ones, 9, 4, keep, 0), 6..10);
        assert_eq!(window_for(&ones, 9, 12, keep, 0), 0..10);
        assert_eq!(
            window_for(&ones, 20, 4, keep, 0),
            6..10,
            "past the end: the last row"
        );
        assert_eq!(window_for(&[], 3, 4, keep, 0), 0..0);
        // Heights whose sum is past `usize::MAX` still add up.
        assert_eq!(window_for(&[usize::MAX, 1, 1], 1, 1, keep, 0), 1..2);
        let huge = [usize::MAX, usize::MAX, 1];
        assert_eq!(
            window_for(&huge, 2, usize::MAX, keep, 0),
            2..3,
            "one past the room"
        );
    }

    #[test]
    fn keep_in_view_scrolls_the_window_and_stops_at_both_ends() {
        let mut c = ListCursor::new(10);
        assert_eq!(c.window(4), 0..4);
        assert!(c.scroll_by(1, 4, all));
        assert_eq!(c.window(4), 1..5);
        assert_eq!(c.focus(), 1, "the focus followed into the window");
        assert!(c.scroll_by(3, 4, all));
        assert_eq!((c.window(4), c.focus()), (4..8, 4));
        // Past the end: the last window, and no further.
        assert!(c.scroll_by(5, 4, all));
        assert_eq!((c.window(4), c.focus()), (6..10, 6));
        assert!(!c.scroll_by(1, 4, all), "at the end");
        assert_eq!(c.window(4), 6..10);
        // Up: the focus left the window's bottom, it comes in at its last.
        assert!(c.scroll_by(-3, 4, all));
        assert_eq!((c.window(4), c.focus()), (3..7, 6), "still in view");
        assert!(c.scroll_by(-2, 4, all));
        assert_eq!((c.window(4), c.focus()), (1..5, 4));
        assert!(c.scroll_by(-9, 4, all));
        assert_eq!((c.window(4), c.focus()), (0..4, 3));
        assert!(!c.scroll_by(-1, 4, all), "at the start");
    }

    #[test]
    fn keep_in_view_skips_disabled_rows_and_a_window_of_them_moves_nothing() {
        let on = [true, false, false, true, false, false, false, true];
        let enabled = |i: usize| on[i];
        let mut c = ListCursor::new(8);
        assert_eq!(c.window(2), 0..2);
        // Rows 1 and 2 are disabled: nothing moves.
        assert!(!c.scroll_by(1, 2, enabled));
        assert_eq!((c.window(2), c.focus()), (0..2, 0));
        // Rows 2 and 3: the focus comes in on 3.
        assert!(c.scroll_by(2, 2, enabled));
        assert_eq!((c.window(2), c.focus()), (2..4, 3));
        // Rows 5 and 6 are disabled; 6 and 7 hold 7.
        assert!(!c.scroll_by(3, 2, enabled));
        assert!(c.scroll_by(4, 2, enabled));
        assert_eq!((c.window(2), c.focus()), (6..8, 7));
        // Back up to rows 3 and 4: the window's last enabled row is 3.
        assert!(c.scroll_by(-3, 2, enabled));
        assert_eq!((c.window(2), c.focus()), (3..5, 3));
    }

    #[test]
    fn centred_scrolling_steps_the_focus_and_stops_at_the_ends() {
        let on = [true, true, false, true, true, true, true, true, true, true];
        let enabled = |i: usize| on[i];
        let mut c = ListCursor::new(10).scrolling(Scroll::Centered);
        assert!(c.scroll_by(2, 3, enabled));
        assert_eq!(c.focus(), 3, "two steps, over the disabled row");
        assert_eq!(c.window(3), 2..5);
        assert!(c.scroll_by(20, 3, enabled));
        assert_eq!((c.focus(), c.window(3)), (9, 7..10));
        assert!(!c.scroll_by(1, 3, enabled), "at the end");
        assert!(c.scroll_by(-1, 3, enabled));
        assert_eq!(c.focus(), 8);
    }

    #[test]
    fn a_list_that_fits_and_no_rows_scroll_nothing() {
        let mut c = ListCursor::new(3).at(1);
        assert!(!c.scroll_by(1, 3, all));
        assert!(!c.scroll_by(-1, 5, all));
        assert_eq!((c.focus(), c.window(3)), (1, 0..3));
        let mut c = ListCursor::new(10);
        assert!(!c.scroll_by(0, 3, all));
        let mut c = ListCursor::new(10).scrolling(Scroll::Centered);
        assert!(!c.scroll_by(0, 3, all));
        assert!(!ListCursor::new(0).scroll_by(1, 3, all));
        assert!(
            !ListCursor::new(1).scroll_by(1, 0, all),
            "one row fits any box"
        );
        // A centred list that fits keeps its focus too.
        let mut c = ListCursor::new(3).scrolling(Scroll::Centered);
        assert!(!c.scroll_by(1, 3, all));
        assert!(!c.scroll_by(2, 4, all));
        assert_eq!(c.focus(), 0);
    }

    proptest! {
        #[test]
        fn after_a_scroll_the_focus_is_in_the_window_and_the_window_in_the_list(
            on in prop::collection::vec(any::<bool>(), 0..30),
            notches in prop::collection::vec(-6i32..7, 0..12),
            rows in 0usize..10,
            centred in any::<bool>(),
            start in 0usize..30,
        ) {
            let enabled = |i: usize| on[i];
            let scroll = if centred { Scroll::Centered } else { Scroll::KeepInView };
            let mut c = ListCursor::new(on.len()).scrolling(scroll).at(start);
            c.settle(enabled);
            for n in notches {
                let before = c.focus();
                c.scroll_by(n, rows, enabled);
                let w = c.window(rows);
                if c.is_empty() {
                    prop_assert_eq!(w, 0..0);
                    continue;
                }
                prop_assert!(w.contains(&c.focus()), "{:?} {:?}", w, c);
                prop_assert!(w.end <= c.len());
                prop_assert!(w.len() <= rows.max(1));
                if on[before] {
                    prop_assert!(on[c.focus()], "the focus went from an enabled row to a disabled one");
                }
            }
        }

        #[test]
        fn the_focus_is_in_the_window_and_on_an_enabled_row(
            on in prop::collection::vec(any::<bool>(), 0..30),
            heights in prop::collection::vec(1usize..5, 30),
            moves in prop::collection::vec((any::<bool>(), any::<bool>()), 0..40),
            rows in 0usize..10,
            room in 0usize..15,
            centred in any::<bool>(),
            removed in 0usize..30,
        ) {
            let enabled = |i: usize| on[i];
            let scroll = if centred { Scroll::Centered } else { Scroll::KeepInView };
            let mut c = ListCursor::new(on.len()).scrolling(scroll);
            c.settle(enabled);
            let check = |c: &mut ListCursor| -> Result<(), TestCaseError> {
                if c.is_empty() {
                    return Ok(());
                }
                prop_assert!(c.focus() < c.len());
                let w = c.window(rows);
                prop_assert!(w.contains(&c.focus()));
                prop_assert!(w.len() <= rows.max(1));
                let w = c.window_by_heights(&heights[..c.len()], room);
                prop_assert!(w.contains(&c.focus()));
                if on[..c.len()].iter().any(|&e| e) {
                    prop_assert!(on[c.focus()]);
                }
                Ok(())
            };
            check(&mut c)?;
            for (forward, wrap) in moves {
                c.step(forward, wrap, enabled);
                check(&mut c)?;
            }
            c.set_len(on.len().saturating_sub(removed));
            c.settle(enabled);
            check(&mut c)?;
        }
    }
}
