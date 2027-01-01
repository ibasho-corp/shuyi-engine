//! [`LineSpacing`]: the empty rows between the lines of a wrapped text.

use crate::prelude::*;

/// The empty rows between two lines of one wrapped text, in cells: none
/// by default. A game says it from its settings
/// ([`GameData::line_spacing`](crate::GameData::line_spacing)), a screen
/// reads it ([`Ctx::line_spacing`](crate::Ctx::line_spacing)), and the
/// text box pages by what then fits
/// ([`TextBox::set_line_spacing`](crate::dialogue::TextBox::set_line_spacing)).
///
/// ```
/// use shuyi_ui::text::LineSpacing;
/// let loose = LineSpacing::new(1);
/// // The third line is on the fifth row, and six rows hold three lines.
/// assert_eq!(loose.row_of(2), 4);
/// assert_eq!(loose.lines_in(6), 3);
/// assert_eq!(loose.rows_of(3), 5);
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct LineSpacing {
    rows: u8,
}

impl LineSpacing {
    /// `rows` empty rows between two lines.
    #[must_use]
    pub const fn new(rows: u8) -> Self {
        Self { rows }
    }

    /// The empty rows between two lines.
    #[must_use]
    pub const fn rows(self) -> u8 {
        self.rows
    }

    /// The row of line `n`, counted from the first line's.
    #[must_use]
    pub fn row_of(self, n: usize) -> usize {
        n.saturating_mul(usize::from(self.rows) + 1)
    }

    /// The rows `lines` lines take, from the first to the last.
    #[must_use]
    pub fn rows_of(self, lines: usize) -> usize {
        lines
            .checked_sub(1)
            .map_or(0, |last| self.row_of(last).saturating_add(1))
    }

    /// How many lines `rows` rows hold.
    #[must_use]
    pub fn lines_in(self, rows: usize) -> usize {
        rows.div_ceil(usize::from(self.rows) + 1)
    }

    /// `lines` of one wrapped text with the empty rows between them, each
    /// `blank`: for a painter of one line a row.
    pub(crate) fn spread<T>(self, lines: Vec<T>, blank: impl Fn() -> T) -> Vec<T> {
        let mut rows = Vec::with_capacity(self.rows_of(lines.len()));
        for (n, line) in lines.into_iter().enumerate() {
            rows.resize_with(self.row_of(n), &blank);
            rows.push(line);
        }
        rows
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn a_spacing_says_its_rows() {
        assert_eq!(LineSpacing::default().rows(), 0);
        assert_eq!(LineSpacing::new(3).rows(), 3);
    }

    #[test]
    fn the_tallest_box_holds_every_line_that_fits() {
        let half = usize::MAX / 2 + 1;
        assert_eq!(LineSpacing::new(1).lines_in(usize::MAX), half);
        assert_eq!(LineSpacing::new(1).lines_in(0), 0);
    }

    proptest! {
        #[test]
        fn the_lines_a_box_holds_are_the_most_that_fit(spacing in 0u8..5, rows in 0usize..40) {
            let spacing = LineSpacing::new(spacing);
            let lines = spacing.lines_in(rows);
            prop_assert!(spacing.rows_of(lines) <= rows);
            prop_assert!(spacing.rows_of(lines + 1) > rows);
        }
    }
}
