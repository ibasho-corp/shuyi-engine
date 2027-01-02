//! The text a frame had no room for ([`LostText`]): printed past the
//! buffer's edge, or cut to its box. A buffer notes it only while something
//! watches ([`GlyphBuffer::watch_lost_text`]), as a test that every screen
//! fits does; a frame that is only shown notes nothing.

use crate::prelude::*;

use shuyi_assets::lang::text_width;

use super::GlyphBuffer;
use crate::frame::draw::cut;
use crate::text::StyledText;

/// Text some of which a frame doesn't show, because it was printed past
/// the buffer's edge or cut to the cells it had.
#[derive(Clone, PartialEq, Eq, Debug, Hash)]
#[non_exhaustive]
pub struct LostText {
    /// The whole text, as it was printed or before it was cut.
    pub text: String,
    /// The column it starts in, past the buffer's edge too.
    pub x: i32,
    /// The row it is on, past the buffer's edge too.
    pub y: i32,
}

/// Whether `text` says something: a frame's lines and marks past an edge
/// are no text lost.
fn has_words(text: &str) -> bool {
    text.chars().any(char::is_alphanumeric)
}

impl GlyphBuffer {
    /// Notes the text `other` lost as lost here, `(dx, dy)` cells from its
    /// place: for a part of this frame drawn in a buffer of its own.
    pub(crate) fn note_lost_of(&mut self, other: &GlyphBuffer, (dx, dy): (i32, i32)) {
        for lost in other.lost_text() {
            self.note_lost(
                (lost.x.saturating_add(dx), lost.y.saturating_add(dy)),
                &lost.text,
            );
        }
    }

    /// Notes the text it has no room for from now on
    /// ([`lost_text`](Self::lost_text)), forgetting what it noted, or no
    /// longer does. A new buffer doesn't.
    pub fn watch_lost_text(&mut self, on: bool) {
        self.whole.change(|whole| whole.lost = on.then(Vec::new));
    }

    /// Whether it notes the text it has no room for.
    pub fn watches_lost_text(&self) -> bool {
        self.whole.get().is_some_and(|whole| whole.lost.is_some())
    }

    /// The text noted since [`watch_lost_text`](Self::watch_lost_text), in
    /// the order it was drawn: printed past an edge
    /// ([`print`](Self::print) and its like), or cut to its cells
    /// ([`cut_text`](Self::cut_text) and what cuts with it). Only text with
    /// a letter or a digit in it. A text run says itself whether it is
    /// [cut](super::TextRun::cut).
    ///
    /// ```
    /// use shuyi_ui::frame::{Cell, GlyphBuffer, Rgb};
    /// let (white, black) = (Rgb::new(255, 255, 255), Rgb::new(0, 0, 0));
    /// let mut buf = GlyphBuffer::new(8, 1, Cell::new(' ', white, black));
    /// buf.watch_lost_text(true);
    /// buf.print(0, 0, "Options", white, black);
    /// assert!(buf.lost_text().is_empty());
    /// buf.print(4, 0, "Options", white, black);
    /// assert_eq!(buf.lost_text()[0].text, "Options");
    /// ```
    pub fn lost_text(&self) -> &[LostText] {
        let noted = self.whole.get().and_then(|whole| whole.lost.as_deref());
        noted.unwrap_or_default()
    }

    /// `text`, to be printed from `(x, y)`, in at most `width` cells
    /// ([`cut`]), noted as lost if it is cut
    /// ([`lost_text`](Self::lost_text)).
    pub fn cut_text(&mut self, (x, y): (i32, i32), text: &str, width: usize) -> String {
        if text_width(text, &self.widths) > width {
            self.note_lost((x, y), text);
        }
        cut(text, width, &self.widths)
    }

    /// [`cut_text`](Self::cut_text) of styled text ([`StyledText::cut`]).
    pub fn cut_styled(
        &mut self,
        (x, y): (i32, i32),
        text: &StyledText,
        width: usize,
    ) -> StyledText {
        if self.watches_lost_text() && text.width(&self.widths) > width {
            self.note_lost((x, y), &text.plain());
        }
        text.cut(width, &self.widths)
    }

    /// Notes `text`, `cells` wide and printed from `(x, y)`, if some of it
    /// is past an edge.
    pub(super) fn note_past_edges(&mut self, (x, y): (i32, i32), text: &str, cells: usize) {
        let end = i64::from(x).saturating_add(i64::try_from(cells).unwrap_or(i64::MAX));
        let on_a_row = (0..i32::from(self.spec.rows)).contains(&y);
        if !on_a_row || x < 0 || end > i64::from(self.spec.cols) {
            self.note_lost((x, y), text);
        }
    }

    /// Notes `text` if something watches.
    pub(crate) fn note_lost(&mut self, (x, y): (i32, i32), text: &str) {
        if let Some(lost) = self.whole.lost_mut()
            && has_words(text)
        {
            lost.push(LostText {
                text: text.to_owned(),
                x,
                y,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::{Cell, Rgb};
    use shuyi_assets::font::CellWidths;

    const INK: Rgb = Rgb::new(200, 200, 200);
    const PAPER: Rgb = Rgb::new(0, 0, 0);

    fn watched(cols: u16, rows: u16) -> GlyphBuffer {
        let mut buf = GlyphBuffer::new(cols, rows, Cell::new(' ', INK, PAPER));
        buf.watch_lost_text(true);
        buf
    }

    fn noted(buf: &GlyphBuffer) -> Vec<(&str, i32, i32)> {
        let lost = buf.lost_text().iter();
        lost.map(|l| (l.text.as_str(), l.x, l.y)).collect()
    }

    #[test]
    fn text_is_lost_from_the_first_cell_past_an_edge() {
        let mut buf = watched(5, 2);
        // Up to each edge, all of it shows.
        buf.print(0, 0, "exact", INK, PAPER);
        buf.print_fg(1, 1, "four", INK);
        assert_eq!(noted(&buf), []);
        buf.print(1, 0, "right", INK, PAPER);
        buf.print_fg(-1, 0, "left", INK);
        buf.print(0, -1, "above", INK, PAPER);
        buf.print(0, 2, "below", INK, PAPER);
        let expected = [
            ("right", 1, 0),
            ("left", -1, 0),
            ("above", 0, -1),
            ("below", 0, 2),
        ];
        assert_eq!(noted(&buf), expected);
        // Watching again starts over, and a frame's lines are no text.
        buf.watch_lost_text(true);
        buf.print(3, 0, "───", INK, PAPER);
        assert_eq!(noted(&buf), []);
        assert!(buf.watches_lost_text());
    }

    #[test]
    fn styled_text_is_noted_whole_and_once() {
        let mut buf = watched(6, 1);
        let mut text = StyledText::new();
        text.push_key("f").push_plain(" yes");
        buf.print_styled(1, 0, &text, |_| (INK, None));
        assert_eq!(noted(&buf), []);
        buf.print_styled(2, 0, &text, |_| (INK, None));
        assert_eq!(noted(&buf), [("f yes", 2, 0)]);
    }

    #[test]
    fn a_text_cut_to_its_cells_is_noted_as_it_was() {
        let mut buf = watched(20, 3);
        assert_eq!(buf.cut_text((2, 1), "Enter", 5), "Enter");
        assert_eq!(noted(&buf), []);
        assert_eq!(buf.cut_text((2, 1), "Enter", 4), "Ent…");
        let styled = StyledText::from("Backspace".to_owned());
        assert_eq!(buf.cut_styled((0, 2), &styled, 9), styled);
        assert_eq!(noted(&buf), [("Enter", 2, 1)]);
        let cut = buf.cut_styled((0, 2), &styled, 8);
        assert_eq!(cut, styled.cut(8, &CellWidths::NARROW));
        assert_eq!(noted(&buf), [("Enter", 2, 1), ("Backspace", 0, 2)]);
    }

    #[test]
    fn a_panels_title_and_a_centred_text_are_noted_when_cut() {
        use crate::frame::glyph_buffer::Rect;
        use crate::frame::{BoxStyle, draw::PanelLook};
        let look = PanelLook::new(BoxStyle::Single, INK, PAPER);
        let mut buf = watched(20, 6);
        buf.panel(Rect::new(0, 0, 13, 3), &look, Some("Options"));
        buf.print_centered(Rect::new(1, 3, 7, 1), "Options", INK);
        buf.print_cut(1, 4, 7, "Options", INK);
        assert_eq!(noted(&buf), []);
        buf.panel(Rect::new(0, 0, 9, 3), &look, Some("Options"));
        // Too narrow for a letter of it.
        buf.panel(Rect::new(0, 0, 3, 3), &look, Some("Title"));
        buf.print_centered(Rect::new(1, 3, 6, 1), "Options", INK);
        buf.print_centered(Rect::new(1, 5, 0, 1), "nowhere", INK);
        buf.print_cut(1, 4, 6, "Options", INK);
        let texts: Vec<_> = noted(&buf).iter().map(|n| n.0).collect();
        assert_eq!(texts, ["Options", "Title", "Options", "nowhere", "Options"]);
        assert_eq!(
            noted(&buf)[2..],
            [("Options", 1, 3), ("nowhere", 1, 5), ("Options", 1, 4)]
        );
    }

    #[test]
    fn a_buffer_notes_nothing_unless_watched_and_is_equal_whatever_it_noted() {
        let mut buf = watched(2, 1);
        let mut plain = buf.clone();
        plain.watch_lost_text(false);
        for buf in [&mut buf, &mut plain] {
            buf.print(0, 0, "abc", INK, PAPER);
        }
        assert!(!plain.watches_lost_text());
        assert_eq!((plain.lost_text().len(), buf.lost_text().len()), (0, 1));
        assert_eq!(buf, plain);
        plain.clone_from(&buf);
        assert_eq!(noted(&plain), [("abc", 0, 0)]);
        // Clearing the frame keeps the notes and the glyph scale, and
        // what is left over the frame goes.
        let mut big = watched(2, 1).with_glyph_scale(2);
        big.print(0, 0, "abc", INK, PAPER);
        big.set_shake(1, 0);
        big.fill_rect(big.bounds(), Cell::new(' ', INK, PAPER));
        assert_eq!((big.glyph_scale(), big.shake()), (2, (0, 0)));
        assert_eq!(noted(&big), [("abc", 0, 0)]);
        assert_ne!(big, watched(2, 1));
    }
}
