//! The glyph look of a [`SlotGrid`](super::SlotGrid): each slot a block of
//! cells with its picture in the middle, its badge at the top right and its
//! count at the bottom right. The focused slot is the look's bar, a
//! selected one has a border, and a disabled one is dim, with
//! [`WidgetLook::off_mark`] where colour alone may not show. The grid's
//! last column has `▲` and `▼` where rows are out of view, or its scroll
//! bar.

use shuyi_assets::lang::text_width;

use super::{ShownSlot, SlotGridView};
use crate::ctx::{Ctx, GameData};
use crate::frame::color::{EngineColor, Rgb};
use crate::frame::draw::cut;
use crate::frame::glyph_buffer::{Cell, GlyphBuffer, Rect};
use crate::frame::hit::{Hit, grid_item};
use crate::screens::paint_scroll_marks;
use crate::widgets::look::WidgetLook;
use crate::widgets::{picture, scroll_bar};

/// Paints `view` in `rect`, in the game's look, and records its hit areas.
/// A slot that doesn't fit in `rect` isn't drawn.
pub fn paint<G: GameData>(ctx: &Ctx<G>, view: &SlotGridView, buf: &mut GlyphBuffer, rect: Rect) {
    paint_in(ctx, view, buf, rect, &ctx.widget_look());
}

/// [`paint`] in `look`.
pub fn paint_in<G: GameData>(
    ctx: &Ctx<G>,
    view: &SlotGridView,
    buf: &mut GlyphBuffer,
    rect: Rect,
    look: &WidgetLook,
) {
    if rect.is_empty() {
        return;
    }
    let color = |role| ctx.palette.engine(role);
    let panel = color(EngineColor::Panel);
    buf.fill_rect(rect, Cell::new(' ', color(EngineColor::Text), panel));
    // The whole box first, so the wheel works between the slots.
    buf.hit_cells(rect, view.widget, Hit::AREA);
    for shown in &view.slots {
        let down = shown.row.saturating_sub(view.shown.start);
        let area = Rect::new(
            rect.x + cells(shown.col) * view.slot.w,
            rect.y + cells(down) * view.slot.h,
            view.slot.w,
            view.slot.h,
        );
        if area.x + area.w > rect.x + rect.w - 1 || area.y + area.h > rect.y + rect.h {
            continue;
        }
        slot(ctx, buf, shown, area, look);
        buf.hit_cells(area, view.widget, grid_item(shown.row, shown.col));
    }
    let x = rect.x + rect.w - 1;
    if let Some(bar) = &view.bar {
        let column = Rect::new(x, rect.y, 1, rect.h);
        scroll_bar::glyph::paint_in(ctx, bar, buf, column, look);
    } else {
        let colors = (color(look.hint), panel);
        let ends = (rect.y, rect.y + rect.h - 1);
        paint_scroll_marks(buf, x, ends, &view.shown, view.rows, colors);
    }
}

fn cells(n: usize) -> i32 {
    i32::try_from(n).unwrap_or(i32::MAX)
}

/// One slot in `area`.
fn slot<G: GameData>(
    ctx: &Ctx<G>,
    buf: &mut GlyphBuffer,
    shown: &ShownSlot,
    area: Rect,
    look: &WidgetLook,
) {
    let color = |role| ctx.palette.engine(role);
    let view = &shown.slot;
    let (fg, bg): (Rgb, Rgb) = if shown.focused {
        let bar = if view.enabled { look.bar } else { look.bar_off };
        (color(EngineColor::Panel), color(bar))
    } else {
        let fg = if view.enabled {
            EngineColor::Text
        } else {
            look.off
        };
        (color(fg), color(view.tint.unwrap_or(EngineColor::Panel)))
    };
    buf.fill_rect(area, Cell::new(' ', fg, bg));
    if let Some(picture) = view.picture {
        let (wide, _) = picture::cells(picture, buf.spec().cell_px());
        let x = area.x + (area.w - wide).max(0) / 2;
        picture::paint(buf, picture, (x, area.y), area.h, !view.enabled);
    }
    if view.selected && area.w > 1 && area.h > 1 {
        let border = if shown.focused {
            fg
        } else {
            color(look.highlight)
        };
        buf.draw_box(area, look.over_style, border, bg);
    }
    // Inside the border's corners, where there is room for them.
    let inset = i32::from(area.w > 2);
    let end = area.x + area.w - inset;
    let room = usize::try_from(area.w - 2 * inset).unwrap_or(0);
    for (text, y) in [(&view.badge, area.y), (&view.count, area.y + area.h - 1)] {
        if !text.is_empty() {
            let text = cut(text, room, buf.widths());
            let wide = cells(text_width(&text, buf.widths()));
            buf.print(end - wide, y, &text, fg, bg);
        }
    }
    if let Some(mark) = look.off_mark.filter(|_| !view.enabled) {
        buf.set(area.x, area.y, Cell::new(mark, fg, bg));
    }
}
