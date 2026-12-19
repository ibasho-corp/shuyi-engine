//! A proportional font (ADR-0178): glyphs of their own widths, each a
//! rectangle on one of the font's pages, placed from a pen that moves by
//! each glyph's advance and the kerning between two glyphs. Text runs
//! draw it anywhere in console pixels; the cell grid draws
//! [`FontAtlasDef`](super::FontAtlasDef) instead.
//!
//! Its files: the engine's RON form ([`ProportionalFontRon`]) and
//! `BMFont`'s text form ([`BmFont`](super::bmfont::BmFont)). Each names its
//! pages by file name, found beside the font file and checked
//! ([`ProportionalFont::page_problems`]).
//!
//! A font may have an *outline page* for each page: the
//! page's glyphs each dilated one pixel all round, so an outlined glyph is
//! one sprite of it ([`Glyph::outline_rect`]) and not the glyph drawn at
//! the eight places one pixel away. `text-font` writes one for a font whose
//! alpha is only 0 or 255, its glyphs laid two pixels apart.
//!
//! Layout reads a font only through [`ProportionalFont::glyph`],
//! [`ProportionalFont::get`] and [`ProportionalFont::kerning`], by
//! [`GlyphRef`]: a shaper replaces that one step later (ADR-0178 §7).
use crate::prelude::*;

use alloc::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::describe;
use crate::error::ContentError;
use crate::format::{AssetKind, AssetPath, DecodeCx, TextFormat};
use crate::image::ImageRect;
use crate::image::png_size;
use crate::ron::parse_ron;

impl AssetKind for ProportionalFont {
    const NAME: &str = "proportional font";
}

/// A proportional font: its line's metrics, its pages and its glyphs, and
/// the kerning between pairs of them. Integers only.
///
/// Data read from a file (ADR-0039 kind 5): build one in code with
/// [`ProportionalFont::new`] and assign the rest. A field added later is
/// `#[serde(default)]`, so every file still loads.
///
/// ```
/// use shuyi_assets::font::{Glyph, ProportionalFont};
/// use shuyi_assets::image::ImageRect;
///
/// let mut font = ProportionalFont::new(8);
/// font.baseline = 7;
/// font.pages = vec!["title_0.png".into()];
/// let rect = ImageRect { x: 0, y: 0, w: 5, h: 7 };
/// font.glyphs.insert('A', Glyph::new(0, rect, 6));
/// font.glyphs.insert('V', Glyph::new(0, ImageRect { x: 6, ..rect }, 6));
/// font.kerning.insert(('A', 'V'), -1);
/// assert!(font.problems("AV").is_empty());
///
/// let (a, v) = (font.glyph('A').unwrap(), font.glyph('V').unwrap());
/// assert_eq!(font.get(a).map(|g| g.advance), Some(6));
/// assert_eq!(font.kerning(a, v), -1);
/// assert_eq!(font.kerning(v, a), 0);
/// assert_eq!(font.glyph('Z'), None);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProportionalFont {
    /// One line's top to the next line's top, in pixels.
    pub line_height: u16,
    /// A line's top to its baseline, in pixels: at most
    /// [`line_height`](Self::line_height).
    pub baseline: u16,
    /// The pages' file names, as written, each beside the font file
    /// (`title_0.png`). A glyph names its page by its place here.
    #[serde(default)]
    pub pages: Vec<String>,
    /// The outline pages' file names, each beside the font file
    /// (`title_0_outline.png`): page `n`'s is `outline_pages[n]`, the size
    /// of page `n`, white where an outline is. Empty for a font with none,
    /// whose outlines are drawn from the glyphs themselves.
    #[serde(default)]
    pub outline_pages: Vec<String>,
    /// Every glyph, by the character it draws.
    #[serde(default)]
    pub glyphs: BTreeMap<char, Glyph>,
    /// Pixels added to the first glyph's advance when the second follows
    /// it; a pair not here adds none.
    #[serde(default)]
    pub kerning: BTreeMap<(char, char), i16>,
}

/// One glyph of a [`ProportionalFont`].
///
/// Data read from a file (ADR-0039 kind 5): build one with [`Glyph::new`]
/// and assign the rest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Glyph {
    /// Its page: a place in [`ProportionalFont::pages`].
    pub page: u16,
    /// Its pixels on the page.
    pub rect: ImageRect,
    /// From the pen and the line's top to the rectangle's top-left corner,
    /// in pixels: `(x, y)`.
    #[serde(default)]
    pub offset: (i16, i16),
    /// How far the pen moves after it, in pixels, before kerning.
    pub advance: u16,
}

impl Glyph {
    /// What is wrong if this glyph, drawing `c`, reaches past its page of
    /// `width × height` pixels; `None` if it fits.
    fn outside(&self, c: char, width: u32, height: u32) -> Option<String> {
        let r = self.rect;
        let fits = u64::from(r.x) + u64::from(r.w) <= u64::from(width)
            && u64::from(r.y) + u64::from(r.h) <= u64::from(height);
        (!fits).then(|| {
            format!(
                "glyph {}: its rect at ({}, {}), {}×{}, reaches past page {}, which is \
                 {width}×{height} pixels",
                describe(c),
                r.x,
                r.y,
                r.w,
                r.h,
                self.page
            )
        })
    }

    /// What is wrong if this glyph's outline, drawing `c`, leaves a page
    /// of `width × height` pixels: its rectangle grown by one pixel on each
    /// side. `None` if it fits, or if the glyph has no pixels.
    fn outline_outside(&self, c: char, width: u32, height: u32) -> Option<String> {
        let r = self.rect;
        if !self.has_pixels() {
            return None;
        }
        let fits = self.outline_rect().is_some_and(|o| {
            u64::from(o.x) + u64::from(o.w) <= u64::from(width)
                && u64::from(o.y) + u64::from(o.h) <= u64::from(height)
        });
        (!fits).then(|| {
            format!(
                "glyph {}: its outline, its rect at ({}, {}), {}×{}, grown by one pixel, leaves \
                 page {}, which is {width}×{height} pixels",
                describe(c),
                r.x,
                r.y,
                r.w,
                r.h,
                self.page
            )
        })
    }

    /// Its outline's pixels on its page's outline page
    /// ([`ProportionalFont::outline_pages`]): its rectangle grown by one
    /// pixel on each side. `None` for a glyph with no pixels, or one at
    /// the page's top or left edge, whose outline would start before it.
    ///
    /// ```
    /// use shuyi_assets::font::Glyph;
    /// use shuyi_assets::image::ImageRect;
    ///
    /// let glyph = Glyph::new(0, ImageRect { x: 1, y: 1, w: 4, h: 7 }, 5);
    /// assert_eq!(glyph.outline_rect(), Some(ImageRect { x: 0, y: 0, w: 6, h: 9 }));
    /// let edge = Glyph::new(0, ImageRect { x: 0, y: 1, w: 4, h: 7 }, 5);
    /// assert_eq!(edge.outline_rect(), None);
    /// ```
    pub fn outline_rect(&self) -> Option<ImageRect> {
        let r = self.rect;
        if !self.has_pixels() {
            return None;
        }
        Some(ImageRect {
            x: r.x.checked_sub(1)?,
            y: r.y.checked_sub(1)?,
            w: r.w.checked_add(2)?,
            h: r.h.checked_add(2)?,
        })
    }

    /// Whether its rectangle holds any pixel: not a space's `0 × 0`.
    const fn has_pixels(&self) -> bool {
        self.rect.w > 0 && self.rect.h > 0
    }

    /// The glyph at `rect` on page `page`, drawn at the pen and the line's
    /// top (no offset), the pen moving `advance` pixels after it.
    pub const fn new(page: u16, rect: ImageRect, advance: u16) -> Self {
        Self {
            page,
            rect,
            offset: (0, 0),
            advance,
        }
    }
}

/// A glyph of a font, as layout names it: opaque, so a shaped font's glyph
/// that draws no single character (a ligature) can be one later
/// (ADR-0178 §7). Today it holds the character the glyph draws. Found with
/// [`ProportionalFont::glyph`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GlyphRef(char);

impl ProportionalFont {
    /// A font of lines `line_height` pixels apart, its baseline at the
    /// line's bottom, with no pages, glyphs or kerning: assign them, and
    /// [`baseline`](Self::baseline) for a font whose letters go below it.
    pub const fn new(line_height: u16) -> Self {
        Self {
            line_height,
            baseline: line_height,
            pages: Vec::new(),
            outline_pages: Vec::new(),
            glyphs: BTreeMap::new(),
            kerning: BTreeMap::new(),
        }
    }

    /// The glyph that draws `c`, if the font has one: the font's
    /// character map, the one way from text to glyphs.
    pub fn glyph(&self, c: char) -> Option<GlyphRef> {
        self.glyphs.contains_key(&c).then_some(GlyphRef(c))
    }

    /// The glyph `glyph` names, if it is this font's.
    pub fn get(&self, glyph: GlyphRef) -> Option<&Glyph> {
        self.glyphs.get(&glyph.0)
    }

    /// The pixels added to `first`'s advance when `second` follows it: 0
    /// for a pair the font doesn't kern.
    pub fn kerning(&self, first: GlyphRef, second: GlyphRef) -> i16 {
        self.kerning.get(&(first.0, second.0)).copied().unwrap_or(0)
    }

    /// Problems with the font on its own, in plain words: a line height of
    /// 0, a baseline below the line, outline pages that aren't one a page,
    /// a glyph on a page the font lacks, a glyph of `required` it lacks, a
    /// kerning pair naming a glyph it lacks.
    pub fn problems(&self, required: &str) -> Vec<String> {
        let mut out = Vec::new();
        if self.line_height == 0 {
            out.push("line_height must be greater than 0".to_owned());
        }
        if self.baseline > self.line_height {
            out.push(format!(
                "baseline {} is below the line, which is {} pixels high",
                self.baseline, self.line_height
            ));
        }
        let pages = self.pages.len();
        let outlines = self.outline_pages.len();
        if outlines != 0 && outlines != pages {
            out.push(format!(
                "the font has {outlines} outline page(s) for its {pages} page(s): one a page, \
                 or none"
            ));
        }
        for (&c, glyph) in &self.glyphs {
            if usize::from(glyph.page) >= pages {
                out.push(format!(
                    "{} is on page {}, but the font has {pages} page(s)",
                    describe(c),
                    glyph.page
                ));
            }
        }
        let mut missing: Vec<char> = required
            .chars()
            .filter(|c| !self.glyphs.contains_key(c))
            .collect();
        missing.sort_unstable();
        missing.dedup();
        if !missing.is_empty() {
            let named: Vec<String> = missing.into_iter().map(describe).collect();
            out.push(format!("missing required glyphs: {}", named.join(", ")));
        }
        for &(first, second) in self.kerning.keys() {
            for c in [first, second] {
                if !self.glyphs.contains_key(&c) {
                    out.push(format!(
                        "kerning {} then {} names {}, which the font lacks",
                        describe(first),
                        describe(second),
                        describe(c)
                    ));
                }
            }
        }
        out
    }

    /// Problems fitting the glyphs of page `page` onto a picture of
    /// `width × height` pixels: a glyph's rectangle outside it; and, when
    /// the page has an outline page, a glyph's outline
    /// ([`Glyph::outline_rect`]) outside it or meeting another glyph's.
    pub fn page_problems(&self, page: u16, width: u32, height: u32) -> Vec<String> {
        self.placed_problems(page, width, height)
            .into_iter()
            .map(|(_, problem)| problem)
            .collect()
    }

    /// [`page_problems`](Self::page_problems), each with the glyph it
    /// names (the first, of two whose outlines meet).
    fn placed_problems(&self, page: u16, width: u32, height: u32) -> Vec<(char, String)> {
        let on_page = || self.glyphs.iter().filter(|(_, g)| g.page == page);
        let mut out: Vec<(char, String)> = on_page()
            .filter_map(|(&c, g)| g.outside(c, width, height).map(|m| (c, m)))
            .collect();
        if self.outline_pages.get(usize::from(page)).is_none() {
            return out;
        }
        out.extend(
            on_page().filter_map(|(&c, g)| g.outline_outside(c, width, height).map(|m| (c, m))),
        );
        // Each outline's rectangle, moved a pixel right and down so it
        // starts at the glyph's corner (which changes no meeting), sorted by
        // its left edge: two meet only if the later starts before the
        // earlier ends.
        let mut grown: Vec<(char, Glyph, [u64; 4])> = on_page()
            .filter(|(_, g)| g.has_pixels())
            .map(|(&c, &g)| {
                let r = g.rect;
                let (x, y) = (u64::from(r.x), u64::from(r.y));
                (c, g, [x, y, x + u64::from(r.w) + 2, y + u64::from(r.h) + 2])
            })
            .collect();
        grown.sort_by_key(|&(c, _, [x, y, ..])| (x, y, c));
        let mut rest = grown.as_slice();
        while let Some((&(c, glyph, [_, top, right, bottom]), later)) = rest.split_first() {
            rest = later;
            for &(other, theirs, [x, y, _, below]) in later {
                if x >= right {
                    break;
                }
                if theirs.rect != glyph.rect && y < bottom && top < below {
                    out.push((
                        c,
                        format!(
                            "glyph {}'s outline meets glyph {}'s on page {page}: lay glyphs \
                             with an outline page two pixels apart",
                            describe(c),
                            describe(other)
                        ),
                    ));
                }
            }
        }
        out
    }

    /// The font, checked with the pages beside `file`: its
    /// [`problems`](Self::problems) against `required`, each page's and
    /// outline page's PNG read through `cx` (one missing or not a PNG
    /// names its path, and an outline page not its page's size too), and
    /// each page's [`page_problems`](Self::page_problems). A glyph's error
    /// is placed at its line of `file` when `line_of` knows it. Each glyph
    /// is checked once, however many pages the font names.
    pub(crate) fn checked(
        self,
        file: &AssetPath,
        cx: &DecodeCx<'_>,
        required: &str,
        line_of: impl Fn(char) -> Option<u32>,
    ) -> Result<Self, Vec<ContentError>> {
        let mut errors: Vec<ContentError> = self
            .problems(required)
            .into_iter()
            .map(|m| ContentError::new(file.shown(), m))
            .collect();
        // A picture's size, if it reads as a PNG; an error if it doesn't.
        let mut size_of = |name: &str| {
            let path = file.sibling(name);
            let size = cx.bytes(&path).map(|bytes| png_size(&bytes));
            let problem = match size {
                None => Some(ContentError::not_found(cx.shown(&path))),
                Some(None) => Some(ContentError::new(cx.shown(&path), "not a valid PNG file")),
                Some(Some(_)) => None,
            };
            errors.extend(problem);
            (size.flatten(), path)
        };
        let sizes: Vec<Option<(u32, u32)>> =
            self.pages.iter().map(|name| size_of(name).0).collect();
        let mut wrong_sizes = Vec::new();
        for (name, &page) in self.outline_pages.iter().zip(&sizes) {
            if let (Some(outline), path) = size_of(name)
                && let Some(page) = page.filter(|&page| page != outline)
            {
                wrong_sizes.push(ContentError::new(
                    cx.shown(&path),
                    format!(
                        "an outline page of {}×{} pixels, and its page is {}×{}: it must be \
                         its page's size",
                        outline.0, outline.1, page.0, page.1
                    ),
                ));
            }
        }
        errors.extend(wrong_sizes);
        // A glyph on a page the font lacks: `problems` said so.
        for ((page, name), &size) in (0_u16..).zip(&self.pages).zip(&sizes) {
            let Some((width, height)) = size else {
                continue;
            };
            for (c, message) in self.placed_problems(page, width, height) {
                let error = ContentError::new(file.shown(), format!("{message} ({name})"));
                errors.push(match line_of(c) {
                    Some(line) => error.at(line, None),
                    None => error,
                });
            }
        }
        if errors.is_empty() {
            Ok(self)
        } else {
            Err(errors)
        }
    }
}

/// A proportional font in the engine's RON form (`proportional-font`,
/// `.ron`), checked with its pages beside it and the glyphs the game
/// requires.
///
/// ```ron
/// (
///     line_height: 8,
///     baseline: 7,
///     pages: ["title_0.png"],
///     glyphs: {
///         'A': (page: 0, rect: (x: 0, y: 0, w: 5, h: 7), advance: 6),
///         'V': (page: 0, rect: (x: 6, y: 0, w: 5, h: 7), advance: 6),
///     },
///     kerning: {('A', 'V'): -1},
/// )
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProportionalFontRon {
    required: String,
}

impl ProportionalFontRon {
    /// The form of a font that must hold every glyph of `required`.
    pub fn requiring(required: impl Into<String>) -> Self {
        Self {
            required: required.into(),
        }
    }
}

impl TextFormat for ProportionalFontRon {
    type Asset = ProportionalFont;

    fn id(&self) -> &'static str {
        "proportional-font"
    }

    fn read(
        &self,
        file: &AssetPath,
        source: &str,
        cx: &DecodeCx<'_>,
    ) -> Result<ProportionalFont, Vec<ContentError>> {
        let font: ProportionalFont = parse_ron(file.shown(), source).map_err(|e| vec![e])?;
        font.checked(file, cx, &self.required, |_| None)
    }
}

#[cfg(test)]
mod tests;
