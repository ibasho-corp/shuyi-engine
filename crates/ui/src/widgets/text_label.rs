//! A label drawn as a text run (ADR-0178 §6) in a rectangle of console
//! pixels: its text in the player's language, in a font of the game's
//! [`FontTable`](shuyi_assets::font::FontTable), wrapped to the
//! rectangle's width, cut to the lines that fit its height, and clipped
//! to it.

use crate::ctx::{Ctx, GameData};
use crate::frame::glyph_buffer::{GlyphBuffer, PxRect, Rect, TextRunId};
use crate::frame::text::{TextStyle, line_box, measure_scaled};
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
    /// fit ([`measure_scaled`] counts them so).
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
        let text = ctx.label(&self.label);
        let line_height = line_box(face, &text).height() * px;
        let style = held(&self.style, (inner.w, inner.h), line_height);
        if style.max_lines == Some(0) {
            return None;
        }
        buf.add_text_in(face, &text, (inner.x, inner.y), &style, rect)
    }
}

impl<G: GameData> Widget<G> for TextLabel {
    fn kind(&self) -> &'static str {
        "text_label"
    }

    /// The pixels its text covers in the player's language, wrapped to
    /// `room`'s width and cut to the lines that fit its height (one at the
    /// least), with its outline and its shadow, at the player's text size
    /// ([`Ctx::glyph_scale`]). Nothing for a font
    /// [`GameData::fonts`] lacks, or an empty text.
    fn measure(&self, ctx: &Ctx<G>, room: Size) -> Size {
        let text = ctx.label(&self.label);
        let Some(face) = ctx.game.fonts().get(self.style.font) else {
            return Size::default();
        };
        if text.is_empty() {
            return Size::default();
        }
        let scale = ctx.glyph_scale();
        let px = i32::from(scale);
        let [left, top, right, bottom] = reach(&self.style, px);
        let line_height = line_box(face, &text).height() * px;
        let inner = (
            room.w.saturating_sub(left + right).max(1),
            room.h.saturating_sub(top + bottom).max(line_height),
        );
        let style = held(&self.style, inner, line_height);
        let covers = measure_scaled(face, &text, &style, scale);
        Size {
            w: covers.w,
            h: covers.h,
        }
    }

    fn handle(&mut self, _: &mut Ctx<G>, _: &WidgetInput<'_, G::Action>) -> Handled {
        Handled::Unused
    }

    fn paint(&self, paint: &PaintCtx<'_, G>, buf: &mut GlyphBuffer) {
        self.paint(paint.ctx, buf, paint.rect);
    }
}

/// `style` held to a room of `(w, h)` pixels for its glyphs, its lines
/// `line_height` pixels high: no wider and no more of them than fit, or
/// fewer as it says itself.
fn held(style: &TextStyle, (w, h): (i32, i32), line_height: i32) -> TextStyle {
    let fit = |v: i32| u16::try_from(v.max(0)).unwrap_or(u16::MAX);
    let mut style = *style;
    let width = fit(w);
    style.max_width = Some(style.max_width.map_or(width, |own| own.min(width)));
    if line_height > 0 {
        let lines = fit(h / line_height);
        style.max_lines = Some(style.max_lines.map_or(lines, |own| own.min(lines)));
    }
    style
}

/// How far an outline and a shadow reach past the glyphs: to the left,
/// above, to the right and below, a pixel of the font being `px` of the
/// console's.
fn reach(style: &TextStyle, px: i32) -> [i32; 4] {
    let outline = i32::from(style.outline.is_some()) * px;
    let (dx, dy) = style
        .shadow
        .map_or((0, 0), |s| (i32::from(s.dx) * px, i32::from(s.dy) * px));
    [-dx, -dy, dx, dy].map(|by| outline + by.max(0))
}

/// What of `rect` the glyphs take: `rect` less what an outline and a
/// shadow reach past them ([`reach`]), or `None` if nothing is left.
fn inside(rect: PxRect, style: &TextStyle, px: i32) -> Option<PxRect> {
    let [left, top, right, bottom] = reach(style, px);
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
