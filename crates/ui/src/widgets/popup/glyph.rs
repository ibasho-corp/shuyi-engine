//! The glyph look of a [`PopupMenu`]: its rows painted
//! as a [`Menu`](crate::widgets::Menu) is, placed beside the anchor in
//! whole cells ([`place_beside`]) and kept in the frame. It first records
//! the whole frame as a hit area of the pop-up's widget, item
//! [`PopupMenu::OUTSIDE`], so a click outside the menu is seen, then the
//! menu's own box and rows over it.

use super::{PopupMenu, PopupView, place_beside};
use crate::ctx::{Ctx, GameData};
use crate::frame::glyph_buffer::{GlyphBuffer, Rect};
use crate::widgets::look::WidgetLook;
use crate::widgets::menu::glyph as menu;

/// The anchor `px` in whole cells of `cell` pixels: the cells it touches.
pub(super) fn cells(px: Rect, (cw, ch): (i32, i32)) -> Rect {
    let (cw, ch) = (cw.max(1), ch.max(1));
    let x0 = px.x.div_euclid(cw);
    let y0 = px.y.div_euclid(ch);
    let x1 = px.x.saturating_add(px.w).saturating_sub(1).div_euclid(cw);
    let y1 = px.y.saturating_add(px.h).saturating_sub(1).div_euclid(ch);
    Rect::new(x0, y0, (x1 - x0 + 1).max(1), (y1 - y0 + 1).max(1))
}

/// The top-left cell the menu of `view` is painted at on `buf`.
pub fn position<G: GameData>(ctx: &Ctx<G>, view: &PopupView, buf: &GlyphBuffer) -> (i32, i32) {
    let (cw, ch) = buf.spec().cell_px();
    let anchor = cells(view.anchor, (cw, ch));
    let frame = (i32::from(buf.width()), i32::from(buf.height()));
    place_beside(anchor, menu::size(ctx, &view.menu), frame)
}

/// Paints `view` over what `buf` holds: the outside hit, then the menu
/// beside the anchor ([`menu::paint`], in the look the game gives a
/// [`PanelKind::Menu`](crate::frame::draw::PanelKind::Menu)). Call it
/// after the screen's own paint.
pub fn paint<G: GameData>(ctx: &Ctx<G>, view: &PopupView, buf: &mut GlyphBuffer) {
    paint_in_look(ctx, view, buf, &ctx.widget_look());
}

/// [`paint`] in `look`.
pub fn paint_in_look<G: GameData>(
    ctx: &Ctx<G>,
    view: &PopupView,
    buf: &mut GlyphBuffer,
    look: &WidgetLook,
) {
    let at = position(ctx, view, buf);
    let frame = buf.pixel_bounds();
    buf.hit(frame, view.menu.widget, PopupMenu::<()>::OUTSIDE);
    menu::paint_in(ctx, &view.menu, buf, at, look, &menu::MenuFrame::new());
}
