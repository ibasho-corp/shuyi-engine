//! The glyph look of the history screen: the console cleared, the title
//! centered on the first row, the rows from the third one, `▲` and `▼` in
//! the last column where rows are above or below, and the help on the last
//! row; the Back mark at the left of the second row
//! ([`paint_back_mark`]). Another look is another `paint` of the same view.

use super::LogHistoryView;
use crate::ctx::{Ctx, GameData};
use crate::frame::color::EngineColor;
use crate::frame::draw::PanelKind;
use crate::frame::glyph_buffer::{Cell, GlyphBuffer};
use crate::screens::{paint_back_mark, print_centered, print_centered_styled};

/// Paints `view` over the whole of `buf`.
pub fn paint<G: GameData>(ctx: &Ctx<G>, view: &LogHistoryView, buf: &mut GlyphBuffer) {
    let c = |e| ctx.palette.engine(e);
    let bg = c(EngineColor::Background);
    buf.fill_rect(buf.bounds(), Cell::new(' ', bg, bg));
    print_centered(buf, 0, &view.title, c(EngineColor::Highlight), bg);
    let dim = c(EngineColor::TextDim);
    let last = i32::from(buf.height()) - 1;
    if let Some(empty) = &view.empty {
        print_centered(buf, 2, empty, dim, bg);
    }
    for (row, y) in view.rows.iter().zip(2..) {
        row.paint(ctx, buf, (1, y), bg);
    }
    let x = i32::from(buf.width()) - 1;
    if view.above {
        buf.print(x, 2, "▲", dim, bg);
    }
    if view.below {
        buf.print(x, last - 2, "▼", dim, bg);
    }
    if let Some(back) = &view.back {
        let on = (PanelKind::Menu, bg);
        paint_back_mark(ctx, back, buf, (0, 1), on, &ctx.widget_look());
    }
    let help = ctx.palette.text_colors_on(dim, bg);
    print_centered_styled(buf, last, &view.help, help);
}
