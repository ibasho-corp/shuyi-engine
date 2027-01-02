//! The glyph look of the name boxes: the typing box and the letter grid,
//! each a double-bordered box with its title in the top border and the
//! name so far with a cursor. Everything about the look lives here;
//! nothing here decides what a box shows. Another look is another
//! `paint_*` of the same views.
//!
//! The grid records the pointer's hit areas under the view's key
//! ([`GridView::widget`]): its box as [`Hit::AREA`], then each cell (its
//! label and the space either side) as [`grid_item`]`(row, column)`. The
//! typing box records its box as [`Hit::AREA`] under [`TypingView::widget`],
//! then the name's row inside the border as a text field's
//! ([`TextField::point`](crate::widgets::text_field::TextField::point)).

use super::{GridView, TypingView};
use crate::ctx::{Ctx, GameData};
use crate::frame::color::{EngineColor, Palette};
use crate::frame::draw::{FocusRow, PanelKind, PanelLook, TITLE_FRAME};
use crate::frame::glyph_buffer::{BoxStyle, GlyphBuffer, Rect};
use crate::frame::hit::{Hit, grid_item};
use crate::prelude::*;
use crate::widgets::text_field::{TextFieldView, glyph::paint_on};
use shuyi_assets::font::CellWidths;
use shuyi_assets::lang::text_width;

/// Height of the typing box: the border, the name, the hint and a blank
/// row around each.
pub const TYPING_HEIGHT: i32 = 7;

/// The size of a name box of `h` rows: `title` whole in its top border, and
/// room inside for the `most` cells a name may take, `typed` and its
/// cursor, and lines of `inner` cells, a cell clear of the border.
fn box_size(
    (title, typed): (&str, &str),
    (most, inner): (usize, usize),
    h: i32,
    widths: &CellWidths,
) -> (i32, i32) {
    let name = text_width(typed, widths).max(most).saturating_add(1);
    let cells = |n: usize| i32::try_from(n).unwrap_or(i32::MAX);
    let inside = cells(name.max(inner)).saturating_add(4);
    let titled = cells(text_width(title, widths)).saturating_add(TITLE_FRAME);
    (inside.max(titled), h)
}

/// The smallest typing box for `typing`, whose name may take `most` cells:
/// it doesn't grow as the name is typed.
pub(super) fn typing_size(typing: &TypingView, most: usize, widths: &CellWidths) -> (i32, i32) {
    let hint = text_width(&typing.hint, widths);
    let texts = (typing.title.as_str(), typing.typed.as_str());
    box_size(texts, (most, hint), TYPING_HEIGHT, widths)
}

/// The smallest box for `grid`, whose name may take `most` cells.
pub(super) fn grid_size(grid: &GridView, most: usize, widths: &CellWidths) -> (i32, i32) {
    let row = |labels: &Vec<String>| labels.iter().map(|l| text_width(l, widths) + 2).sum();
    let widest = grid.rows.iter().map(row).max().unwrap_or(0);
    let texts = (grid.title.as_str(), grid.spelled.as_str());
    box_size(texts, (most, widest), grid_height(grid), widths)
}

/// The x that centres `text` in `rect` of `buf`.
fn text_x(buf: &GlyphBuffer, rect: Rect, text: &str) -> i32 {
    Rect::centered_in(rect, buf.text_cells(text), 1).x
}

/// The look of the name entry's boxes: double lines in the palette's
/// border colour, the title highlighted, its text colour on its panel
/// colour.
pub fn look(palette: &Palette) -> PanelLook {
    let c = |e| palette.engine(e);
    PanelLook::new(
        BoxStyle::Double,
        c(EngineColor::Text),
        c(EngineColor::Panel),
    )
    .with_border(c(EngineColor::Border))
    .with_title(c(EngineColor::Highlight))
}

/// A box at `rect` in `look` with `title` in its top border.
fn paint_box(buf: &mut GlyphBuffer, rect: Rect, title: &str, look: &PanelLook) {
    buf.panel(rect, look, Some(title));
}

/// The typing box at `rect` ([`TYPING_HEIGHT`] tall): the name so far
/// with a cursor, as a [text field](crate::widgets::text_field::glyph)
/// shows it, and the hint to type, in [`look`]. The cursor's cell is the
/// buffer's text caret ([`GlyphBuffer::set_text_caret`]). The engine's
/// screens paint with [`paint_typing_in`], which asks the game.
pub fn paint_typing(palette: &Palette, buf: &mut GlyphBuffer, rect: Rect, typing: &TypingView) {
    paint_typing_looking(palette, buf, (rect, &look(palette)), typing);
}

/// [`paint_typing`] in the look the game gives a [`PanelKind::NameEntry`]
/// from [`look`] ([`Ctx::panel_look`]).
pub fn paint_typing_in<G: GameData>(
    ctx: &Ctx<G>,
    buf: &mut GlyphBuffer,
    rect: Rect,
    typing: &TypingView,
) {
    let look = ctx.panel_look(PanelKind::NameEntry, look(&ctx.palette));
    paint_typing_looking(&ctx.palette, buf, (rect, &look), typing);
}

/// [`paint_typing`] at `rect` in `look`.
fn paint_typing_looking(
    palette: &Palette,
    buf: &mut GlyphBuffer,
    (rect, look): (Rect, &PanelLook),
    typing: &TypingView,
) {
    let c = |e| palette.engine(e);
    let bg = look.bg;
    paint_box(buf, rect, &typing.title, look);
    buf.hit_cells(rect, typing.widget, Hit::AREA);
    // A cell for the cursor after the name, wherever it is, so the name
    // stays in place as it moves.
    let cells = buf.text_cells(&typing.typed).saturating_add(1);
    let row = Rect::centered_in(rect, cells, 1);
    let mut name = TextFieldView::new(typing.typed.as_str());
    name.caret = typing.caret;
    name.selection.clone_from(&typing.selection);
    name.widget = typing.widget;
    // The rest of the name's row is a place for the pointer too: before it,
    // the start; after it, the end.
    let (y, end) = (rect.y + 2, typing.typed.chars().count());
    let before = Rect::new(rect.x + 1, y, row.x - rect.x - 1, 1);
    if before.w > 0 {
        buf.hit_cells(before, typing.widget, grid_item(0, 0));
    }
    let after = row.x + cells;
    let after = Rect::new(after, y, rect.x + rect.w - 1 - after, 1);
    if after.w > 0 {
        buf.hit_cells(after, typing.widget, grid_item(0, end));
    }
    paint_on(palette, buf, Rect::new(row.x, y, cells, 1), &name, bg);
    let hint = &typing.hint;
    let x = text_x(buf, rect, hint);
    buf.print(x, rect.y + 4, hint, c(EngineColor::TextDim), bg);
}

/// The height of the grid's box for `grid`: the border, the name, and two
/// rows per row of cells.
pub fn grid_height(grid: &GridView) -> i32 {
    4 + 2 * i32::try_from(grid.rows.len()).unwrap_or(0)
}

/// The name grid's box from `rect`'s top left, `rect.w` wide and as tall
/// as [`grid_height`]: the name so far with a cursor, then the grid, the
/// focused cell as a lit bar. Records its hit areas (the module's docs
/// say which). Its box is in [`look`]: the engine's screens paint with
/// [`paint_grid_in`], which asks the game.
pub fn paint_grid(palette: &Palette, buf: &mut GlyphBuffer, rect: Rect, grid: &GridView) {
    paint_grid_looking(palette, buf, (rect, &look(palette)), grid);
}

/// [`paint_grid`] in the look the game gives a [`PanelKind::NameEntry`]
/// from [`look`] ([`Ctx::panel_look`]).
pub fn paint_grid_in<G: GameData>(
    ctx: &Ctx<G>,
    buf: &mut GlyphBuffer,
    rect: Rect,
    grid: &GridView,
) {
    let look = ctx.panel_look(PanelKind::NameEntry, look(&ctx.palette));
    if let Some(cells) = paint_grid_looking(&ctx.palette, buf, (rect, &look), grid) {
        ctx.focus_row(buf, &FocusRow::new(PanelKind::NameEntry, cells, look.bg));
    }
}

/// [`paint_grid`] from `rect` in `look`. Returns the focused letter's
/// cells, painted as a bar, for the game ([`Ctx::focus_row`]).
fn paint_grid_looking(
    palette: &Palette,
    buf: &mut GlyphBuffer,
    (rect, look): (Rect, &PanelLook),
    grid: &GridView,
) -> Option<Rect> {
    let mut focused = None;
    let c = |e| palette.engine(e);
    let bg = look.bg;
    let rect = Rect::new(rect.x, rect.y, rect.w, grid_height(grid));
    paint_box(buf, rect, &grid.title, look);
    buf.hit_cells(rect, grid.widget, Hit::AREA);
    let shown = format!("{}_", grid.spelled);
    let x = text_x(buf, rect, &shown);
    buf.print(x, rect.y + 2, &shown, c(EngineColor::Text), bg);
    for (r, labels) in grid.rows.iter().enumerate() {
        let y = rect.y + 4 + i32::try_from(r * 2).unwrap_or(0);
        // Each cell is its label with a space either side.
        let widths: Vec<i32> = labels.iter().map(|l| buf.text_cells(l) + 2).collect();
        let total: i32 = widths.iter().sum();
        let mut x = Rect::centered_in(rect, total, 1).x;
        for (col, (label, w)) in labels.iter().zip(&widths).enumerate() {
            let (fg, cell_bg) = if grid.focus == (r, col) {
                (bg, c(EngineColor::Focus))
            } else {
                (c(EngineColor::Text), bg)
            };
            buf.bar_label(x, y, label, fg, cell_bg);
            let cells = Rect::new(x, y, *w, 1);
            if grid.focus == (r, col) {
                focused = Some(cells);
            }
            buf.hit_cells(cells, grid.widget, grid_item(r, col));
            x += w;
        }
    }
    focused
}
