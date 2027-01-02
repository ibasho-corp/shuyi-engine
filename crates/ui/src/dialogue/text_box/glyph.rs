//! The glyph look of a dialogue's text box: a single-line panel with the
//! speaker's name on its border, the revealed text (narration dim and
//! centred), the replies of a choice with the focused one marked, the
//! question before skipping a scene, and, while a page waits, the key that
//! goes on and a blinking `▼`. While the replies are up the box grows
//! upward to list them under the line being answered. The lines of the
//! text have the view's empty rows between them ([`TextView::spacing`]).

use super::{TextView, WaitView};
use crate::ctx::{Ctx, GameData};
use crate::frame::color::{EngineColor, Palette, Rgb};
use crate::frame::draw::{PanelKind, PanelLook};
use crate::frame::glyph_buffer::{BoxStyle, GlyphBuffer, Rect};
use crate::prelude::*;
use crate::text::StyledText;
use crate::widgets::menu::MenuView;

/// Cells between the log's key hint and the key that goes on.
const LOG_HINT_GAP: i32 = 3;

/// Where narration (lines nobody says) sits in a text box. More ways may
/// come (ADR-0039).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum NarrationAlign {
    /// Across the middle of the box; a lone line in the middle row too.
    #[default]
    Centered,
    /// From [`BoxPlace::text_x`] like speech; a lone line on the first row.
    Left,
}

/// Where a text box goes on the console. Build it with [`BoxPlace::new`]:
/// a struct literal doesn't compile outside this crate, so a new field
/// never breaks a game (ADR-0039).
///
/// ```compile_fail
/// use shuyi_ui::dialogue::text_box::glyph::{BoxPlace, NarrationAlign};
/// use shuyi_ui::frame::glyph_buffer::Rect;
///
/// const PLACE: BoxPlace = BoxPlace {
///     frame: Rect::new(0, 18, 48, 6),
///     text_x: 2,
///     text_y: 19,
///     narration: NarrationAlign::Centered,
/// };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct BoxPlace {
    /// The box, border included, when it holds one page.
    pub frame: Rect,
    /// The column the text starts at.
    pub text_x: i32,
    /// The row of the text's first line.
    pub text_y: i32,
    /// Where narration sits: [`NarrationAlign::Centered`] or from `text_x`.
    pub narration: NarrationAlign,
}

impl BoxPlace {
    /// A box at `frame` whose text starts at column `text_x` on row
    /// `text_y`, with narration [`Centred`](NarrationAlign::Centered)
    /// ([`with_narration`](Self::with_narration) changes it).
    #[must_use]
    pub const fn new(frame: Rect, text_x: i32, text_y: i32) -> Self {
        Self {
            frame,
            text_x,
            text_y,
            narration: NarrationAlign::Centered,
        }
    }

    /// The place with narration set as `narration` says: usable in a
    /// `const` item.
    #[must_use]
    pub const fn with_narration(self, narration: NarrationAlign) -> Self {
        Self { narration, ..self }
    }
}

/// The box `text` is painted in at `place`, and its first text row. While
/// the replies are up it grows upward (its bottom stays put) to fit the
/// line being answered, a blank row and one row per reply.
pub fn box_rect(place: BoxPlace, text: &TextView) -> (Rect, i32) {
    let frame = place.frame;
    let Some(choices) = &text.choices else {
        return (frame, place.text_y);
    };
    let question = text.spacing.rows_of(text.lines.len());
    let gap = usize::from(question > 0);
    let rows = i32::try_from(question + gap + choices.items.len()).unwrap_or(0);
    // The last content row is the one the ▼ uses, free during a choice.
    let bottom = frame.y + frame.h - 1;
    let text_y = (bottom - rows).min(place.text_y);
    let top = text_y - (place.text_y - frame.y);
    (Rect::new(frame.x, top, frame.w, bottom + 1 - top), text_y)
}

/// Paints `text` in a box at `place`, with `speaker`'s name on its border
/// (none for narration). The replies' labels are in the player's language
/// ([`Ctx::label`]).
///
/// The box is drawn where `place` says. Where the game's look puts a
/// [`TitlePlate`](crate::frame::draw::TitlePlate) behind the speaker's
/// name, keep the box's top row, grown by its replies ([`box_rect`]), at
/// [`rows_above`](crate::frame::draw::TitlePlate::rows_above) or lower, or
/// the screen's top cuts the plate.
pub fn paint<G: GameData>(
    ctx: &Ctx<G>,
    buf: &mut GlyphBuffer,
    place: BoxPlace,
    text: &TextView,
    speaker: Option<&str>,
) {
    let palette = &ctx.palette;
    let c = |e| palette.engine(e);
    let (frame, text_y) = box_rect(place, text);
    // What the box shows prints on the background the game gave it.
    let bg = paint_frame(ctx, buf, speaker, frame);

    if let Some(skip) = &text.skip {
        let (x, y) = (place.text_x, place.text_y);
        buf.print(x, y, &skip.question, c(EngineColor::Text), bg);
        let colors = palette.text_colors_on(c(EngineColor::TextDim), bg);
        buf.print_styled(x, y + 1, &skip.answers, colors);
        return;
    }

    // Narration isn't centred vertically above replies, which follow
    // right after.
    let alone = text.choices.is_none();
    paint_lines((palette, bg), buf, place, text, text_y, alone);
    if let Some(choices) = &text.choices {
        let gap = i32::from(!text.lines.is_empty());
        let rows = text.spacing.rows_of(text.lines.len());
        let first = text_y + i32::try_from(rows).unwrap_or(0) + gap;
        paint_choices((ctx, bg), buf, place.text_x, choices, first);
    }
    if let Some(waiting) = &text.waiting {
        paint_waiting((palette, bg), buf, place.frame, waiting);
    }
}

/// The box `frame`, empty, with `speaker`'s name on its border, in the
/// look the game gives a [`PanelKind::TextBox`] ([`Ctx::panel_look`]):
/// the name is the panel's title, three cells from its left, its
/// [`TitlePlate`](crate::frame::draw::TitlePlate) behind it if the look
/// has one. Returns the look's background, which the text prints on.
fn paint_frame<G: GameData>(
    ctx: &Ctx<G>,
    buf: &mut GlyphBuffer,
    speaker: Option<&str>,
    frame: Rect,
) -> Rgb {
    let c = |e| ctx.palette.engine(e);
    let look = PanelLook::new(
        BoxStyle::Single,
        c(EngineColor::Text),
        c(EngineColor::Panel),
    )
    .with_border(c(EngineColor::Border))
    .with_title(c(EngineColor::Highlight));
    let look = ctx.panel_look(PanelKind::TextBox, look);
    // The name sits a cell further in than a panel's title.
    buf.panel(frame, &look, None);
    if let Some(speaker) = speaker {
        let name = format!(" {speaker} ");
        buf.print(frame.x + 3, frame.y, &name, look.title, look.bg);
        if let Some(plate) = look.plate {
            let cells = buf.text_cells(speaker);
            buf.title_plate(&plate, Rect::new(frame.x + 4, frame.y, cells, 1));
        }
    }
    look.bg
}

/// The revealed part of the page from row `text_y`. Narration is dim and,
/// unless `place.narration` is `Left`, centred; vertically too when `alone`
/// (nothing follows it in the box): one line goes in the middle of the
/// three rows (two or three fill them from the top). It prints on `bg`.
fn paint_lines(
    (palette, bg): (&Palette, Rgb),
    buf: &mut GlyphBuffer,
    place: BoxPlace,
    text: &TextView,
    text_y: i32,
    alone: bool,
) {
    let c = |e| palette.engine(e);
    let narration = text.narration;
    let fg = if narration {
        c(EngineColor::TextDim)
    } else {
        c(EngineColor::Text)
    };
    let centred = narration && place.narration == NarrationAlign::Centered;
    let top = text_y + i32::from(centred && text.lines.len() == 1 && alone);
    for (n, (line, visible)) in text.lines.iter().zip(text.revealed()).enumerate() {
        let y = top.saturating_add(i32::try_from(text.spacing.row_of(n)).unwrap_or(i32::MAX));
        let x = if centred {
            let len = buf.text_cells(line);
            place.frame.x + (place.frame.w - len) / 2
        } else {
            place.text_x
        };
        buf.print(x, y, &visible, fg, bg);
    }
}

/// The replies from row `first` at column `x`, the focused one marked and
/// bright, on `bg`.
fn paint_choices<G: GameData>(
    (ctx, bg): (&Ctx<G>, Rgb),
    buf: &mut GlyphBuffer,
    x: i32,
    choices: &MenuView,
    first: i32,
) {
    let c = |e| ctx.palette.engine(e);
    for (y, item) in (first..).zip(&choices.items) {
        let (marker, fg) = if item.focused {
            ("> ", c(EngineColor::Highlight))
        } else {
            ("  ", c(EngineColor::Text))
        };
        let label = ctx.label(&item.label);
        buf.print(x, y, &format!("{marker}{label}"), fg, bg);
    }
}

/// At the right of the box's last row: the log's hint, the key that goes
/// on, and the `▼` while it is lit, on `bg`.
fn paint_waiting(
    (palette, bg): (&Palette, Rgb),
    buf: &mut GlyphBuffer,
    frame: Rect,
    waiting: &WaitView,
) {
    let c = |e| palette.engine(e);
    let right = frame.x + frame.w - 4;
    let bottom = frame.y + frame.h - 2;
    let colors = palette.text_colors_on(c(EngineColor::TextDim), bg);
    let cells = |text: &StyledText, buf: &GlyphBuffer| {
        i32::try_from(text.width(buf.widths())).unwrap_or(i32::MAX)
    };
    let w = cells(&waiting.key, buf);
    buf.print_styled(right - 1 - w, bottom, &waiting.key, &colors);
    // The log's key, if it has one, before it.
    if let Some(hint) = &waiting.log_hint {
        let hint_w = cells(hint, buf);
        let x = right - 1 - w - LOG_HINT_GAP - hint_w;
        buf.print_styled(x, bottom, hint, &colors);
    }
    if waiting.marker {
        buf.print(right, bottom, "▼", c(EngineColor::Highlight), bg);
    }
}

#[cfg(test)]
mod tests;
