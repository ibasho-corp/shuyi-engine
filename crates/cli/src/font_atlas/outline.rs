//! A TTF or OTF font's glyphs drawn at one size (ADR-0178 §3), at tool
//! time only: `font-atlas --px` cuts them into cells ([`super::read_any`]),
//! and `text-font` lays them on a page ([`crate::text_font`]).
//!
//! Each glyph is drawn unhinted by `skrifa` into `ab_glyph_rasterizer`,
//! and its coverage made pixels: a pixel half covered or more is opaque,
//! the rest clear, or with `smooth` the coverage is kept as alpha. The
//! metrics are rounded to whole pixels.

use std::collections::BTreeMap;

use ab_glyph_rasterizer::{Point, Rasterizer, point};
use shuyi_assets::font::describe;
use shuyi_assets::image::MAX_SIDE;
use skrifa::{DrawMemory, Font, GlyphId, PathSink, ScalerFont};

/// A font's glyphs drawn at one size, and its line, in whole pixels.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Outlines {
    /// One line's top to the next line's top: the ascent, the descent and
    /// the line gap.
    pub line_height: u32,
    /// A line's top to its baseline: the ascent.
    pub baseline: u32,
    /// Each glyph kept, by the character the font maps to it.
    pub glyphs: BTreeMap<char, Raster>,
}

/// One glyph's pixels: a `w × h` rectangle of alpha, placed from the pen
/// and the line's top. A glyph with no ink (a space) is `0 × 0` at
/// `(0, 0)`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Raster {
    /// The pen to the rectangle's left edge, in pixels.
    pub left: i32,
    /// The line's top to the rectangle's top edge, in pixels.
    pub top: i32,
    /// The rectangle's width.
    pub w: u32,
    /// The rectangle's height.
    pub h: u32,
    /// How far the pen moves after the glyph.
    pub advance: u32,
    /// The rectangle's alpha, row by row: 0 or 255, or any level with
    /// `smooth`.
    pub alpha: Vec<u8>,
}

impl Raster {
    /// The alpha at `(x, y)` in the rectangle, 0 outside it.
    pub(crate) fn at(&self, x: u32, y: u32) -> u8 {
        if x >= self.w || y >= self.h {
            return 0;
        }
        let i = u64::from(y) * u64::from(self.w) + u64::from(x);
        usize::try_from(i)
            .ok()
            .and_then(|i| self.alpha.get(i))
            .copied()
            .unwrap_or(0)
    }
}

/// How far a point may sit past a pixel's edge and still count as on it:
/// `skrifa` scales in floats, so a square on a whole pixel lands a hair
/// beside it.
const SNAP: f32 = 1.0 / 64.0;

/// Draws each glyph of the font in `bytes` (a TTF or OTF file) that its
/// character map gives a character `wants` keeps, unhinted at `px` pixels
/// per em. Fails on bytes that aren't such a font, on `px` 0 and on a
/// glyph wider or taller than [`MAX_SIDE`].
pub(crate) fn rasterize(
    bytes: &[u8],
    px: u16,
    smooth: bool,
    wants: impl Fn(char) -> bool,
) -> Result<Outlines, String> {
    if px == 0 {
        return Err("a font is drawn at 1 pixel per em or more, not 0".to_owned());
    }
    let font = Font::new(bytes.to_vec(), 0).ok_or("not a TrueType or OpenType font")?;
    let metrics = font.metrics();
    let line = metrics
        .h_line()
        .ok_or("the font has no line metrics (hhea or OS/2)")?;
    let scale = f32::from(px) / f32::from(metrics.units_per_em);
    let ascent = line.ascender.to_f32() * scale;
    let height =
        (line.ascender.to_f32() - line.descender.to_f32() + line.line_gap.to_f32()) * scale;
    let baseline = whole(ascent).ok_or("the font's ascent is below its baseline")?;
    let line_height = whole(height).ok_or("the font's line has no height")?;
    let mut chosen: BTreeMap<char, GlyphId> = BTreeMap::new();
    for (code, glyph) in font.charmap().unicodes() {
        if let Some(c) = char::from_u32(code).filter(|&c| wants(c)) {
            chosen.entry(c).or_insert(glyph);
        }
    }
    let scaler = ScalerFont::force_unhinted(font, Some(f32::from(px)));
    let advances = scaler.linear_glyph_metrics();
    let mut glyphs = BTreeMap::new();
    for (c, glyph) in chosen {
        let mut path = Path::new(baseline);
        if let Some(outline) = scaler.outline(glyph) {
            outline
                .draw(DrawMemory::Scratch, &mut path)
                .map_err(|e| format!("{}: {e}", describe(c)))?;
        }
        let mut raster = path
            .raster(smooth)
            .map_err(|e| format!("{}: {e}", describe(c)))?;
        raster.advance = whole(advances.h_advance(glyph)).unwrap_or(0);
        glyphs.insert(c, raster);
    }
    Ok(Outlines {
        line_height,
        baseline,
        glyphs,
    })
}

/// `v` rounded to a whole number of pixels, if it is one of 0 to
/// [`u16::MAX`]: no font measure is larger at a size a tool draws.
fn whole(v: f32) -> Option<u32> {
    let v = v.round();
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "checked to be from 0 to u16::MAX first"
    )]
    (v.is_finite() && (0.0..=f32::from(u16::MAX)).contains(&v)).then_some(v as u32)
}

/// The alpha of a pixel `coverage` covers: 255 from half covered, else 0;
/// with `smooth`, the coverage itself.
pub(crate) fn level(coverage: f32, smooth: bool) -> u8 {
    let coverage = coverage.clamp(0.0, 1.0);
    if smooth {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "clamped to 0 to 255 first"
        )]
        let alpha = (coverage * 255.0).round() as u8;
        alpha
    } else if coverage >= 0.5 {
        255
    } else {
        0
    }
}

/// One piece of an outline, in pixels from the pen and the line's top,
/// `y` down.
#[derive(Debug, Clone, Copy)]
enum Segment {
    Line(Point, Point),
    Quad(Point, Point, Point),
    Cubic(Point, Point, Point, Point),
}

impl Segment {
    /// Its points, the controls among them.
    fn points(&self) -> Vec<Point> {
        match *self {
            Self::Line(a, b) => vec![a, b],
            Self::Quad(a, b, c) => vec![a, b, c],
            Self::Cubic(a, b, c, d) => vec![a, b, c, d],
        }
    }

    /// Draws it into `raster`, moved by `by`.
    fn draw(&self, raster: &mut Rasterizer, by: Point) {
        let at = |p: Point| point(p.x - by.x, p.y - by.y);
        match *self {
            Self::Line(a, b) => raster.draw_line(at(a), at(b)),
            Self::Quad(a, b, c) => raster.draw_quad(at(a), at(b), at(c)),
            Self::Cubic(a, b, c, d) => raster.draw_cubic(at(a), at(b), at(c), at(d)),
        }
    }
}

/// The outline a glyph draws, kept to be measured before it is filled.
struct Path {
    /// The baseline's distance from the line's top.
    baseline: f32,
    /// Every piece drawn so far.
    segments: Vec<Segment>,
    /// Where the open contour started.
    start: Point,
    /// Where the pen is.
    at: Point,
}

impl Path {
    /// An empty outline on a line whose baseline is `baseline` pixels down.
    fn new(baseline: u32) -> Self {
        // A baseline is at most u16::MAX ([`whole`]), which f32 holds.
        let baseline = f32::from(u16::try_from(baseline).unwrap_or(u16::MAX));
        Self {
            baseline,
            segments: Vec::new(),
            start: point(0.0, 0.0),
            at: point(0.0, 0.0),
        }
    }

    /// A point of the font (`y` up from the baseline) on the line (`y` down
    /// from its top).
    fn on_line(&self, x: f32, y: f32) -> Point {
        point(x, self.baseline - y)
    }

    /// Ends the open contour back at its start, if it is elsewhere.
    fn end_contour(&mut self) {
        if self.at != self.start {
            self.segments.push(Segment::Line(self.at, self.start));
            self.at = self.start;
        }
    }

    /// Its coverage as alpha ([`level`]), trimmed to the pixels with any.
    fn raster(mut self, smooth: bool) -> Result<Raster, String> {
        self.end_contour();
        let points: Vec<Point> = self.segments.iter().flat_map(Segment::points).collect();
        let Some(Bounds {
            left,
            top,
            right,
            bottom,
            origin,
        }) = bounds(&points)?
        else {
            return Ok(Raster::default());
        };
        let (w, h) = (right - left, bottom - top);
        let side = |v: i32| u32::try_from(v).ok().filter(|&v| v <= MAX_SIDE);
        let (Some(w), Some(h)) = (side(w), side(h)) else {
            return Err(format!(
                "drawn {w}×{h} pixels, but no side may be over {MAX_SIDE}"
            ));
        };
        let len = |v: u32| usize::try_from(v).unwrap_or(0);
        let mut raster = Rasterizer::new(len(w), len(h));
        for segment in &self.segments {
            segment.draw(&mut raster, origin);
        }
        let mut alpha = vec![0u8; len(w) * len(h)];
        raster.for_each_pixel(|i, coverage| {
            if let Some(a) = alpha.get_mut(i) {
                *a = level(coverage, smooth);
            }
        });
        Ok(trim(&Raster {
            left,
            top,
            w,
            h,
            advance: 0,
            alpha,
        }))
    }
}

impl PathSink for Path {
    fn move_to(&mut self, x: f32, y: f32) {
        self.end_contour();
        self.start = self.on_line(x, y);
        self.at = self.start;
    }

    fn line_to(&mut self, x: f32, y: f32) {
        let to = self.on_line(x, y);
        self.segments.push(Segment::Line(self.at, to));
        self.at = to;
    }

    fn quad_to(&mut self, cx0: f32, cy0: f32, x: f32, y: f32) {
        let to = self.on_line(x, y);
        let control = self.on_line(cx0, cy0);
        self.segments.push(Segment::Quad(self.at, control, to));
        self.at = to;
    }

    fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
        let to = self.on_line(x, y);
        let (c0, c1) = (self.on_line(cx0, cy0), self.on_line(cx1, cy1));
        self.segments.push(Segment::Cubic(self.at, c0, c1, to));
        self.at = to;
    }

    fn close(&mut self) {
        self.end_contour();
    }
}

/// The farthest a glyph's edge may be from the pen or the line's top, in
/// pixels: 2^24, past which an `f32` no longer holds every whole number.
const FARTHEST: f32 = 16_777_216.0;

/// The whole pixels around an outline.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Bounds {
    /// The left edge, from the pen.
    left: i32,
    /// The top edge, from the line's top.
    top: i32,
    /// The right edge, from the pen.
    right: i32,
    /// The bottom edge, from the line's top.
    bottom: i32,
    /// The top-left corner as a point, which the outline is drawn from.
    origin: Point,
}

/// The whole pixels around `points`, each edge moved in by [`SNAP`]
/// first; `None` for no points, or none with any area between them.
/// Fails on an edge past [`FARTHEST`].
fn bounds(points: &[Point]) -> Result<Option<Bounds>, String> {
    let Some((first, rest)) = points.split_first() else {
        return Ok(None);
    };
    let (mut lo, mut hi) = (*first, *first);
    for p in rest {
        lo = point(lo.x.min(p.x), lo.y.min(p.y));
        hi = point(hi.x.max(p.x), hi.y.max(p.y));
    }
    let edge = |v: f32| {
        if !(v.is_finite() && v.abs() <= FARTHEST) {
            return Err(format!(
                "drawn {v} pixels from the pen or the line's top, past {FARTHEST}"
            ));
        }
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a whole number within 2^24, which i32 holds"
        )]
        let v = v as i32;
        Ok(v)
    };
    let (x0, y0) = ((lo.x + SNAP).floor(), (lo.y + SNAP).floor());
    let (x1, y1) = ((hi.x - SNAP).ceil(), (hi.y - SNAP).ceil());
    let (left, top, right, bottom) = (edge(x0)?, edge(y0)?, edge(x1)?, edge(y1)?);
    Ok((right > left && bottom > top).then_some(Bounds {
        left,
        top,
        right,
        bottom,
        origin: point(x0, y0),
    }))
}

/// `raster` without its clear rows and columns at each edge; a raster
/// with no pixel set is empty, at `(0, 0)`.
fn trim(raster: &Raster) -> Raster {
    let lit = |x: u32, y: u32| raster.at(x, y) > 0;
    let columns: Vec<u32> = (0..raster.w)
        .filter(|&x| (0..raster.h).any(|y| lit(x, y)))
        .collect();
    let rows: Vec<u32> = (0..raster.h)
        .filter(|&y| (0..raster.w).any(|x| lit(x, y)))
        .collect();
    let (Some(&x0), Some(&x1), Some(&y0), Some(&y1)) =
        (columns.first(), columns.last(), rows.first(), rows.last())
    else {
        return Raster {
            advance: raster.advance,
            ..Raster::default()
        };
    };
    let mut alpha = Vec::new();
    for y in y0..=y1 {
        alpha.extend((x0..=x1).map(|x| raster.at(x, y)));
    }
    let shift = |v: u32| i32::try_from(v).unwrap_or(i32::MAX);
    Raster {
        left: raster.left + shift(x0),
        top: raster.top + shift(y0),
        w: x1 - x0 + 1,
        h: y1 - y0 + 1,
        advance: raster.advance,
        alpha,
    }
}

#[cfg(test)]
pub(crate) mod tests;
