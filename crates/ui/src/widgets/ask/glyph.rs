//! The glyph look of an [`Ask`](super::Ask): paints an [`AskView`] in a
//! double-bordered box in the middle of the buffer, over whatever is under
//! it. The question is on the first line; under it, the answers in a line
//! with the one in focus as a highlight bar, and a yes/no's dim line naming
//! the keys that answer. Everything about the look lives here; nothing here
//! decides what the question shows. Another look is another `paint` of the
//! same view.
//!
//! It records the pointer's hit areas under the view's key
//! ([`AskView::widget`]): the whole frame as [`Hit::OUTSIDE`], the box as
//! [`Hit::AREA`], then each answer (its name and the space either side) as
//! its index in [`AskView::answers`]. A question a layout places among
//! other widgets leaves the frame out, so they keep their clicks. A game's
//! own painter records the same, so
//! [`Ask::point`](super::Ask::point) finds them.

use super::view::AskView;
use crate::ctx::{Ctx, GameData};
use crate::frame::color::{EngineColor, Palette};
use crate::frame::draw::{FocusRow, PanelKind, PanelLook};
use crate::frame::glyph_buffer::{GlyphBuffer, Rect};
use crate::frame::hit::Hit;
use crate::prelude::*;
use crate::widgets::look::WidgetLook;
use shuyi_assets::font::CellWidths;
use shuyi_assets::lang::text_width;

/// Height of the box: its two lines, a blank row above and below, and the
/// border. A question with both answers and a line of keys is a row taller
/// ([`size`]).
pub const HEIGHT: i32 = 6;
/// Cells between two answers.
const ANSWER_GAP: usize = 3;

/// The answers of `view` on one line: each name with a space either side,
/// [`ANSWER_GAP`] cells apart. Returns the line and the cell where each
/// answer starts in it, measured with `widths`.
fn answers_line<T>(view: &AskView<T>, widths: &CellWidths) -> (String, Vec<usize>) {
    let mut line = String::new();
    let mut starts = Vec::new();
    for (i, answer) in view.answers.iter().enumerate() {
        if i > 0 {
            line.push_str(&" ".repeat(ANSWER_GAP));
        }
        starts.push(text_width(&line, widths));
        line.push(' ');
        line.push_str(&answer.label);
        line.push(' ');
    }
    (line, starts)
}

/// The size of the box `view` is painted in, measured with `widths`: as
/// wide as its widest line and a margin of two cells either side,
/// [`HEIGHT`] tall, or a row more for answers over a line of keys.
pub fn size<T>(view: &AskView<T>, widths: &CellWidths) -> (i32, i32) {
    let keys = view.keys.as_ref().map_or(0, |keys| keys.width(widths));
    let answers = text_width(&answers_line(view, widths).0, widths);
    let widest = text_width(&view.text, widths).max(keys).max(answers);
    let both = view.keys.is_some() && !view.answers.is_empty();
    let h = HEIGHT + i32::from(both);
    (i32::try_from(widest).unwrap_or(0) + 4, h)
}

/// The box `view` is painted in on `buf`: its [`size`], in the middle.
pub fn rect<T>(view: &AskView<T>, buf: &GlyphBuffer) -> Rect {
    let (w, h) = size(view, buf.widths());
    Rect::centered_in(buf.bounds(), w, h)
}

/// The look [`paint`] gives the box: double lines in the palette's focus
/// colour, its text colour on its panel colour.
pub fn look(palette: &Palette) -> PanelLook {
    WidgetLook::GLYPH.over(palette)
}

/// Paints `view` in its box ([`rect`]) in the middle of `buf`, and
/// records its hit areas (the module's docs say which). The box is in
/// [`look`], for a screen with colours: the engine's screens paint with
/// [`paint_in`], which asks the game and the screen.
pub fn paint<T>(palette: &Palette, view: &AskView<T>, buf: &mut GlyphBuffer) {
    buf.hit(buf.pixel_bounds(), view.widget, Hit::OUTSIDE);
    let at = (rect(view, buf), &look(palette));
    paint_looking(palette, view, buf, at, &WidgetLook::GLYPH);
}

/// [`paint`] in the look of the screen ([`Ctx::widget_look`]), its box in
/// the one the game gives a [`PanelKind::Question`] from it
/// ([`Ctx::panel_look`]).
pub fn paint_in<G: GameData, T>(ctx: &Ctx<G>, view: &AskView<T>, buf: &mut GlyphBuffer) {
    let rect = rect(view, buf);
    paint_at(ctx, view, buf, rect);
}

/// [`paint_in`] with its box at `rect` rather than in the middle: at least
/// its [`size`], or its text runs over the border.
pub fn paint_at<G: GameData, T>(
    ctx: &Ctx<G>,
    view: &AskView<T>,
    buf: &mut GlyphBuffer,
    rect: Rect,
) {
    paint_in_look(ctx, view, buf, rect, &ctx.widget_look());
}

/// [`paint_at`] in `look`.
pub fn paint_in_look<G: GameData, T>(
    ctx: &Ctx<G>,
    view: &AskView<T>,
    buf: &mut GlyphBuffer,
    rect: Rect,
    look: &WidgetLook,
) {
    buf.hit(buf.pixel_bounds(), view.widget, Hit::OUTSIDE);
    paint_among(ctx, view, buf, rect, look);
}

/// [`paint_in_look`] of a question laid out among other widgets, which
/// keep their clicks: it doesn't record the frame round its box.
pub(super) fn paint_among<G: GameData, T>(
    ctx: &Ctx<G>,
    view: &AskView<T>,
    buf: &mut GlyphBuffer,
    rect: Rect,
    look: &WidgetLook,
) {
    let boxed = look.asked(ctx, PanelKind::Question, look.over(&ctx.palette));
    if let Some(cells) = paint_looking(&ctx.palette, view, buf, (rect, &boxed), look) {
        ctx.focus_row(buf, &FocusRow::new(PanelKind::Question, cells, boxed.bg));
    }
}

/// [`paint`] with its box at `rect` in `boxed`; the text is in `look`'s
/// colours on `boxed.bg`. Returns the focused answer's cells, painted as a bar, for
/// the game ([`Ctx::focus_row`]).
fn paint_looking<T>(
    palette: &Palette,
    view: &AskView<T>,
    buf: &mut GlyphBuffer,
    (rect, boxed): (Rect, &PanelLook),
    look: &WidgetLook,
) -> Option<Rect> {
    let c = |e| palette.engine(e);
    let (bg, text) = (boxed.bg, c(EngineColor::Text));
    buf.panel(rect, boxed, None);
    buf.hit_cells(rect, view.widget, Hit::AREA);
    let (x, y) = (rect.x + 2, rect.y + 2);
    buf.print(x, y, &view.text, text, bg);
    if let Some(keys) = &view.keys {
        let colors = palette.text_colors_on(c(look.hint), bg);
        let under = 1 + i32::from(!view.answers.is_empty());
        buf.print_styled(x, y + under, keys, colors);
    }
    let mut focused = None;
    let bar = c(look.bar);
    let (_, starts) = answers_line(view, buf.widths());
    for ((i, answer), start) in (0..).zip(&view.answers).zip(starts) {
        let x = x + i32::try_from(start).unwrap_or(0);
        let shown = format!(" {} ", answer.label);
        let w = buf.text_cells(&shown);
        buf.hit_cells(Rect::new(x, y + 1, w, 1), view.widget, i);
        if answer.focused {
            buf.bar_label(x, y + 1, &answer.label, bg, bar);
            focused = Some(Rect::new(x, y + 1, w, 1));
        } else {
            buf.print(x, y + 1, &shown, text, bg);
        }
    }
    focused
}
