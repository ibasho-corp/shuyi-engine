//! A cursor over a grid: the focus that moves over rows of cells, and the
//! window of rows a box shows when they don't all fit.
//!
//! It is [`ListCursor`] in two dimensions, for a name grid, an inventory, a
//! level select or a table. Rows may have different lengths. The cursor
//! knows nothing of what the cells are: whether one can take the focus is a
//! predicate the caller passes, called only for a cell that exists, so it
//! may index the caller's rows without a check.
//!
//! Which directions wrap is chosen at each [`GridCursor::step`], and which
//! column a move up or down aims for by [`GoalColumn`].

use core::ops::Range;

use crate::prelude::*;

use shuyi_core::Dir;

use super::list::{ListCursor, Scroll};

/// Which column a move up or down aims for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum GoalColumn {
    /// The column the focus is in: a move onto a shorter row leaves the
    /// focus, and the next move, at that row's last cell.
    #[default]
    Clamp,
    /// The column last chosen by a move left or right (or by
    /// [`GridCursor::set_focus`]): a move up or down goes back to it on a
    /// row long enough, as in a text editor.
    Keep,
}

/// A focus over rows of cells and the window of rows shown around it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct GridCursor {
    /// The cells of each row.
    widths: Vec<usize>,
    /// The focused row and the window.
    rows: ListCursor,
    /// The focused column: inside its row, or 0 on a row with no cells.
    col: usize,
    /// The column [`GoalColumn::Keep`] goes back to.
    goal: usize,
    goal_column: GoalColumn,
}

impl GridCursor {
    /// A cursor on the first cell of the first row of a grid with a row of
    /// `widths[row]` cells each. A row of width 0 can't take the focus:
    /// [`settle`](Self::settle) moves off one.
    pub fn new(widths: Vec<usize>) -> Self {
        Self {
            rows: ListCursor::new(widths.len()),
            widths,
            ..Self::default()
        }
    }

    /// The same cursor, its window following the focus by `scroll`.
    #[must_use]
    pub fn scrolling(mut self, scroll: Scroll) -> Self {
        self.rows = self.rows.scrolling(scroll);
        self
    }

    /// The same cursor, moves up and down aiming by `goal_column`.
    #[must_use]
    pub fn goal_column(mut self, goal_column: GoalColumn) -> Self {
        self.goal_column = goal_column;
        self
    }

    /// The same cursor on the cell at `row`, `col`, as
    /// [`set_focus`](Self::set_focus) puts it.
    #[must_use]
    pub fn at(mut self, row: usize, col: usize) -> Self {
        self.set_focus(row, col);
        self
    }

    /// Puts the focus on the cell at `row`, `col`: the last row, if there
    /// is no such row, and the row's last cell, if it has no such cell
    /// (column 0 on a row with none).
    pub fn set_focus(&mut self, row: usize, col: usize) {
        self.put_row(row);
        self.col = self.within(self.rows.focus(), col);
        self.goal = self.col;
    }

    /// Puts the focus on `row` as a move up or down lands on it, the goal
    /// column kept: for a click on a row that isn't one of the columns.
    pub(crate) fn enter_row(&mut self, row: usize) {
        let aim = self.aim();
        self.put_row(row);
        self.col = self.within(self.rows.focus(), aim);
    }

    /// The focused cell: row, column. With no cells it is `(0, 0)`, which
    /// isn't a cell.
    pub fn focus(&self) -> (usize, usize) {
        (self.rows.focus(), self.col)
    }

    /// The column a move up or down aims for, for tests of a screen.
    #[cfg(test)]
    pub(crate) fn goal(&self) -> usize {
        self.aim()
    }

    /// The cells of each row.
    pub fn widths(&self) -> &[usize] {
        &self.widths
    }

    /// Sets the rows' widths, after cells were added or removed. A focus
    /// past the new end of the grid or of its row moves to the last one.
    pub fn set_widths(&mut self, widths: Vec<usize>) {
        self.rows.set_len(widths.len());
        self.widths = widths;
        self.put_row(self.rows.focus());
        self.col = self.within(self.rows.focus(), self.col);
    }

    /// Moves the focus one cell towards `dir`, over cells `enabled(row,
    /// col)` accepts, going round the ends if `wrap`, else stopping at
    /// them. Returns whether the focus moved, so the caller knows to play
    /// its move sound; a step that doesn't move changes nothing.
    ///
    /// Left and Right go along the row. Up and Down go to the next row
    /// with such a cell, on the [`GoalColumn`] (the row's last cell, if it
    /// is shorter), or the cell nearest to it that `enabled` accepts, the
    /// left one of two.
    pub fn step(&mut self, dir: Dir, wrap: bool, enabled: impl Fn(usize, usize) -> bool) -> bool {
        let forward = matches!(dir, Dir::Right | Dir::Down);
        match dir {
            Dir::Left | Dir::Right => {
                let row = self.rows.focus();
                let mut along = ListCursor::new(self.width(row)).at(self.col);
                if !along.step(forward, wrap, |col| enabled(row, col)) {
                    return false;
                }
                self.col = along.focus();
                self.goal = self.col;
                true
            }
            Dir::Up | Dir::Down => {
                let aim = self.aim();
                let widths = &self.widths;
                let moved = self.rows.step(forward, wrap, |row| {
                    (0..widths[row]).any(|col| enabled(row, col))
                });
                if moved {
                    self.land(aim, enabled);
                }
                moved
            }
        }
    }

    /// Moves the focus off a cell `enabled` rejects, or off a row with no
    /// cells: to the nearest cell of its row that it accepts, else to a row
    /// by [`ListCursor::settle`]'s rule (the next with such a cell, else
    /// the nearest one before). Returns whether it moved. For after the
    /// cells changed.
    pub fn settle(&mut self, enabled: impl Fn(usize, usize) -> bool) -> bool {
        let (row, col) = self.focus();
        if col < self.width(row) && enabled(row, col) {
            return false;
        }
        if let Some(near) = self.nearest(row, col, &enabled) {
            self.col = near;
            return true;
        }
        let aim = self.aim();
        let widths = &self.widths;
        let moved = self
            .rows
            .settle(|row| (0..widths[row]).any(|col| enabled(row, col)));
        if moved {
            self.land(aim, enabled);
        }
        moved
    }

    /// Scrolls a box of `rows_shown` rows by `rows`, as
    /// [`ListCursor::scroll_by`] does: a focus the window left goes to the
    /// nearest row in it. Returns whether anything moved.
    pub(crate) fn scroll_by(&mut self, rows: i32, rows_shown: usize) -> bool {
        let aim = self.aim();
        let moved = self.rows.scroll_by(rows, rows_shown, |_| true);
        self.col = self.within(self.rows.focus(), aim);
        moved
    }

    /// The rows a box of `rows_shown` rows shows, as
    /// [`ListCursor::window`] gives them.
    pub fn window(&mut self, rows_shown: usize) -> Range<usize> {
        self.rows.window(rows_shown)
    }

    /// The rows a box `room` tall shows when the rows have different
    /// heights, as [`ListCursor::window_by_heights`] gives them. `heights`
    /// has one entry per row.
    pub fn window_by_heights(&mut self, heights: &[usize], room: usize) -> Range<usize> {
        self.rows.window_by_heights(heights, room)
    }

    /// The first row of the window, as the last [`window`](Self::window)
    /// or [`window_by_heights`](Self::window_by_heights) left it.
    pub fn first_shown(&self) -> usize {
        self.rows.first_shown()
    }

    /// The cells of `row`: none, if there is no such row.
    fn width(&self, row: usize) -> usize {
        self.widths.get(row).copied().unwrap_or(0)
    }

    /// `col` kept inside `row`.
    fn within(&self, row: usize, col: usize) -> usize {
        col.min(self.width(row).saturating_sub(1))
    }

    /// Focuses `row` (or the last one), or the first with no cells at all.
    fn put_row(&mut self, row: usize) {
        let row = if self.widths.iter().all(|&w| w == 0) {
            0
        } else {
            row
        };
        self.rows = core::mem::take(&mut self.rows).at(row);
    }

    /// The column a move to another row aims for.
    fn aim(&self) -> usize {
        match self.goal_column {
            GoalColumn::Clamp => self.col,
            GoalColumn::Keep => self.goal,
        }
    }

    /// The column of `row` nearest to `col` that `enabled` accepts, the
    /// left one of two.
    fn nearest(
        &self,
        row: usize,
        col: usize,
        enabled: impl Fn(usize, usize) -> bool,
    ) -> Option<usize> {
        (0..self.width(row))
            .filter(|&c| enabled(row, c))
            .min_by_key(|&c| (c.abs_diff(col), c))
    }

    /// Puts the column of a row just moved to, one with a cell `enabled`
    /// accepts.
    fn land(&mut self, aim: usize, enabled: impl Fn(usize, usize) -> bool) {
        let row = self.rows.focus();
        let want = self.within(row, aim);
        self.col = self.nearest(row, want, enabled).unwrap_or(want);
    }
}

#[cfg(test)]
mod tests;
