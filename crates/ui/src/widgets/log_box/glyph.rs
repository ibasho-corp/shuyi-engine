//! The glyph look of a [`LogBox`](super::LogBox): the rows on the panel's
//! colour, the newest at the bottom, `▲` and `▼` in the last column where
//! rows are above or below. Another look is another `paint` of the same
//! view.

use super::LogView;
use crate::ctx::{Ctx, GameData};
use crate::frame::color::EngineColor;
use crate::frame::glyph_buffer::{Cell, GlyphBuffer, Rect};

/// Paints `view` in `rect`.
pub fn paint<G: GameData>(ctx: &Ctx<G>, view: &LogView, buf: &mut GlyphBuffer, rect: Rect) {
    let c = |e| ctx.palette.engine(e);
    let bg = c(EngineColor::Panel);
    buf.fill_rect(rect, Cell::new(' ', bg, bg));
    let bottom = rect.y.saturating_add(rect.h);
    for (row, y) in view.rows.iter().rev().zip((rect.y..bottom).rev()) {
        row.paint(ctx, buf, (rect.x, y), bg);
    }
    let x = rect.x.saturating_add(rect.w).saturating_sub(1);
    let dim = c(EngineColor::TextDim);
    if view.above && rect.h > 0 {
        buf.print(x, rect.y, "▲", dim, bg);
    }
    if view.below && rect.h > 0 {
        buf.print(x, bottom - 1, "▼", dim, bg);
    }
}
