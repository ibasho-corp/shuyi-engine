//! Rows of a few facts each, lined up in columns measured in cells: a save
//! list, a shop, a race's results.
//!
//! [`TextColumns`] says how wide each [`TextColumn`] is, on which side its
//! text stands and what heads it. A [`TextColumnsView`] adds the rows as
//! plain data, and [`PanelPen::columns`] paints it in either look, with the
//! focused row as a bar.
//!
//! The view holds no focus of its own: a [`Menu`](super::Menu) or a
//! [`ListCursor`](super::ListCursor) moves it and keeps the window, and the
//! view takes both from it. Each row painted is a hit area of the view's
//! widget, its index in the list, so [`Menu::point`](super::Menu::point)
//! takes a click on it.

use crate::ctx::GameData;
use crate::frame::hit::{Hit, WidgetKey};
use crate::prelude::*;
use crate::widgets::pen::{PanelPen, PenRole};
use shuyi_assets::font::CellWidths;
use shuyi_assets::lang::text_width;

/// The cells between two columns.
const GAP: usize = 1;

/// How wide a column is.
///
/// Kind 6 of ADR-0039: more widths may come, so a `match` on it has a `_`
/// arm.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ColumnWidth {
    /// So many cells.
    Cells(u16),
    /// As wide as its longest text, the heading too.
    Fit,
    /// The room the others leave, shared between the columns that fill.
    Fill,
}

/// The side of its column a text stands on.
///
/// Kind 6 of ADR-0039: a `match` on it has a `_` arm.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum ColumnSide {
    /// Names and words.
    #[default]
    Left,
    /// Numbers.
    Right,
}

/// One column: how wide, which side, and what heads it.
///
/// Kind 3 of ADR-0039: build it with [`TextColumn::new`] and its other
/// methods.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct TextColumn {
    /// How wide it is.
    pub width: ColumnWidth,
    /// The side its texts and its heading stand on.
    pub side: ColumnSide,
    /// What the heading row says above it.
    pub heading: Option<String>,
}

impl TextColumn {
    /// A column `width` wide, its text on the left, with no heading.
    pub const fn new(width: ColumnWidth) -> Self {
        Self {
            width,
            side: ColumnSide::Left,
            heading: None,
        }
    }

    /// With its text on the right.
    #[must_use]
    pub fn right(mut self) -> Self {
        self.side = ColumnSide::Right;
        self
    }

    /// With `heading` above it.
    #[must_use]
    pub fn with_heading(mut self, heading: impl Into<String>) -> Self {
        self.heading = Some(heading.into());
        self
    }
}

/// Where a column is: its first cell, counted from the left of the room it
/// was measured in, and its cells. A column with no room has `w` 0.
///
/// Kind 1 of ADR-0039: it stays these two numbers.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ColumnPlace {
    /// Its first cell.
    pub x: i32,
    /// How many cells it has.
    pub w: i32,
}

/// The columns of a list, left to right.
///
/// ```
/// use shuyi_assets::font::CellWidths;
/// use shuyi_ui::widgets::{ColumnPlace, ColumnRow, ColumnWidth, TextColumn, TextColumns};
///
/// // A race's results: place, name, time.
/// let columns = TextColumns::new(vec![
///     TextColumn::new(ColumnWidth::Fit).right(),
///     TextColumn::new(ColumnWidth::Fill).with_heading("Driver"),
///     TextColumn::new(ColumnWidth::Cells(5)).right().with_heading("Time"),
/// ]);
/// let rows = [ColumnRow::<()>::new(["1", "Ada", "61.2"])];
/// let places = columns.measure(&rows, 16, &CellWidths::NARROW);
/// let at = |x, w| ColumnPlace { x, w };
/// assert_eq!(places, [at(0, 1), at(2, 8), at(11, 5)]);
/// ```
///
/// Kind 3 of ADR-0039: build it with [`TextColumns::new`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct TextColumns {
    /// The columns, left to right.
    pub columns: Vec<TextColumn>,
}

impl TextColumns {
    /// A list of `columns`.
    pub fn new(columns: Vec<TextColumn>) -> Self {
        Self { columns }
    }

    /// Whether any column has a heading: the list then has a heading row.
    pub fn has_headings(&self) -> bool {
        self.columns.iter().any(|c| c.heading.is_some())
    }

    /// Each column's place in `width` cells, one cell apart, counting cells
    /// with `widths`. A [`Fit`](ColumnWidth::Fit) column is as wide as its
    /// longest text in `rows` (a row across the columns has none of theirs)
    /// or its heading.
    ///
    /// When the room is too small, the [`Fill`](ColumnWidth::Fill) columns
    /// give way first, then the [`Fit`](ColumnWidth::Fit) ones from the
    /// last, and only then the [`Cells`](ColumnWidth::Cells) ones from the
    /// last. A column left with no cells takes no gap.
    pub fn measure<C>(
        &self,
        rows: &[ColumnRow<C>],
        width: i32,
        widths: &CellWidths,
    ) -> Vec<ColumnPlace> {
        let room = usize::try_from(width).unwrap_or(0);
        let mut sizes: Vec<usize> = (self.columns.iter().enumerate())
            .map(|(i, column)| match column.width {
                ColumnWidth::Cells(n) => usize::from(n),
                ColumnWidth::Fit => {
                    let cells = rows.iter().filter_map(|row| row.cell(i));
                    let texts = cells.map(|c| c.text.as_str());
                    (texts.chain(column.heading.as_deref()))
                        .map(|text| text_width(text, widths))
                        .max()
                        .unwrap_or(0)
                }
                ColumnWidth::Fill => 0,
            })
            .collect();
        let fits: fn(ColumnWidth) -> bool = |w| w == ColumnWidth::Fit;
        for gives_way in [fits, |_| true] {
            for i in (0..sizes.len()).rev() {
                let over = taken(&sizes).saturating_sub(room);
                if gives_way(self.columns[i].width) {
                    sizes[i] = sizes[i].saturating_sub(over);
                }
            }
        }
        self.fill(&mut sizes, room);
        let mut x = 0;
        sizes
            .into_iter()
            .map(|w| {
                let place = ColumnPlace {
                    x: cells(x.min(room)),
                    w: cells(w),
                };
                if w > 0 {
                    x += w + GAP;
                }
                place
            })
            .collect()
    }

    /// Shares the room `sizes` leave between the columns that fill, the
    /// first of them taking what doesn't divide. Each that gets any gets a
    /// cell or more.
    fn fill(&self, sizes: &mut [usize], room: usize) {
        let filling: Vec<usize> = (self.columns.iter().enumerate())
            .filter(|(_, c)| c.width == ColumnWidth::Fill)
            .map(|(i, _)| i)
            .collect();
        let shown = sizes.iter().filter(|&&w| w > 0).count();
        let used = sizes.iter().sum::<usize>();
        let left = |n: usize| room.saturating_sub(used + gaps(shown + n));
        let Some(n) = (1..=filling.len()).rev().find(|&n| left(n) >= n) else {
            return;
        };
        let (each, over) = (left(n) / n, left(n) % n);
        for (k, &i) in filling.iter().take(n).enumerate() {
            sizes[i] = each + usize::from(k < over);
        }
    }
}

/// The cells columns `sizes` wide take, with the gaps between those that
/// have any.
fn taken(sizes: &[usize]) -> usize {
    let shown = sizes.iter().filter(|&&w| w > 0).count();
    sizes.iter().sum::<usize>() + gaps(shown)
}

/// The cells of the gaps between `shown` columns: one gap fewer than them.
fn gaps(shown: usize) -> usize {
    (1..shown).map(|_| GAP).sum()
}

fn cells(n: usize) -> i32 {
    i32::try_from(n).unwrap_or(i32::MAX)
}

/// One text of a row, in a pen's role.
///
/// Kind 3 of ADR-0039: build it with [`ColumnCell::new`], or from a string.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ColumnCell<C> {
    /// What it says, in the player's language.
    pub text: String,
    /// What it is, for the look to color.
    pub role: PenRole<C>,
}

impl<C> ColumnCell<C> {
    /// `text` as plain text.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            role: PenRole::Text,
        }
    }

    /// The same text in `role`.
    #[must_use]
    pub fn with_role(mut self, role: PenRole<C>) -> Self {
        self.role = role;
        self
    }
}

impl<C> From<&str> for ColumnCell<C> {
    fn from(text: &str) -> Self {
        Self::new(text)
    }
}

impl<C> From<String> for ColumnCell<C> {
    fn from(text: String) -> Self {
        Self::new(text)
    }
}

/// One row of a list: a cell for each column, or one across them all.
///
/// Kind 3 of ADR-0039: build it with [`ColumnRow::new`] or
/// [`ColumnRow::across`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ColumnRow<C> {
    /// The texts, left to right; one alone if [`across`](Self::across).
    /// A column past the last cell is blank.
    pub cells: Vec<ColumnCell<C>>,
    /// Whether the first cell runs over every column.
    pub spans: bool,
    /// Whether it can be chosen. One that can't has the color and the mark
    /// of what is off.
    pub enabled: bool,
}

impl<C> ColumnRow<C> {
    /// A row of `cells`, one for each column, enabled.
    pub fn new(cells: impl IntoIterator<Item = impl Into<ColumnCell<C>>>) -> Self {
        Self {
            cells: cells.into_iter().map(Into::into).collect(),
            spans: false,
            enabled: true,
        }
    }

    /// A row of one text across every column: an empty slot, an error.
    pub fn across(cell: impl Into<ColumnCell<C>>) -> Self {
        Self {
            cells: vec![cell.into()],
            spans: true,
            enabled: true,
        }
    }

    /// The same row, enabled or not.
    #[must_use]
    pub fn with_enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// The cell of column `i`, if the row has one of its own for it.
    fn cell(&self, i: usize) -> Option<&ColumnCell<C>> {
        self.cells.get(i).filter(|_| !self.spans)
    }
}

/// A list as it is this frame, for [`PanelPen::columns`].
///
/// Kind 3 of ADR-0039: build it with [`TextColumnsView::new`] and assign the
/// rest. With a [`Menu`](super::Menu) of one item for each row, `widget`,
/// `focused` and `first_shown` are the menu's
/// [`widget`](super::Menu::widget), [`focus`](super::Menu::focus) and its
/// view's [`first_shown`](super::MenuView::first_shown).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct TextColumnsView<C> {
    /// The columns.
    pub columns: TextColumns,
    /// The rows, all of them, also those scrolled out.
    pub rows: Vec<ColumnRow<C>>,
    /// The widget key its hit areas are recorded under.
    pub widget: WidgetKey,
    /// The row the focus is on, if the list has it.
    pub focused: Option<usize>,
    /// The first row shown.
    pub first_shown: usize,
}

impl<C> TextColumnsView<C> {
    /// `rows` under `columns`, from the first, with no focus.
    pub fn new(columns: TextColumns, rows: Vec<ColumnRow<C>>) -> Self {
        Self {
            columns,
            rows,
            widget: WidgetKey::default(),
            focused: None,
            first_shown: 0,
        }
    }
}

impl<G: GameData> PanelPen<'_, G> {
    /// Paints `view` from row `y`: the headings in the highlight, if a column
    /// has one, then at most `rows_shown` rows from
    /// [`first_shown`](TextColumnsView::first_shown), over the panel's
    /// [`size`](Self::size) columns ([`TextColumns::measure`]). A text too
    /// long for its column ends in `…`.
    ///
    /// The focused row is a bar ([`focus_row`](Self::focus_row)), and a row
    /// that isn't enabled has the color and the mark of what is off. Rows
    /// left out are marked in the free column on the right: `▲` on the
    /// heading row, or on the first row with no heading, and `▼` on the last.
    /// The list is a hit area of the view's widget ([`Hit::AREA`]), and each
    /// row shown one with its index. Nothing is painted past the panel.
    ///
    /// A picture is the painter's: [`TextColumns::measure`] with the same
    /// rows and `size().0` gives the column to draw it over.
    ///
    /// ```
    /// use shuyi_ui::frame::{Cell, GlyphBuffer, Rgb};
    /// use shuyi_ui::widgets::{
    ///     ColumnRow, ColumnWidth, PanelPen, TextColumn, TextColumns, TextColumnsView,
    /// };
    ///
    /// let columns = TextColumns::new(vec![
    ///     TextColumn::new(ColumnWidth::Fill).with_heading("Seed"),
    ///     TextColumn::new(ColumnWidth::Fit).right().with_heading("Cost"),
    /// ]);
    /// let rows = vec![ColumnRow::new(["Turnip", "20"]), ColumnRow::new(["Melon", "80"])];
    /// let view = TextColumnsView::new(columns, rows);
    ///
    /// let ctx = shuyi_ui::toy::ctx();
    /// let (white, black) = (Rgb::new(255, 255, 255), Rgb::new(0, 0, 0));
    /// let mut buf = GlyphBuffer::new(16, 5, Cell::new(' ', white, black));
    /// let screen = buf.bounds();
    /// PanelPen::open(&ctx, &mut buf, screen, None).columns(0, 2, &view);
    /// let row = |y| (0..16).map(|x| buf.get(x, y).unwrap().glyph).collect::<String>();
    /// assert_eq!(row(1), "│ Seed    Cost │");
    /// assert_eq!(row(2), "│ Turnip    20 │");
    /// ```
    pub fn columns(&mut self, y: i32, rows_shown: usize, view: &TextColumnsView<G::Colors>) {
        let (width, height) = self.size();
        let places = view
            .columns
            .measure(&view.rows, width, self.buffer().widths());
        let headed = view.columns.has_headings();
        let top = y.saturating_add(i32::from(headed));
        let first = view.first_shown.min(view.rows.len());
        // No more rows than the panel has under the heading.
        let room = usize::try_from(height.saturating_sub(top)).unwrap_or(0);
        let shown = rows_shown.min(room).min(view.rows.len() - first);
        let above = first > 0;
        let below = first + shown < view.rows.len();
        let all = top.saturating_add(cells(shown)).saturating_sub(y);
        let inside = self.rect(-1, 0, width.saturating_add(2), height);
        let list = self.rect(-1, y, width.saturating_add(2), all);
        if let Some(area) = list.intersect(&inside) {
            self.buffer().hit_cells(area, view.widget, Hit::AREA);
        }
        if headed {
            for (column, place) in view.columns.columns.iter().zip(&places) {
                if let Some(heading) = &column.heading {
                    self.in_column(*place, y, column.side, PenRole::Highlight, heading);
                }
            }
            if above && shown > 0 {
                self.margin_mark(y, '▲');
            }
        }
        let rows = view.rows.iter().enumerate().skip(first).take(shown);
        for (k, (index, row)) in rows.enumerate() {
            let at = top.saturating_add(cells(k));
            let item = u32::try_from(index).unwrap_or(Hit::AREA);
            if let Some(hit) = self.row(at) {
                self.buffer().hit_cells(hit, view.widget, item);
            }
            let paint = |pen: &mut Self| {
                pen.column_row(at, row, &view.columns, &places);
                if above && !headed && k == 0 {
                    pen.margin_mark(at, '▲');
                }
                if below && k + 1 == shown {
                    pen.margin_mark(at, '▼');
                }
            };
            if view.focused == Some(index) {
                self.focus_row(at, row.enabled, paint);
            } else {
                if !row.enabled {
                    self.mark_off_row(at);
                }
                paint(self);
            }
        }
    }

    /// The texts of `row` on row `y`.
    fn column_row(
        &mut self,
        y: i32,
        row: &ColumnRow<G::Colors>,
        columns: &TextColumns,
        places: &[ColumnPlace],
    ) {
        let role = |cell: &ColumnCell<G::Colors>| {
            if row.enabled { cell.role } else { PenRole::Off }
        };
        if row.spans {
            let whole = ColumnPlace {
                x: 0,
                w: self.size().0,
            };
            if let Some(cell) = row.cells.first() {
                self.in_column(whole, y, ColumnSide::Left, role(cell), &cell.text);
            }
            return;
        }
        for ((column, place), cell) in columns.columns.iter().zip(places).zip(&row.cells) {
            self.in_column(*place, y, column.side, role(cell), &cell.text);
        }
    }

    /// `text` on the `side` of the column at `place`, cut to its cells.
    fn in_column(
        &mut self,
        place: ColumnPlace,
        y: i32,
        side: ColumnSide,
        role: PenRole<G::Colors>,
        text: &str,
    ) {
        let at = self.rect(place.x, y, 1, 1);
        let room = usize::try_from(place.w).unwrap_or(0);
        let shown = self.buffer().cut_text((at.x, at.y), text, room);
        let x = match side {
            ColumnSide::Left => place.x,
            ColumnSide::Right => place
                .x
                .saturating_add(place.w)
                .saturating_sub(self.buffer().text_cells(&shown)),
        };
        // The row's mark, if it is off, is the row's alone.
        self.unmarked(x, y, role, &shown);
    }
}

#[cfg(test)]
mod tests;
