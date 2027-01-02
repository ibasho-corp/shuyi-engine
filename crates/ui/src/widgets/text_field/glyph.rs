//! The glyph look of a text field: its text in one row, the selection and
//! the character the caret is before in a focused item's colours, and a `_`
//! for the caret after the last one. Nothing here decides what it shows.
//!
//! Its row records the pointer's hit areas under the view's key
//! ([`TextFieldView::widget`]), as [`TextField::point`] reads them.
//!
//! [`TextField::point`]: super::TextField::point

use super::TextFieldView;
use crate::frame::color::{EngineColor, Palette, Rgb};
use crate::frame::glyph_buffer::{Cell, GlyphBuffer, Rect};
use crate::frame::hit::grid_item;

/// Paints `view` in the first row of `rect`, from its first character shown
/// to the last that fits whole, on the palette's panel colour. The caret's
/// cell is the buffer's text caret ([`GlyphBuffer::set_text_caret`]). With a
/// selection, the caret has no cell of its own inside the text.
pub fn paint(palette: &Palette, buf: &mut GlyphBuffer, rect: Rect, view: &TextFieldView) {
    let bg = palette.engine(EngineColor::Panel);
    let row = Rect::new(rect.x, rect.y, rect.w, 1);
    buf.fill_rect(row, Cell::new(' ', bg, bg));
    paint_on(palette, buf, row, view, bg);
}

/// [`paint`] over the cells there, its text on `bg`.
pub(in crate::widgets) fn paint_on(
    palette: &Palette,
    buf: &mut GlyphBuffer,
    rect: Rect,
    view: &TextFieldView,
    bg: Rgb,
) {
    let (ink, bar) = (
        palette.engine(EngineColor::Text),
        palette.engine(EngineColor::Focus),
    );
    let caret = view.caret..view.caret + 1;
    let lit = view.selection.as_ref().unwrap_or(&caret);
    // The `_` after the text is never lit.
    let chars = view.text.chars().map(Some).chain([None]);
    let mut x = rect.x;
    // The character the cells left over stand for: the first that doesn't
    // fit, or past the end.
    let mut stand_in = view.text.chars().count();
    for (at, c) in chars.enumerate().skip(view.first) {
        let mut one = [0; 4];
        let shown: &str = match c {
            Some(c) => c.encode_utf8(&mut one),
            None if at == view.caret => "_",
            None => break,
        };
        let w = buf.text_cells(shown);
        if x + w > rect.x + rect.w {
            stand_in = at;
            break;
        }
        let (fg, under) = if c.is_some() && lit.contains(&at) {
            (bg, bar)
        } else {
            (ink, bg)
        };
        buf.print(x, rect.y, shown, fg, under);
        if at == view.caret {
            buf.set_text_caret(x, rect.y);
        }
        let cells = Rect::new(x, rect.y, w, 1);
        buf.hit_cells(cells, view.widget, grid_item(view.first, at));
        x += w;
    }
    let left = Rect::new(x, rect.y, rect.x + rect.w - x, 1);
    if left.w > 0 {
        buf.hit_cells(left, view.widget, grid_item(view.first, stand_in));
    }
}
