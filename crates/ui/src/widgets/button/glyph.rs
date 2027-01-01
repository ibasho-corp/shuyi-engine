//! The glyph look of a [`Button`](super::Button): its picture and label
//! between `[` and `]`, on the menu's focus bar while it has the focus.
//! The pointer over it turns the brackets into `►` and `◄`, a press held
//! takes them away on a bar of the rules' colour, and a disabled one is
//! dim. It records its cells as a hit area of the view's widget.

use shuyi_assets::lang::text_width;

use super::ButtonView;
use crate::ctx::{Ctx, GameData};
use crate::frame::color::EngineColor;
use crate::frame::draw::{FocusRow, PanelKind};
use crate::frame::glyph_buffer::{Cell, GlyphBuffer, Rect};
use crate::widgets::look::WidgetLook;
use crate::widgets::picture;

/// Cells beside the label: a mark and a space on each side.
const SIDES: i32 = 4;

/// The button's size in cells: its picture and label in the player's
/// language with two cells on each side, as tall as its picture needs.
pub fn size<G: GameData>(ctx: &Ctx<G>, view: &ButtonView) -> (i32, i32) {
    let label = ctx.label(&view.label);
    let text = i32::try_from(text_width(&label, ctx.widths())).unwrap_or(i32::MAX);
    let (cols, rows) = view.picture.map_or((0, 1), |p| {
        let (cols, rows) = picture::cells(p, ctx.console.cell_px());
        (cols.saturating_add(1), rows.max(1))
    });
    (text.saturating_add(cols).saturating_add(SIDES), rows)
}

/// Paints `view` with its top-left corner at `(x, y)`, in the game's look.
pub fn paint<G: GameData>(ctx: &Ctx<G>, view: &ButtonView, buf: &mut GlyphBuffer, x: i32, y: i32) {
    paint_in(ctx, view, buf, (x, y), &ctx.widget_look());
}

/// [`paint`] in `look`, its top-left corner at `at`.
pub fn paint_in<G: GameData>(
    ctx: &Ctx<G>,
    view: &ButtonView,
    buf: &mut GlyphBuffer,
    (x, y): (i32, i32),
    look: &WidgetLook,
) {
    let color = |e| ctx.palette.engine(e);
    let panel = color(EngineColor::Panel);
    let (w, h) = size(ctx, view);
    let rect = Rect::new(x, y, w, h);
    let on_bar = view.pressed || view.focused;
    let (fg, bg) = if view.pressed {
        (panel, color(look.rule))
    } else if view.focused {
        let bar = if view.disabled {
            look.bar_off
        } else {
            look.bar
        };
        (panel, color(bar))
    } else if view.disabled {
        (color(look.off), panel)
    } else {
        (color(EngineColor::Text), panel)
    };
    buf.fill_rect(rect, Cell::new(' ', fg, bg));
    let middle = y + (h - 1) / 2;
    let hot = view.hover && !view.disabled;
    let (mut left, right) = match (view.pressed, hot) {
        (true, _) => (' ', ' '),
        (false, true) => ('►', '◄'),
        (false, false) => ('[', ']'),
    };
    if let Some(mark) = look.off_mark.filter(|_| view.disabled) {
        left = mark;
    }
    let mark = if hot && !on_bar {
        color(look.highlight)
    } else {
        fg
    };
    buf.set(x, middle, Cell::new(left, mark, bg));
    buf.set(x + w - 1, middle, Cell::new(right, mark, bg));
    let mut at = x + 2;
    if let Some(p) = view.picture {
        picture::paint(buf, p, (at, y), h, view.disabled);
        at += picture::cells(p, buf.spec().cell_px()).0 + 1;
    }
    buf.print(at, middle, &ctx.label(&view.label), fg, bg);
    buf.hit_cells(rect, view.widget, 0);
    if view.focused {
        let row = FocusRow::new(PanelKind::Menu, rect, panel).with_enabled(!view.disabled);
        ctx.focus_row(buf, &row);
    }
}
