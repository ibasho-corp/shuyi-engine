//! The glyph look of the pause menu and the end of a run: a box in the
//! middle of the console, cleared to the panel's color over whatever is
//! below, with the title at its top, the lines under it, the menu
//! ([`menu::glyph::paint`](crate::widgets::menu::glyph::paint), which
//! records the rows' hit areas for the pointer) and the help line at its
//! bottom. Everything about the look lives here; nothing here decides what
//! the screens show. Another look is another `paint` of the same view.
//! What is below is darkened first, by the view's `darkening`
//! ([`GlyphBuffer::fade`]), so the box stands out.

use super::view::{PauseMenuView, RunOverView};
use crate::ctx::{Ctx, GameData};
use crate::frame::color::EngineColor;
use crate::frame::draw::PanelLook;
use crate::frame::glyph_buffer::{BoxStyle, GlyphBuffer, Rect};
use crate::prelude::*;
use crate::screens::{center_x, print_centered, print_centered_styled};
use crate::text::StyledText;
use crate::widgets::MenuView;
use crate::widgets::menu::glyph as menu;
use shuyi_assets::lang::text_width;

/// Cells the box is wider than the widest of what it holds: a border and
/// a space on each side.
const SIDES: i32 = 4;

/// What a box holds, top to bottom: a title, lines of text (a blank one
/// after the title when there are any), the menu and the help line.
struct Dialog<'a> {
    title: &'a str,
    lines: &'a [String],
    menu: &'a MenuView,
    help: &'a StyledText,
}

/// Paints the pause menu's `view` over `buf`.
pub fn paint_pause<G: GameData>(ctx: &Ctx<G>, view: &PauseMenuView, buf: &mut GlyphBuffer) {
    let dialog = Dialog {
        title: &view.title,
        lines: &[],
        menu: &view.menu,
        help: &view.help,
    };
    darken(buf, view.darkening);
    paint(ctx, &dialog, buf);
}

/// Paints the end of a run's `view` over `buf`.
pub fn paint_over<G: GameData>(ctx: &Ctx<G>, view: &RunOverView, buf: &mut GlyphBuffer) {
    let dialog = Dialog {
        title: &view.title,
        lines: &view.lines,
        menu: &view.menu,
        help: &view.help,
    };
    darken(buf, view.darkening);
    paint(ctx, &dialog, buf);
}

/// Darkens all that `buf` holds, the screens below, by `percent`
/// hundredths: 0 leaves it as it is, 100 and more make it black.
fn darken(buf: &mut GlyphBuffer, percent: u8) {
    buf.fade(1.0 - f32::from(percent.min(100)) / 100.0);
}

/// Cells `cells` takes, as an `i32`.
fn cells(cells: usize) -> i32 {
    i32::try_from(cells).unwrap_or(i32::MAX)
}

/// Paints `dialog` in a box in the middle of `buf`: a
/// [`Panel`](EngineColor::Panel) box with a [`Border`](EngineColor::Border)
/// single line, the title in [`Highlight`](EngineColor::Highlight), the
/// lines in [`Text`](EngineColor::Text) and the help in
/// [`TextDim`](EngineColor::TextDim), each centered; the menu's own box
/// centered under them. A box wider than `buf` is cut at its edges; one
/// taller shows the first lines that fit, so the menu and the help line
/// stay on the console.
fn paint<G: GameData>(ctx: &Ctx<G>, dialog: &Dialog<'_>, buf: &mut GlyphBuffer) {
    let c = |e| ctx.palette.engine(e);
    let bg = c(EngineColor::Panel);
    let widths = buf.widths().clone();
    let (menu_w, menu_h) = menu::size(ctx, dialog.menu);
    // The rows the lines may take: the console's, less the border, the
    // title, the blank under it, the menu and the help.
    let room = i32::from(buf.height()) - 2 - 1 - 1 - menu_h - 1;
    let fit = usize::try_from(room).unwrap_or(0);
    let shown = &dialog.lines[..dialog.lines.len().min(fit)];
    let widest = shown
        .iter()
        .map(|l| text_width(l, &widths))
        .chain([
            text_width(dialog.title, &widths),
            dialog.help.width(&widths),
        ])
        .map(cells)
        .chain([menu_w])
        .max()
        .unwrap_or(0);
    let lines = cells(shown.len());
    // The title, a blank and the lines if there are any, the menu, the help.
    let gap = i32::from(lines > 0);
    let inner = 1 + gap + lines + menu_h + 1;
    let (width, height) = (widest + SIDES, inner + 2);
    let area = Rect::centered_in(buf.bounds(), width, height);
    let look = PanelLook::new(BoxStyle::Single, c(EngineColor::Text), bg)
        .with_border(c(EngineColor::Border));
    buf.panel(area, &look, None);
    let top = area.y + 1;
    print_centered(buf, top, dialog.title, c(EngineColor::Highlight), bg);
    for (row, line) in (top + 1 + gap..).zip(shown) {
        print_centered(buf, row, line, c(EngineColor::Text), bg);
    }
    let menu_y = top + 1 + gap + lines;
    let menu_x = center_x(buf, usize::try_from(menu_w).unwrap_or(0));
    menu::paint(ctx, dialog.menu, buf, menu_x, menu_y);
    let dim = ctx.palette.text_colors_on(c(EngineColor::TextDim), bg);
    print_centered_styled(buf, menu_y + menu_h, dialog.help, dim);
}
