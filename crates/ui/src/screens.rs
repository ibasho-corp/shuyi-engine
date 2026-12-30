//! Screens any game can use, each with rows, entries or a legend the game
//! gives: the [`layout_picker`], the [`key_bindings`] screen, the
//! [`options`] screen, the player [`profiles`] screen, the pause menu
//! and end of a run over a game's stage ([`run`]), the level select
//! of a game with levels ([`levels`]), and a frame whose pages swap while
//! its menu and header stay ([`pages`]). Each
//! says what it shows as plain data (a view) and a skin paints it
//! (`glyph` for glyphs).

pub mod key_bindings;
pub mod layout_picker;
pub mod levels;
pub mod options;
pub mod pages;
pub mod profiles;
pub mod run;

use core::ops::Range;

use shuyi_assets::lang::text_width;

pub use crate::frame::draw::cut;

use crate::ctx::{Ctx, GameData};
use crate::frame::color::Rgb;
use crate::frame::glyph_buffer::GlyphBuffer;
use crate::input::fixed;
use crate::text::ToArg;
use crate::text::{StyledText, TextRole};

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
    let shown = cut(text, usize::from(buf.width()), buf.widths());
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
    let shown = text.cut(usize::from(buf.width()), buf.widths());
    let x = center_x(buf, shown.width(buf.widths()));
    buf.print_styled(x, y, &shown, colors);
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

#[cfg(test)]
mod tests;
