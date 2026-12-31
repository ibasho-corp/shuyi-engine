//! The glyph look of a question screen: the question over the box of its
//! answers, centred, and the help line at the bottom. A list too long for
//! the screen scrolls. Everything about the look lives here; nothing here
//! decides what the screen shows. Another look is another `paint` of the
//! same view
//! ([`QuestionScreen::painted_by`](super::QuestionScreen::painted_by)).
//!
//! The answers' box records the pointer's hit areas
//! ([`menu::glyph::paint_in`](crate::widgets::menu::glyph::paint_in)). A
//! game's own painter records the same.

use super::view::QuestionView;
use crate::ctx::{Ctx, GameData};
use crate::frame::color::EngineColor;
use crate::frame::glyph_buffer::{Cell, GlyphBuffer};
use crate::screens::{center_x, print_centered, print_centered_styled};
use crate::widgets::menu::glyph::{MenuFrame, paint_in, size_in};

/// Rows of the screen that are not the answers' box's inside: the question
/// and the gap under it, the box's border, and the gap and help line.
const AROUND: i32 = 6;

/// Paints `view` over the whole of `buf`.
pub fn paint<G: GameData>(ctx: &Ctx<G>, view: &QuestionView, buf: &mut GlyphBuffer) {
    let c = |e| ctx.palette.engine(e);
    let black = c(EngineColor::Background);
    buf.fill_rect(buf.bounds(), Cell::new(' ', c(EngineColor::Text), black));
    let height = i32::from(buf.height());
    let room = usize::try_from(height - AROUND).unwrap_or(0);
    let frame = MenuFrame::new().fitting(room);
    let (w, h) = size_in(ctx, &view.menu, &frame);
    // The question, a blank row and the box, centred.
    let top = ((height - (h + 2)) / 2).max(0);
    let highlight = c(EngineColor::Highlight);
    print_centered(buf, top, &view.title, highlight, black);
    let x = center_x(buf, usize::try_from(w).unwrap_or(0));
    let look = ctx.widget_look();
    paint_in(ctx, &view.menu, buf, (x, top + 2), &look, &frame);
    if let Some(help) = &view.help {
        let colors = ctx.palette.text_colors_on(c(EngineColor::TextDim), black);
        print_centered_styled(buf, height - 1, help, colors);
    }
}
