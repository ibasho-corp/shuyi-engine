//! The glyph look of a [`ScrollBar`](super::ScrollBar): one column, `▲`
//! and `▼` at its ends, `│` for the track and `█` for the thumb. An arrow
//! that can't move is dim, or a `·` where colour alone may not show
//! ([`WidgetLook::off_mark`]); the thumb is in the focus colour while held
//! and in the highlight under the pointer. With every row showing it is a
//! track alone, with no hit area.

use super::{ScrollBarView, ScrollPart};
use crate::ctx::{Ctx, GameData};
use crate::frame::color::EngineColor;
use crate::frame::glyph_buffer::{Cell, GlyphBuffer, Rect};
use crate::widgets::look::WidgetLook;

/// Paints `view` down the first column of `rect`, in the game's look, and
/// records its hit areas.
pub fn paint<G: GameData>(ctx: &Ctx<G>, view: &ScrollBarView, buf: &mut GlyphBuffer, rect: Rect) {
    paint_in(ctx, view, buf, rect, &ctx.widget_look());
}

/// [`paint`] in `look`.
pub fn paint_in<G: GameData>(
    ctx: &Ctx<G>,
    view: &ScrollBarView,
    buf: &mut GlyphBuffer,
    rect: Rect,
    look: &WidgetLook,
) {
    if rect.is_empty() {
        return;
    }
    let color = |role| ctx.palette.engine(role);
    let bg = color(EngineColor::Panel);
    let mut column = Column {
        buf,
        view,
        x: rect.x,
        y: rect.y,
    };
    if view.len == 0 {
        let track = Cell::new('│', color(look.border), bg);
        for _ in 0..rect.h {
            column.cells(1, track, None);
        }
        return;
    }
    let arrow = |glyph, can: bool| {
        let off = look.off_mark.map_or(glyph, |_| '·');
        if can {
            Cell::new(glyph, color(EngineColor::Text), bg)
        } else {
            Cell::new(off, color(look.off), bg)
        }
    };
    let thumb = if view.held {
        look.bar
    } else if view.hover {
        look.highlight
    } else {
        EngineColor::Text
    };
    let track = Cell::new('│', color(look.border), bg);
    let below = view.track.saturating_sub(view.thumb + view.len);
    column.cells(1, arrow('▲', view.up), Some(ScrollPart::Up));
    column.cells(view.thumb, track, Some(ScrollPart::Above));
    let thumb = Cell::new('█', color(thumb), bg);
    column.cells(view.len, thumb, Some(ScrollPart::Thumb));
    column.cells(below, track, Some(ScrollPart::Below));
    column.cells(1, arrow('▼', view.down), Some(ScrollPart::Down));
}

/// The column being painted, from the top down.
struct Column<'a> {
    buf: &'a mut GlyphBuffer,
    view: &'a ScrollBarView,
    x: i32,
    y: i32,
}

impl Column<'_> {
    /// The next `n` cells as `cell`, and one hit area over them for `part`.
    fn cells(&mut self, n: usize, cell: Cell, part: Option<ScrollPart>) {
        let n = i32::try_from(n).unwrap_or(0);
        if n == 0 {
            return;
        }
        for y in self.y..self.y + n {
            self.buf.set(self.x, y, cell);
        }
        if let Some(part) = part {
            let (cw, ch) = self.buf.spec().cell_px();
            let px = Rect::new(self.x * cw, self.y * ch, cw, n * ch);
            self.buf.add_hit(self.view.hit(part, px));
        }
        self.y += n;
    }
}
