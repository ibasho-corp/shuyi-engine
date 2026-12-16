//! The glyph look of the level select: the console cleared, the title
//! centered near the top, the menu
//! ([`menu::glyph::paint`](crate::widgets::menu::glyph::paint), which
//! records the rows' hit areas for the pointer) centered under it, and the
//! help line on the last row. A menu taller than the rows left between the
//! title and the help scrolls, keeping the focus in view, so a Playdate's
//! 15 rows show a long list too. Everything about the look lives here;
//! nothing here decides what the screen shows. Another look is another
//! `paint` of the same view.

use super::view::LevelSelectView;
use crate::ctx::{Ctx, GameData};
use crate::frame::color::EngineColor;
use crate::frame::glyph_buffer::{Cell, GlyphBuffer};
use crate::prelude::*;
use crate::screens::{center_x, print_centered, print_centered_styled};
use crate::widgets::MenuView;
use crate::widgets::list::{Scroll, window_for};
use crate::widgets::menu::glyph as menu;

/// Consoles at least this tall leave three rows above the title; shorter
/// ones one.
const ROOMY: u16 = 24;

/// Paints the level select's `view` over the whole of `buf`: on a console
/// 24 rows or taller, the title on row 3, otherwise on row 1; the
/// menu a blank row under it; the help on the last row, a blank row under
/// the menu at least. The title is in [`Highlight`](EngineColor::Highlight)
/// and the help in [`TextDim`](EngineColor::TextDim), on
/// [`Background`](EngineColor::Background).
pub fn paint<G: GameData>(ctx: &Ctx<G>, view: &LevelSelectView, buf: &mut GlyphBuffer) {
    let c = |e| ctx.palette.engine(e);
    let bg = c(EngineColor::Background);
    buf.fill_rect(buf.bounds(), Cell::new(' ', bg, bg));
    let height = buf.height();
    let top = if height >= ROOMY { 3 } else { 1 };
    print_centered(buf, top, &view.title, c(EngineColor::Highlight), bg);
    let menu_y = top + 2;
    let last = i32::from(height) - 1;
    // The rows the items may take: those down to the blank above the help,
    // less the box's border.
    let room = usize::try_from(last - 1 - menu_y - 2).unwrap_or(0).max(1);
    let shown = fit(&view.menu, room);
    let (width, _) = menu::size(ctx, &shown);
    let x = center_x(buf, usize::try_from(width).unwrap_or(0));
    menu::paint(ctx, &shown, buf, x, menu_y);
    let dim = ctx.palette.text_colors_on(c(EngineColor::TextDim), bg);
    print_centered_styled(buf, last, &view.help, dim);
}

/// `menu` showing at most `room` items, the focused one among them: as it
/// is if it fits.
fn fit(menu: &MenuView, room: usize) -> MenuView {
    let mut shown = menu.clone();
    if menu.items.len() > room {
        let focus = menu.items.iter().position(|i| i.focused).unwrap_or(0);
        let rows = vec![1; menu.items.len()];
        let window = window_for(&rows, focus, room, Scroll::KeepInView, 0);
        shown.first_shown = window.start;
        shown.shown = window.len();
    }
    shown
}
