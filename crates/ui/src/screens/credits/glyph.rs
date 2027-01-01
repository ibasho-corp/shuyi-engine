//! The glyph look of the credits screen: one bordered panel with its title
//! on the top border, the rows of the list indented by kind (headings,
//! entries and sections' lines, details), a mark at the right where the list
//! goes on, and the help line on the last row. Everything about the look
//! lives here; nothing here decides what the screen shows. Another look is
//! another `paint` of the same view.

use super::CreditsLayout;
use super::view::{CreditRowKind, CreditsView};
use crate::ctx::{Ctx, GameData};
use crate::frame::color::EngineColor;
use crate::frame::console::ConsoleSpec;
use crate::frame::draw::PanelKind;
use crate::frame::glyph_buffer::{Cell, GlyphBuffer, Rect};
use crate::screens::{print_centered_styled, print_in};
use crate::widgets::look::WidgetLook;

/// Cells from the console's side to the panel.
const SIDE: u16 = 2;
/// The column a heading starts on: past the side, the border and a blank
/// cell.
const TEXT_X: i32 = 4;
/// The panel's top row.
const TOP: i32 = 1;
/// Rows of the console the panel leaves free.
const FREE_ROWS: u16 = 3;
/// Rows of the panel that aren't the list's: the borders and a blank row
/// inside each.
const PANEL_ROWS: usize = 4;
/// Cells of the panel a heading's row can't use: the borders, a blank cell
/// inside each and the scroll marks' column.
const AROUND: usize = 5;

/// The panel on a console of `cols` by `rows` cells.
fn panel(cols: u16, rows: u16) -> Rect {
    let w = i32::from(cols.saturating_sub(SIDE).saturating_sub(SIDE));
    let h = i32::from(rows.saturating_sub(FREE_ROWS));
    Rect::new(i32::from(SIDE), TOP, w, h)
}

/// Cells `kind`'s rows are indented from a heading's.
const fn indent(kind: CreditRowKind) -> usize {
    match kind {
        CreditRowKind::Heading => 0,
        CreditRowKind::Entry | CreditRowKind::Section => 2,
        CreditRowKind::Detail => 4,
    }
}

/// The glyph look's [`CreditsLayout`] on `spec`: a panel 2 cells in from
/// each side and 3 rows shorter than the console, so 100 × 32 gives 25
/// rows, wrapped to 91, 89 and 87 cells.
pub fn layout(spec: ConsoleSpec) -> CreditsLayout {
    let at = panel(spec.cols, spec.rows);
    let inside = usize::try_from(at.w).unwrap_or(0).saturating_sub(AROUND);
    let rows = usize::try_from(at.h)
        .unwrap_or(0)
        .saturating_sub(PANEL_ROWS);
    let width = |kind| inside.saturating_sub(indent(kind)).max(1);
    CreditsLayout::new(
        rows.max(1),
        [
            width(CreditRowKind::Heading),
            width(CreditRowKind::Entry),
            width(CreditRowKind::Detail),
        ],
    )
}

/// Paints `view` over the whole of `buf`, in `ctx`'s widget look: the title
/// in [`Highlight`](EngineColor::Highlight), headings in
/// [`Focus`](EngineColor::Focus), entries and sections in
/// [`Text`](EngineColor::Text), details and marks in the look's hint colour.
pub fn paint<G: GameData>(ctx: &Ctx<G>, view: &CreditsView, buf: &mut GlyphBuffer) {
    paint_in_look(ctx, view, buf, &ctx.widget_look());
}

/// [`paint`] in `look`.
pub fn paint_in_look<G: GameData>(
    ctx: &Ctx<G>,
    view: &CreditsView,
    buf: &mut GlyphBuffer,
    look: &WidgetLook,
) {
    let c = |e| ctx.palette.engine(e);
    let (text, black) = (c(EngineColor::Text), c(EngineColor::Background));
    buf.fill_rect(buf.bounds(), Cell::new(' ', text, black));
    let boxed = look.asked(ctx, PanelKind::Credits, look.panel(&ctx.palette));
    let spec = buf.spec();
    let at = panel(spec.cols, spec.rows);
    buf.panel(at, &boxed, Some(&view.title));
    let bg = boxed.bg;
    let fit = layout(spec).rows;
    let top = at.y + 2;
    let right = at.x + at.w - 3;
    for (y, row) in (top..).zip(view.rows.iter().take(fit)) {
        let fg = match row.kind {
            CreditRowKind::Heading => c(EngineColor::Focus),
            CreditRowKind::Entry | CreditRowKind::Section => text,
            CreditRowKind::Detail => c(look.hint),
        };
        let x = TEXT_X + i32::try_from(indent(row.kind)).unwrap_or(0);
        let cells = Rect::new(x, y, right - x, 1);
        print_in(buf, cells, &row.text, fg, bg);
    }
    let last = top + i32::try_from(fit).unwrap_or(1) - 1;
    let dim_mark = c(look.hint);
    if view.more_above {
        buf.print(right, top, "▲", dim_mark, bg);
    }
    if view.more_below {
        buf.print(right, last, "▼", dim_mark, bg);
    }
    let dim = ctx.palette.text_colors_on(c(look.hint), black);
    let bottom = i32::from(buf.height()) - 1;
    print_centered_styled(buf, bottom, &view.help, dim);
}

#[cfg(test)]
mod tests;
