//! A text size the player picks ([`TextSize`]): the font drawn at a whole
//! scale, in cells that many times bigger, fewer of which fit the frame.

use super::ConsoleSpec;

/// The biggest scale a [`TextSize`] draws the font at.
pub const MAX_GLYPH_SCALE: u8 = 3;

/// A text size the game offers
/// ([`GameData::text_sizes`](crate::GameData::text_sizes)): its name, and
/// how many times its size the font is drawn at. Whole numbers only, as a
/// pixel font blurs at any other.
///
/// Kind 2 of ADR-0039: build it with [`TextSize::new`].
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash)]
#[non_exhaustive]
pub struct TextSize {
    /// The text key of the name an options screen shows
    /// ([`Ctx::text`](crate::Ctx::text)).
    pub label: &'static str,
    /// How many console pixels a pixel of the font is, 1 to
    /// [`MAX_GLYPH_SCALE`].
    pub glyph_scale: u8,
}

impl TextSize {
    /// The size named by the text key `label`, the font drawn
    /// `glyph_scale` times its size (held to 1 to [`MAX_GLYPH_SCALE`]).
    pub const fn new(label: &'static str, glyph_scale: u8) -> Self {
        let glyph_scale = match glyph_scale {
            0 => 1,
            1..=MAX_GLYPH_SCALE => glyph_scale,
            _ => MAX_GLYPH_SCALE,
        };
        Self { label, glyph_scale }
    }

    /// The console a game whose own is `first` has at this size, and the
    /// scale its glyphs are drawn at: cells that many times bigger, as many
    /// as fit `first`'s frame. What is left over, less than a cell each
    /// way, is no part of the frame, which is that much smaller. A scale at
    /// which not one cell fits is the biggest at which one does.
    ///
    /// ```
    /// use shuyi_ui::frame::{ConsoleSpec, TextSize};
    /// let large = TextSize::new("text_size.large", 2);
    /// let (console, scale) = large.on(ConsoleSpec::text(80, 25));
    /// assert_eq!((console.cols, console.rows), (40, 12));
    /// assert_eq!((console.cell_w, console.cell_h, scale), (16, 32, 2));
    /// ```
    pub fn on(self, first: ConsoleSpec) -> (ConsoleSpec, u8) {
        let fits = |scale: u16| {
            scale <= first.cols
                && scale <= first.rows
                && first.cell_w.checked_mul(scale).is_some()
                && first.cell_h.checked_mul(scale).is_some()
        };
        // `glyph_scale` is public: a game may have set one out of range.
        let wanted = self.glyph_scale.clamp(1, MAX_GLYPH_SCALE);
        let scale = (2..=wanted).rev().find(|&s| fits(s.into())).unwrap_or(1);
        let by = u16::from(scale);
        let console = ConsoleSpec {
            cols: first.cols / by,
            rows: first.rows / by,
            cell_w: first.cell_w.saturating_mul(by),
            cell_h: first.cell_h.saturating_mul(by),
        };
        (console, scale)
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    #[test]
    fn the_columns_and_rows_at_each_scale() {
        let on = |scale, first| {
            let (c, s) = TextSize::new("size", scale).on(first);
            (c.cols, c.rows, c.cell_w, c.cell_h, s)
        };
        let first = ConsoleSpec::text(80, 25);
        assert_eq!(on(1, first), (80, 25, 8, 16, 1));
        assert_eq!(on(2, first), (40, 12, 16, 32, 2));
        assert_eq!(on(3, first), (26, 8, 24, 48, 3));
        // A console one cell high has room for no bigger cell, and one of
        // two cells for a cell twice as big.
        assert_eq!(on(3, ConsoleSpec::text(80, 1)), (80, 1, 8, 16, 1));
        assert_eq!(on(3, ConsoleSpec::text(2, 25)), (1, 12, 16, 32, 2));
        // A cell whose side doesn't fit a `u16` is not made.
        let mut wide = first;
        wide.cell_w = 40_000;
        assert_eq!(on(2, wide), (80, 25, 40_000, 16, 1));
        let mut high = first;
        high.cell_h = 40_000;
        assert_eq!(on(2, high), (80, 25, 8, 40_000, 1));
    }

    #[test]
    fn a_scale_is_held_to_what_the_font_is_drawn_at() {
        let made = [0, 1, 2, 3, 4, 255].map(|s| TextSize::new("size", s).glyph_scale);
        assert_eq!(made, [1, 1, 2, 3, 3, 3]);
        let mut size = TextSize::new("size", 1);
        size.glyph_scale = 9;
        assert_eq!(size.on(ConsoleSpec::text(80, 25)).1, 3);
    }

    proptest! {
        #[test]
        fn every_cell_lies_inside_the_first_sizes_frame(
            (cols, rows) in (1_u16..300, 1_u16..300),
            (cell_w, cell_h) in (1_u16..64, 1_u16..64),
            scale in any::<u8>(),
        ) {
            let first = ConsoleSpec { cols, rows, cell_w, cell_h };
            let (console, glyph_scale) = TextSize::new("size", scale).on(first);
            prop_assert!(console.cols >= 1 && console.rows >= 1);
            let ((w, h), (first_w, first_h)) = (console.px(), first.px());
            prop_assert!(w <= first_w && h <= first_h);
            // Less than a cell is left over each way.
            prop_assert!(first_w - w < i32::from(console.cell_w));
            prop_assert!(first_h - h < i32::from(console.cell_h));
            prop_assert_eq!(console.cell_w, cell_w * u16::from(glyph_scale));
            prop_assert_eq!(console.cell_h, cell_h * u16::from(glyph_scale));
        }
    }
}
