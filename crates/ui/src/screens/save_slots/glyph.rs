//! The glyph look of the save slots screen: the console cleared, the title
//! at the top, a row a slot, the message and the help line at the bottom,
//! and an open question in a box over them
//! ([`ask::glyph::paint_in`]). A list
//! longer than the rows left scrolls, with `▲` and `▼` marks a click moves
//! by. It records each row under [`ROWS_WIDGET`] by its place in the view,
//! and the marks under [`SCROLL_WIDGET`]. Everything about the look lives
//! here; nothing here decides what the screen shows.

use super::view::{SaveSlotsView, SlotRowView};
use super::{ROWS_WIDGET, SCROLL_WIDGET};
use crate::ctx::{Ctx, GameData};
use crate::frame::color::EngineColor;
use crate::frame::draw::PanelKind;
use crate::frame::glyph_buffer::{Cell, GlyphBuffer, Rect};
use crate::prelude::*;
use crate::screens::{paint_scroll_marks, print_centered, print_centered_styled, print_in};
use crate::widgets::ask;
use crate::widgets::list::{Scroll, window_for};

/// The widest the rows get.
const WIDEST: i32 = 64;
/// The row of the first slot, under the title.
const TOP: i32 = 3;
/// The rows under the list: a `▼`, the message and the help.
const BELOW: i32 = 4;

/// Paints `view` over the whole of `buf`.
pub fn paint<G: GameData>(ctx: &Ctx<G>, view: &SaveSlotsView, buf: &mut GlyphBuffer) {
    let c = |e| ctx.palette.engine(e);
    let bg = c(EngineColor::Background);
    buf.fill_rect(buf.bounds(), Cell::new(' ', bg, bg));
    print_centered(buf, 1, &view.title, c(EngineColor::Highlight), bg);

    let w = (i32::from(buf.width()) - 2).clamp(1, WIDEST);
    let x = (i32::from(buf.width()) - w) / 2;
    let bottom = i32::from(buf.height()) - 1;
    let room = usize::try_from(bottom - TOP - BELOW + 1)
        .unwrap_or(0)
        .max(1);
    let len = view.rows.len();
    let focus = view.rows.iter().position(|row| row.focused).unwrap_or(0);
    let shown = window_for(&vec![1; len], focus, room, Scroll::KeepInView, 0);
    let mut y = TOP;
    for (i, row) in (0_u32..).zip(&view.rows) {
        if !shown.contains(&usize::try_from(i).unwrap_or(0)) {
            continue;
        }
        let cells = Rect::new(x, y, w, 1);
        paint_row(ctx, buf, row, cells);
        buf.hit_cells(cells, ROWS_WIDGET, i);
        y += 1;
    }
    let marks = (TOP - 1, y);
    let dim = c(EngineColor::TextDim);
    paint_scroll_marks(buf, x, marks, &shown, len, (dim, bg));
    if shown.start > 0 {
        buf.hit_cells(Rect::new(x, marks.0, 3, 1), SCROLL_WIDGET, 0);
    }
    if shown.end < len {
        buf.hit_cells(Rect::new(x, marks.1, 3, 1), SCROLL_WIDGET, 1);
    }

    if let Some(message) = &view.message {
        print_centered(buf, bottom - 2, message, c(EngineColor::Highlight), bg);
    }
    let colors = ctx.palette.text_colors_on(dim, bg);
    print_centered_styled(buf, bottom, &view.help, colors);
    if let Some(question) = &view.question {
        ask::glyph::paint_in(ctx, question, buf);
    }
}

/// Paints `row` over `at`: its name and label from the left, how long it
/// was played and its date at the right, where the label leaves room.
fn paint_row<G: GameData>(ctx: &Ctx<G>, buf: &mut GlyphBuffer, row: &SlotRowView, at: Rect) {
    let c = |e| ctx.palette.engine(e);
    let bg = c(EngineColor::Background);
    let fg = if row.enabled {
        c(EngineColor::Text)
    } else {
        c(EngineColor::TextDim)
    };
    let name = if row.label.is_empty() {
        row.slot_name.clone()
    } else {
        format!("{}  {}", row.slot_name, row.label)
    };
    let inner = Rect::new(at.x + 1, at.y, at.w - 2, 1);
    if row.focused {
        let colors = (bg, c(EngineColor::Focus));
        let room = usize::try_from(inner.w).unwrap_or(0);
        let text = buf.cut_text((inner.x, at.y), &name, room);
        ctx.focus_bar(buf, (PanelKind::Menu, bg), (at.x, at.y), &text, colors);
    } else {
        print_in(buf, inner, &name, fg, bg);
    }
    let details = [row.played.as_str(), row.saved.as_str()];
    let details: Vec<&str> = details.into_iter().filter(|d| !d.is_empty()).collect();
    let details = details.join("  ");
    let taken = buf.text_cells(&name) + 4;
    let width = buf.text_cells(&details);
    // No details print nothing.
    if taken + width <= inner.w {
        buf.print(
            inner.x + inner.w - width,
            at.y,
            &details,
            c(EngineColor::TextDim),
            bg,
        );
    }
}
