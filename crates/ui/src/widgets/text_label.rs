//! A label drawn as a text run (ADR-0178 §6) in a rectangle of console
//! pixels: its text in the player's language, in a font of the game's
//! [`FontTable`](shuyi_assets::font::FontTable), wrapped to the
//! rectangle's width, cut to the lines that fit its height, and clipped
//! to it.

use crate::ctx::{Ctx, GameData};
use crate::frame::glyph_buffer::{GlyphBuffer, PxRect, Rect, TextRunId};
use crate::frame::text::{TextStyle, measure};
use crate::text::Label;
use crate::widgets::contract::{Handled, PaintCtx, Size, Widget, WidgetInput};

/// A label drawn as a text run in a rectangle ([`TextLabel::paint`]).
///
/// It is a [`Widget`] that uses no input, measured and painted in console
/// pixels, not cells: a [layout](crate::layout) of labels is in pixels.
///
/// Kind 3 of ADR-0039: build it with [`TextLabel::new`] and assign the
/// rest.
#[derive(Clone, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub struct TextLabel {
    /// What it says, put in the player's language as it is painted.
    pub label: Label,
    /// How it is drawn: its font, colour, alignment, outline and shadow.
    /// Its `max_width` and `max_lines` are kept if smaller than the
    /// rectangle's.
    pub style: TextStyle,
}

impl TextLabel {
    /// `label` drawn as `style` says.
    pub const fn new(label: Label, style: TextStyle) -> Self {
        Self { label, style }
    }

    /// Draws the label in the player's language ([`Ctx::label`]) in
    /// `rect`, in console pixels: from its top-left, its lines no wider
    /// than its width and as many as fit its height, each sprite clipped
    /// to it ([`GlyphBuffer::add_text_in`]), so a glyph wider than the
    /// rectangle is cut at its edge. An outline and a shadow are drawn
    /// inside `rect` too: the glyphs take what is left of it once they
    /// fit ([`measure`] counts them so).
    ///
    /// Gives the run's id, or `None` if nothing shows: a font
    /// [`GameData::fonts`] lacks, an empty text, or a rectangle too small
    /// for one line.
    pub fn paint<G: GameData>(
        &self,
        ctx: &Ctx<G>,
        buf: &mut GlyphBuffer,
        rect: PxRect,
    ) -> Option<TextRunId> {
        let face = ctx.game.fonts().get(self.style.font)?;
        let px = i32::from(buf.glyph_scale());
        let inner = inside(rect, &self.style, px)?;
        let line_height = i32::from(face.font.line_height) * px;
        let fit = |v: i32| u16::try_from(v.max(0)).unwrap_or(u16::MAX);
        let mut style = self.style;
        let width = fit(inner.w);
        style.max_width = Some(style.max_width.map_or(width, |own| own.min(width)));
        if line_height > 0 {
            let lines = fit(inner.h / line_height);
            if lines == 0 {
                return None;
            }
            style.max_lines = Some(style.max_lines.map_or(lines, |own| own.min(lines)));
        }
        let text = ctx.label(&self.label);
        buf.add_text_in(face, &text, (inner.x, inner.y), &style, rect)
    }
}

/// What of `rect` the glyphs take: `rect` less what an outline and a
/// shadow reach past them, a pixel of the font being `px` of the console's,
/// or `None` if nothing is left.
fn inside(rect: PxRect, style: &TextStyle, px: i32) -> Option<PxRect> {
    let outline = i32::from(style.outline.is_some()) * px;
    let (dx, dy) = style
        .shadow
        .map_or((0, 0), |s| (i32::from(s.dx) * px, i32::from(s.dy) * px));
    let left = outline + (-dx).max(0);
    let top = outline + (-dy).max(0);
    let right = outline + dx.max(0);
    let bottom = outline + dy.max(0);
    let w = rect.w.saturating_sub(left + right);
    let h = rect.h.saturating_sub(top + bottom);
    (w > 0 && h > 0).then(|| {
        Rect::new(
            rect.x.saturating_add(left),
            rect.y.saturating_add(top),
            w,
            h,
        )
    })
}

#[cfg(test)]
mod tests;
