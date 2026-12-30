//! The glyph look of a [`Count`](super::Count): paints a [`CountView`] in
//! a box over whatever is under it. From the second row inside, each line
//! centred: the question, `▲`, the number of the most (`3 / 5`), `▼`, the
//! note, if any, and Done and Cancel, if shown. An arrow dims at its end.
//! The box is in the look the game gives a [`PanelKind::Question`], from a
//! question's own ([`crate::widgets::ask::glyph::look`]). Another look is
//! another painter of the same view.
//!
//! It records the pointer's hit areas under the view's key
//! ([`CountView::widget`]), in this order, so the later win:
//! [`Count::OUTSIDE`] over the whole frame, the box as [`Hit::AREA`], then
//! the up arrow (item 0), the down arrow (item 1), Done (item 2) and Cancel
//! (item 3). An arrow's area is the arrow and the cell either side, a
//! mark's its name and the cell either side. A game's own painter records
//! the same, so [`Count::point`](super::Count::point) finds them.

use super::view::CountView;
use super::{CANCEL, Count, DONE, DOWN, UP};
use crate::ctx::{Ctx, GameData};
use crate::frame::color::EngineColor;
use crate::frame::draw::PanelKind;
use crate::frame::glyph_buffer::{GlyphBuffer, Rect};
use crate::frame::hit::Hit;
use crate::prelude::*;
use crate::widgets::ask::glyph as ask;
use shuyi_assets::font::CellWidths;
use shuyi_assets::lang::text_width;

/// Cells between Done and Cancel.
const MARK_GAP: i32 = 3;

/// The width of `text` in cells.
fn cells(text: &str, widths: &CellWidths) -> i32 {
    i32::try_from(text_width(text, widths)).unwrap_or(0)
}

/// The cells Done and Cancel take, each with a space either side.
fn marks_width(marks: &[String; 2], widths: &CellWidths) -> i32 {
    let names: i32 = marks.iter().map(|m| cells(m, widths) + 2).sum();
    names + MARK_GAP
}

/// The size of the box `view` is painted in, measured with `widths`: its
/// widest line and a margin of two cells either side, the number's line
/// counted at its widest, so the box keeps its size as the number changes.
pub(super) fn size(view: &CountView, widths: &CellWidths) -> (i32, i32) {
    let widest = cells(&view.text, widths)
        .max(cells(&format!("{0} / {0}", view.max), widths))
        .max(view.note.as_ref().map_or(0, |n| cells(n, widths)))
        .max(view.marks.as_ref().map_or(0, |m| marks_width(m, widths)));
    let lines = 4 + i32::from(view.note.is_some()) + i32::from(view.marks.is_some());
    // The lines, a blank row above and below, and the border.
    (widest + 4, lines + 4)
}

/// The box `view` is painted in on `buf`, in the middle: as wide as its
/// widest line and a margin of two cells either side.
pub fn rect(view: &CountView, buf: &GlyphBuffer) -> Rect {
    let (w, h) = size(view, buf.widths());
    Rect::centered_in(buf.bounds(), w, h)
}

/// Paints `view` in the box `rect` ([`rect`], or one the
/// screen places, at least as large or its text runs over the border), and
/// records its hit areas (the module's docs say which).
pub fn paint_in<G: GameData>(ctx: &Ctx<G>, view: &CountView, rect: Rect, buf: &mut GlyphBuffer) {
    let c = |e| ctx.palette.engine(e);
    let look = ctx.panel_look(PanelKind::Question, ask::look(&ctx.palette));
    let (bg, text) = (look.bg, c(EngineColor::Text));
    let frame = buf.pixel_bounds();
    buf.hit(frame, view.widget, Count::OUTSIDE);
    buf.panel(rect, &look, None);
    buf.hit_cells(rect, view.widget, Hit::AREA);

    let number = format!("{} / {}", view.value, view.max);
    let centred = |w: i32| rect.x + (rect.w - w) / 2;
    let line = |buf: &mut GlyphBuffer, y, line: &str, color| {
        let x = centred(cells(line, buf.widths()));
        buf.print(x, y, line, color, bg);
    };
    let mut y = rect.y + 2;
    line(buf, y, &view.text, c(EngineColor::Highlight));
    for (glyph, item, at_end) in [("▲", UP, view.at_max()), ("▼", DOWN, view.at_min())] {
        // The number stands between the two arrows.
        y += if item == UP { 1 } else { 2 };
        let color = if at_end {
            c(EngineColor::TextDim)
        } else {
            text
        };
        line(buf, y, glyph, color);
        buf.hit_cells(Rect::new(centred(1) - 1, y, 3, 1), view.widget, item);
    }
    line(buf, y - 1, &number, text);
    if let Some(note) = &view.note {
        y += 1;
        line(buf, y, note, text);
    }
    if let Some(marks) = &view.marks {
        y += 1;
        let mut x = centred(marks_width(marks, buf.widths()));
        for (name, item) in marks.iter().zip([DONE, CANCEL]) {
            let w = cells(name, buf.widths()) + 2;
            buf.print(x, y, &format!(" {name} "), text, bg);
            buf.hit_cells(Rect::new(x, y, w, 1), view.widget, item);
            x += w + MARK_GAP;
        }
    }
}
