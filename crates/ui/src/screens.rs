//! Screens any game can use, each with rows, entries or a legend the game
//! gives: the [`layout_picker`], the [`key_bindings`] screen, the
//! [`options`] screen, the player [`profiles`] screen, the pause menu
//! and end of a run over a game's stage ([`run`]), the level select
//! of a game with levels ([`levels`]), every line of a message log
//! ([`log_history`]), the player's save slots ([`save_slots`]), a frame
//! whose pages swap while its menu and header stay ([`pages`]), one
//! question on a screen of its own ([`question`]) and which language to
//! play in ([`language`]). Each
//! says what it shows as plain data (a view) and a skin paints it
//! (`glyph` for glyphs).
//!
//! Each can be used and left with the pointer alone: a screen that Cancel
//! leaves shows a Back mark where a click can reach it ([`BackView`]), and
//! a click outside an open box does what Cancel does there.

mod back;
pub mod key_bindings;
pub mod language;
pub mod layout_picker;
pub mod levels;
pub mod log_history;
pub mod options;
pub mod pages;
pub mod profiles;
pub mod question;
pub mod run;
pub mod save_slots;

use core::ops::Range;

use shuyi_assets::font::CellWidths;
use shuyi_assets::lang::text_width;

pub use back::{BACK_KEY, BACK_WIDGET, BackView, paint_back_mark};
pub(crate) use back::{BackMark, clicked_outside};

pub use crate::frame::draw::cut;

use crate::ctx::{Ctx, GameData};
use crate::frame::color::Rgb;
use crate::frame::console::ConsoleSpec;
use crate::frame::draw::TitlePlate;
use crate::frame::glyph_buffer::{GlyphBuffer, Rect};
use crate::input::fixed;
use crate::input::help_keys::SEPARATOR;
use crate::layout::Node;
use crate::prelude::*;
use crate::text::ToArg;
use crate::text::{StyledText, TextRole, styled_lines};
use crate::widgets::Size;

/// The text key of a text box's help line, with `{done}`, `{delete}` and
/// `{cancel}`: the text box's fixed keys.
pub const TEXT_BOX_HELP: &str = "text_box.help";

/// The help line of a text box: `Enter done · Backspace delete · Escape
/// cancel`, in `ctx`'s language, each key's name in a key span.
pub fn text_keys_help<G: GameData>(ctx: &Ctx<G>) -> StyledText {
    let [done, delete, cancel] = fixed::text_key_names();
    let keys = [("done", &done), ("delete", &delete), ("cancel", &cancel)];
    let keys = keys.map(|(name, key)| (name, key as &dyn ToArg));
    ctx.text_styled_with_keys(TEXT_BOX_HELP, ctx.help_keys(), &[], &keys)
}

/// Column at which `width` cells are centred in `buf` (rounded left).
pub fn center_x(buf: &GlyphBuffer, width: usize) -> i32 {
    let width = i32::try_from(width).unwrap_or(i32::MAX);
    (i32::from(buf.width()) - width) / 2
}

/// Prints `text` centred on row `y`. A text wider than `buf` starts at
/// column 0, [`cut`] to the buffer's width.
pub fn print_centered(buf: &mut GlyphBuffer, y: i32, text: &str, fg: Rgb, bg: Rgb) {
    let shown = buf.cut_text((0, y), text, usize::from(buf.width()));
    let x = center_x(buf, text_width(&shown, buf.widths()));
    buf.print(x, y, &shown, fg, bg);
}

/// [`print_centered`] for styled text, each span in the colours `colors`
/// gives for its role ([`GlyphBuffer::print_styled`]): centred on row `y`,
/// or from column 0 [`cut`](StyledText::cut) to the buffer's width.
pub fn print_centered_styled(
    buf: &mut GlyphBuffer,
    y: i32,
    text: &StyledText,
    colors: impl Fn(Option<TextRole>) -> (Rgb, Option<Rgb>),
) {
    let shown = buf.cut_styled((0, y), text, usize::from(buf.width()));
    let x = center_x(buf, shown.width(buf.widths()));
    buf.print_styled(x, y, &shown, colors);
}

/// A line of text `cells` wide as a leaf of a [layout](crate::layout).
pub(crate) fn line_node(cells: usize) -> Node {
    let w = i32::try_from(cells).unwrap_or(i32::MAX);
    Node::leaf(Size { w, h: 1 })
}

/// The cells a line has in `rect`: none in an empty one.
fn room_in(rect: Rect) -> usize {
    if rect.is_empty() {
        0
    } else {
        usize::try_from(rect.w).unwrap_or(0)
    }
}

/// Prints `text` at the top-left of `rect`, [`cut`] to its width; nothing
/// in an empty one, which loses the whole text
/// ([`GlyphBuffer::lost_text`]).
pub(crate) fn print_in(buf: &mut GlyphBuffer, rect: Rect, text: &str, fg: Rgb, bg: Rgb) {
    let shown = buf.cut_text((rect.x, rect.y), text, room_in(rect));
    if !rect.is_empty() {
        buf.print(rect.x, rect.y, &shown, fg, bg);
    }
}

/// [`print_in`] for styled text, each span in the colours `colors` gives
/// for its role ([`GlyphBuffer::print_styled`]).
pub(crate) fn print_in_styled(
    buf: &mut GlyphBuffer,
    rect: Rect,
    text: &StyledText,
    colors: impl Fn(Option<TextRole>) -> (Rgb, Option<Rgb>),
) {
    let shown = buf.cut_styled((rect.x, rect.y), text, room_in(rect));
    if !rect.is_empty() {
        buf.print_styled(rect.x, rect.y, &shown, colors);
    }
}

/// The rows `help` takes in `width` cells: one while it fits, else as many
/// as its hints need, broken where [`SEPARATOR`] parts them. A hint wider
/// than `width` has a row of its own.
pub(crate) fn help_rows(help: &StyledText, width: usize, widths: &CellWidths) -> Vec<StyledText> {
    if help.width(widths) <= width {
        return vec![help.clone()];
    }
    let mut broken = StyledText::new();
    for span in help.spans() {
        broken.push(&span.text.replace(SEPARATOR, "\n"), span.role);
    }
    let mut rows: Vec<StyledText> = Vec::new();
    for hint in styled_lines(&broken) {
        if let Some(row) = rows.last_mut() {
            let mut longer = row.clone();
            longer.push_plain(SEPARATOR).append(&hint);
            if longer.width(widths) <= width {
                *row = longer;
                continue;
            }
        }
        rows.push(hint);
    }
    rows
}

/// The marks of a scrolled list on column `x`: `▲` on row `top` when rows
/// are hidden above `shown` (the rows of `len` shown), `▼` on row `bottom`
/// when rows are hidden below it, in `fg` on `bg`.
pub(crate) fn paint_scroll_marks(
    buf: &mut GlyphBuffer,
    x: i32,
    (top, bottom): (i32, i32),
    shown: &Range<usize>,
    len: usize,
    (fg, bg): (Rgb, Rgb),
) {
    if shown.start > 0 {
        buf.print(x, top, "▲", fg, bg);
    }
    if shown.end < len {
        buf.print(x, bottom, "▼", fg, bg);
    }
}

/// Row `y`, where a screen's titled box would start, or lower where the
/// screen's top would cut the `plate` behind its title
/// ([`TitlePlate::rows_above`]), but not below `lowest`: on a console too
/// short for both, the box's text wins and the plate is cut.
pub(crate) fn clear_of_plate(
    y: i32,
    plate: Option<&TitlePlate>,
    spec: ConsoleSpec,
    lowest: i32,
) -> i32 {
    let rows = plate.map_or(0, |plate| i32::from(plate.rows_above(spec)));
    y.max(rows.min(lowest))
}

#[cfg(test)]
mod plate_tests;

#[cfg(test)]
mod tests;
