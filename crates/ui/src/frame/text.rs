//! Text runs' layout (ADR-0178 §6–§7): a string in a proportional font,
//! placed in console pixels, wrapped to a width, aligned, with an outline
//! and a shadow. Integers only.
//!
//! The text becomes glyphs in one function, [`shape`]: the font's
//! character map, then its kerning. Everything after it places glyphs
//! only from their [`advance`](ShapedGlyph::advance),
//! [`offset`](ShapedGlyph::offset) and [`cluster`](ShapedGlyph::cluster),
//! never from the text's order, so a shaper or right-to-left text can
//! replace `shape` alone later (2908).
//!
//! [`layout`] places them, [`measure`] says how big they are, and
//! [`GlyphBuffer::add_text`](crate::frame::GlyphBuffer::add_text) draws
//! them into a frame as sprites tagged with their run.
//!
//! ```
//! use shuyi_assets::font::{FontTable, Glyph, ProportionalFont};
//! use shuyi_assets::image::{ImageInfo, ImageRect, ImageTable};
//! use shuyi_ui::frame::text::{TextAlign, TextStyle, layout};
//!
//! let mut font = ProportionalFont::new(8);
//! font.pages = vec!["ui_0.png".into()];
//! font.glyphs.insert('A', Glyph::new(0, ImageRect { x: 0, y: 0, w: 5, h: 7 }, 6));
//! font.glyphs.insert(' ', Glyph::new(0, ImageRect { x: 0, y: 0, w: 0, h: 0 }, 3));
//! let images = ImageTable::new([("fonts/ui_0.png", ImageInfo::new(16, 8))].into());
//! let mut fonts = FontTable::new();
//! let ui = fonts.insert("fonts/ui", font, &images).unwrap();
//!
//! let mut style = TextStyle::new(ui);
//! style.max_width = Some(20);
//! style.align = TextAlign::Right;
//! let placed = layout(fonts.get(ui).unwrap(), "AA AA", &style);
//! // "AA AA" is 27 pixels: it breaks at the space, each line 12 pixels
//! // wide, right-aligned in 20.
//! let xs: Vec<i32> = placed.glyphs.iter().map(|(_, r)| r.x).collect();
//! assert_eq!(xs, [8, 14, 8, 14]);
//! assert_eq!((placed.rect.w, placed.rect.h), (12, 16));
//! ```

use crate::prelude::*;

use shuyi_assets::font::{FALLBACK_GLYPH, Face, FontId, GlyphRef, ProportionalFont};

use crate::frame::color::Rgb;
use crate::frame::glyph_buffer::{Layer, PxRect, Rect};

/// How a run is drawn: its font, colour, alignment, wrapping, outline,
/// shadow and layer.
///
/// Kind 3 of ADR-0039: build it with [`TextStyle::new`] and assign the
/// rest.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash)]
#[non_exhaustive]
pub struct TextStyle {
    /// The font: an id of the game's [`FontTable`](shuyi_assets::font::FontTable).
    pub font: FontId,
    /// Every glyph in this one colour, or `None` for the page's own
    /// colours.
    pub color: Option<Rgb>,
    /// How each line sits in the run's width.
    pub align: TextAlign,
    /// The widest a line may be, in pixels: a line breaks at its last space
    /// that fits, and a word wider than this is cut between its letters.
    /// `None`: lines break only at `\n`.
    pub max_width: Option<u16>,
    /// The most lines drawn: the lines after them are dropped, and the run
    /// is [cut](crate::frame::TextRun::cut).
    pub max_lines: Option<u16>,
    /// Each glyph drawn in this colour one pixel away all round, under the
    /// glyphs.
    pub outline: Option<Rgb>,
    /// One copy of each glyph, under the outline.
    pub shadow: Option<Shadow>,
    /// Under or over the cells' glyphs.
    pub layer: Layer,
}

impl TextStyle {
    /// Text in `font`, in its pages' own colours, left-aligned, unwrapped,
    /// with no outline and no shadow, over the cells' glyphs.
    pub const fn new(font: FontId) -> Self {
        Self {
            font,
            color: None,
            align: TextAlign::Left,
            max_width: None,
            max_lines: None,
            outline: None,
            shadow: None,
            layer: Layer::Over,
        }
    }
}

/// A run's drop shadow: each glyph once more, in one colour, moved.
///
/// Kind 3 of ADR-0039: build it with [`Shadow::new`].
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash)]
#[non_exhaustive]
pub struct Shadow {
    /// Its colour.
    pub color: Rgb,
    /// How far right of the glyph, in pixels (left if negative).
    pub dx: i8,
    /// How far below the glyph, in pixels (above if negative).
    pub dy: i8,
}

impl Shadow {
    /// A shadow in `color`, `dx` pixels right of each glyph and `dy` below.
    pub const fn new(color: Rgb, dx: i8, dy: i8) -> Self {
        Self { color, dx, dy }
    }
}

/// Where each line of a run sits in its width: the run's
/// [`max_width`](TextStyle::max_width), or its widest line.
///
/// Kind 6 of ADR-0039: more may come, so a `match` on it has a `_` arm.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash, Default)]
#[non_exhaustive]
pub enum TextAlign {
    /// Against the left edge.
    #[default]
    Left,
    /// In the middle, an odd pixel left over going right.
    Center,
    /// Against the right edge.
    Right,
}

/// One glyph of shaped text (ADR-0178 §7).
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash)]
#[non_exhaustive]
pub struct ShapedGlyph {
    /// The font's glyph.
    pub glyph: GlyphRef,
    /// The byte offset in the text of the characters it came from.
    pub cluster: u32,
    /// How far the pen moves after it, in pixels, the kerning with the
    /// next glyph added.
    pub advance: i32,
    /// From the pen and the line's top to the glyph's rectangle, in pixels.
    pub offset: (i32, i32),
}

/// A run laid out ([`layout`]).
#[derive(Clone, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub struct TextLayout {
    /// Each glyph drawn, and where its rectangle lands, from the run's
    /// top-left. A glyph with no pixels (a space) isn't drawn.
    pub glyphs: Vec<(ShapedGlyph, PxRect)>,
    /// What the run covers, from its top-left: every line's box (its width
    /// by the line height) and every glyph's rectangle, one pixel bigger
    /// all round with an outline, and stretched by the shadow's offset.
    pub rect: PxRect,
    /// Whether lines were dropped past [`TextStyle::max_lines`].
    pub cut: bool,
    /// The characters the font lacks, each once, in the text's order:
    /// drawn as the font's [`FALLBACK_GLYPH`], or not at all if it lacks
    /// that too.
    pub missing: Vec<char>,
}

/// `text` as glyphs of `font`, in the order they are drawn: each
/// character the font has as its glyph, the kerning between two glyphs
/// added to the first's advance. A character the font lacks is its
/// [`FALLBACK_GLYPH`], or nothing if it lacks that too; `\n` is no glyph.
/// The one place text becomes glyphs.
pub fn shape(font: &ProportionalFont, text: &str) -> Vec<ShapedGlyph> {
    shaped(font, text).0
}

/// [`shape`], and the characters the font lacks, each once.
fn shaped(font: &ProportionalFont, text: &str) -> (Vec<ShapedGlyph>, Vec<char>) {
    let mut glyphs: Vec<ShapedGlyph> = Vec::with_capacity(text.len());
    let mut missing = Vec::new();
    let mut previous: Option<GlyphRef> = None;
    for (at, c) in text.char_indices() {
        if c == '\n' {
            previous = None;
            continue;
        }
        let found = font.glyph(c).or_else(|| {
            if !missing.contains(&c) {
                missing.push(c);
            }
            font.glyph(FALLBACK_GLYPH)
        });
        let Some(glyph) = found else {
            continue;
        };
        let Some(drawn) = font.get(glyph) else {
            continue;
        };
        if let (Some(before), Some(last)) = (previous, glyphs.last_mut()) {
            last.advance += i32::from(font.kerning(before, glyph));
        }
        glyphs.push(ShapedGlyph {
            glyph,
            cluster: u32::try_from(at).unwrap_or(u32::MAX),
            advance: i32::from(drawn.advance),
            offset: (i32::from(drawn.offset.0), i32::from(drawn.offset.1)),
        });
        previous = Some(glyph);
    }
    (glyphs, missing)
}

/// One line: its glyphs (a range of the shaped glyphs) and its width.
struct Line {
    glyphs: core::ops::Range<usize>,
    width: i32,
}

/// `text` in `face` laid out as `style` says, from the run's top-left:
/// lines `line_height` apart, broken at `\n` and, with a
/// [`max_width`](TextStyle::max_width), at the last space that fits (a
/// word wider than it cut between its letters), each line aligned, the
/// lines past [`max_lines`](TextStyle::max_lines) dropped.
pub fn layout(face: &Face, text: &str, style: &TextStyle) -> TextLayout {
    layout_scaled(face, text, style, 1)
}

/// [`layout`] with each pixel of the font `scale` console pixels wide and
/// high (0 counts as 1), as a frame at a bigger text size draws the run
/// ([`GlyphBuffer::glyph_scale`](crate::frame::GlyphBuffer::glyph_scale)):
/// its glyphs, advances, line height, outline and shadow grow. Its
/// [`max_width`](TextStyle::max_width) doesn't: a bigger run wraps sooner.
pub fn layout_scaled(face: &Face, text: &str, style: &TextStyle, scale: u8) -> TextLayout {
    let font = &face.font;
    let scale = i32::from(scale.max(1));
    let (mut glyphs, missing) = shaped(font, text);
    for g in &mut glyphs {
        g.advance = g.advance.saturating_mul(scale);
        g.offset = (g.offset.0 * scale, g.offset.1 * scale);
    }
    let is_space = |g: &ShapedGlyph| {
        text.get(byte(g.cluster)..)
            .is_some_and(|t| t.starts_with(' '))
    };
    // A glyph's own advance: the kerning with the next glyph left out, as
    // at the end of a line.
    let own = |g: &ShapedGlyph| {
        font.get(g.glyph)
            .map_or(g.advance, |d| i32::from(d.advance) * scale)
    };
    let max_width = style.max_width.map(i32::from);
    let mut lines: Vec<Line> = Vec::new();
    // A paragraph's glyphs: those whose cluster lies between two `\n`.
    let mut start = 0;
    for paragraph in paragraphs(text) {
        let end = start
            + glyphs[start..]
                .iter()
                .take_while(|g| paragraph.contains(&byte(g.cluster)))
                .count();
        let line_of = Glyphs {
            all: &glyphs,
            is_space: &is_space,
            own: &own,
        };
        wrap(&line_of, start..end, max_width, &mut lines);
        start = end;
    }
    let cut = style
        .max_lines
        .is_some_and(|most| lines.len() > usize::from(most));
    if let Some(most) = style.max_lines {
        lines.truncate(usize::from(most));
    }
    let widest = lines.iter().map(|l| l.width).max().unwrap_or(0);
    let room = max_width.unwrap_or(widest);
    let line_height = i32::from(font.line_height) * scale;
    let mut placed = Vec::new();
    let mut bounds: Option<PxRect> = None;
    for (row, line) in (0_i32..).zip(&lines) {
        let left = match style.align {
            TextAlign::Center => room.saturating_sub(line.width) / 2,
            TextAlign::Right => room.saturating_sub(line.width),
            _ => 0,
        };
        let top = row.saturating_mul(line_height);
        bounds = Some(union(bounds, Rect::new(left, top, line.width, line_height)));
        let mut pen = left;
        for shaped in &glyphs[line.glyphs.clone()] {
            if let Some(glyph) = font.get(shaped.glyph) {
                let rect = Rect::new(
                    pen.saturating_add(shaped.offset.0),
                    top.saturating_add(shaped.offset.1),
                    px(glyph.rect.w).saturating_mul(scale),
                    px(glyph.rect.h).saturating_mul(scale),
                );
                if !rect.is_empty() {
                    bounds = Some(union(bounds, rect));
                    placed.push((*shaped, rect));
                }
            }
            pen = pen.saturating_add(shaped.advance);
        }
    }
    let mut rect = bounds.unwrap_or(Rect::new(0, 0, 0, 0));
    if style.outline.is_some() {
        rect = Rect::new(
            rect.x.saturating_sub(scale),
            rect.y.saturating_sub(scale),
            rect.w.saturating_add(2 * scale),
            rect.h.saturating_add(2 * scale),
        );
    }
    if let Some(shadow) = style.shadow {
        let by = (i32::from(shadow.dx) * scale, i32::from(shadow.dy) * scale);
        rect = union(Some(rect), moved(rect, by));
    }
    TextLayout {
        glyphs: placed,
        rect,
        cut,
        missing,
    }
}

/// What `text` in `face` covers when laid out as `style` says, from its
/// top-left: [`layout`]'s [`rect`](TextLayout::rect).
pub fn measure(face: &Face, text: &str, style: &TextStyle) -> PxRect {
    layout(face, text, style).rect
}

/// [`measure`] at a glyph scale ([`layout_scaled`]).
pub fn measure_scaled(face: &Face, text: &str, style: &TextStyle, scale: u8) -> PxRect {
    layout_scaled(face, text, style, scale).rect
}

/// The byte ranges of `text` between its `\n`s.
fn paragraphs(text: &str) -> impl Iterator<Item = core::ops::Range<usize>> + '_ {
    let mut start = 0;
    text.split('\n').map(move |part| {
        let range = start..start + part.len();
        start = range.end + 1;
        range
    })
}

/// The shaped glyphs [`wrap`] breaks into lines, and what it asks of each.
struct Glyphs<'a> {
    all: &'a [ShapedGlyph],
    /// Whether the glyph draws a space.
    is_space: &'a dyn Fn(&ShapedGlyph) -> bool,
    /// Its advance without the kerning with the next glyph.
    own: &'a dyn Fn(&ShapedGlyph) -> i32,
}

/// Breaks the glyphs `range` of one paragraph into lines no wider than
/// `max_width`, pushed onto `lines`: at the last space that fits, or, in a
/// word wider than it, before the glyph that doesn't fit. A line's width
/// is where its pen ends, its trailing spaces left out and its last
/// glyph's kerning with the next line's first too, and a line broken at a
/// space leaves its trailing spaces out.
fn wrap(
    paragraph: &Glyphs<'_>,
    range: core::ops::Range<usize>,
    max_width: Option<i32>,
    lines: &mut Vec<Line>,
) {
    let Glyphs {
        all: glyphs,
        is_space,
        own,
    } = *paragraph;
    // The width of glyphs `from..to`: where the pen ends after the last
    // that isn't a space, with its own advance.
    let width = |from: usize, to: usize| {
        let mut pen = 0;
        let mut end = 0;
        for g in &glyphs[from..to] {
            if !is_space(g) {
                end = i32::saturating_add(pen, own(g));
            }
            pen = i32::saturating_add(pen, g.advance);
        }
        end
    };
    let mut start = range.start;
    let mut pen: i32 = 0;
    let mut space: Option<usize> = None;
    for i in range.clone() {
        let g = &glyphs[i];
        if is_space(g) {
            space = Some(i);
            pen = pen.saturating_add(g.advance);
            continue;
        }
        while let Some(most) = max_width
            && i > start
            && pen.saturating_add(own(g)) > most
        {
            if let Some(s) = space.filter(|&s| s >= start) {
                // Up to the space's word; the spaces stay behind.
                let end = (start..s)
                    .rev()
                    .find(|&j| !is_space(&glyphs[j]))
                    .map_or(start, |j| j + 1);
                lines.push(Line {
                    glyphs: start..end,
                    width: width(start, end),
                });
                start = s + 1;
            } else {
                lines.push(Line {
                    glyphs: start..i,
                    width: width(start, i),
                });
                start = i;
            }
            space = None;
            pen = glyphs[start..i]
                .iter()
                .fold(0_i32, |pen, g| pen.saturating_add(g.advance));
        }
        pen = pen.saturating_add(g.advance);
    }
    lines.push(Line {
        glyphs: start..range.end,
        width: width(start, range.end),
    });
}

/// The smallest rectangle holding `a` (if any) and `b`.
fn union(a: Option<PxRect>, b: PxRect) -> PxRect {
    let Some(a) = a else {
        return b;
    };
    // In `i64`: no sum of two `i32`s overflows it. A side past `i32` is
    // cut to `i32::MAX`.
    let edges = |r: PxRect| {
        let (left, top) = (i64::from(r.x), i64::from(r.y));
        (left, top, left + i64::from(r.w), top + i64::from(r.h))
    };
    let (al, at, ar, ab) = edges(a);
    let (bl, bt, br, bb) = edges(b);
    let (left, top) = (al.min(bl), at.min(bt));
    let (right, bottom) = (ar.max(br), ab.max(bb));
    let fit = |v: i64| i32::try_from(v).unwrap_or(i32::MAX);
    Rect::new(fit(left), fit(top), fit(right - left), fit(bottom - top))
}

/// `r` moved by `(dx, dy)`, saturating.
fn moved(r: PxRect, (dx, dy): (i32, i32)) -> PxRect {
    Rect::new(r.x.saturating_add(dx), r.y.saturating_add(dy), r.w, r.h)
}

/// A cluster as a byte offset.
fn byte(cluster: u32) -> usize {
    usize::try_from(cluster).unwrap_or(usize::MAX)
}

/// Pixels of a page as console pixels.
fn px(v: u32) -> i32 {
    i32::try_from(v).unwrap_or(i32::MAX)
}

#[cfg(test)]
pub(crate) mod test_font;
#[cfg(test)]
mod tests;
