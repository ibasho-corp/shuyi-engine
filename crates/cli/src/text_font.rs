//! `text-font <font.ttf|.otf> <out-dir> --px <n> [--smooth] [--glyphs
//! <chars>]` (ADR-0178 §3): bakes a TTF or OTF font, drawn at `--px`
//! pixels per em, into a proportional font
//! ([`shuyi_assets::font::ProportionalFont`]): `<stem>.ron` in the engine's
//! RON form and its one page `<stem>_0.png`, white with the glyphs' alpha,
//! which the game checks in. It keeps the font's glyphs of
//! [`ATLAS_RANGES`](crate::font_atlas::ATLAS_RANGES) and of `--glyphs`,
//! and fails if the font lacks one of `--glyphs`. A pixel half covered or
//! more is opaque and the rest clear; `--smooth` keeps the coverage as
//! alpha.
//!
//! Without `--smooth`, each pixel opaque or clear, it writes an outline
//! page too, `<stem>_0_outline.png` (ticket 4128): the page dilated, a
//! pixel white where one of its eight neighbours is opaque, so an
//! outlined glyph is one sprite and not eight. Its glyphs are laid out two
//! pixels apart, a pixel in from the page's edges, so no glyph's outline
//! meets another's or leaves the page.
//!
//! The page is 256 pixels wide, or as wide as the widest glyph (and its
//! margin). The glyphs go in code-point order, left to right, one pixel
//! apart (two, with an outline page); a row starts when the next glyph
//! doesn't fit, as far below the tallest glyph of the row above. A page
//! taller than [`MAX_SIDE`] is refused.
//!
//! Its `font_ron` writes the RON form, which `import --print` prints a
//! `BMFont` as too.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use serde::Serialize;
use shuyi_assets::font::{Glyph, ProportionalFont, describe};
use shuyi_assets::image::{Image, ImageRect, MAX_SIDE};

use crate::codec::encode_png;
use crate::font_atlas::AtlasChars;
use crate::font_atlas::outline::{Raster, rasterize};

/// Where a glyph with no pixels is (a space): nowhere.
const NO_RECT: ImageRect = ImageRect {
    x: 0,
    y: 0,
    w: 0,
    h: 0,
};

/// A page's width when no glyph is wider.
pub const PAGE_WIDTH: u32 = 256;

/// What [`run`] bakes, and where it writes it.
///
/// `#[non_exhaustive]` (ADR-0039, kind 4): built with `default()` and its
/// fields assigned, so a new option is a field, not an argument.
///
/// ```
/// # use shuyi_cli::text_font::RunOptions;
/// let mut options = RunOptions::default();
/// options.font = "fonts-src/title.ttf".into();
/// options.out_dir = "assets/fonts".into();
/// options.px = 16;
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct RunOptions {
    /// What the RON's header calls the tool (`shuyi`).
    pub command: String,
    /// The TTF or OTF font.
    pub font: PathBuf,
    /// The folder the font's files go in.
    pub out_dir: PathBuf,
    /// Pixels per em: the size the font is drawn at.
    pub px: u16,
    /// Whether the coverage is kept as alpha (`--smooth`), rather than each
    /// pixel opaque or clear.
    pub smooth: bool,
    /// Characters to keep besides the ranges (`--glyphs`); the font must
    /// have each.
    pub glyphs: String,
}

/// Runs the command: draws `options.font` at `options.px` and writes
/// `<stem>.ron` and `<stem>_0.png` in `options.out_dir`, and
/// `<stem>_0_outline.png` for a font whose alpha is only 0 or 255. Returns
/// its summary.
pub fn run(options: &RunOptions) -> Result<String, String> {
    let path = &options.font;
    let shown = path.display();
    let extension = path
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase);
    if !matches!(extension.as_deref(), Some("ttf" | "otf")) {
        return Err(format!(
            "{shown}: text-font reads .ttf and .otf fonts, not this one"
        ));
    }
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .ok_or_else(|| format!("{shown}: no file name"))?;
    let bytes = fs::read(path).map_err(|e| format!("reading {shown}: {e}"))?;
    let chars = AtlasChars::default();
    let wants = |c: char| chars.wants(c) || options.glyphs.contains(c);
    let outlines = rasterize(&bytes, options.px, options.smooth, wants)
        .map_err(|e| format!("{shown}: {e}"))?;
    let mut lacked: Vec<char> = options
        .glyphs
        .chars()
        .filter(|c| !outlines.glyphs.contains_key(c))
        .collect();
    lacked.sort_unstable();
    lacked.dedup();
    if !lacked.is_empty() {
        let named: Vec<String> = lacked.into_iter().map(describe).collect();
        return Err(format!(
            "{shown}: the font lacks {} character(s) of --glyphs: {}",
            named.len(),
            named.join(", ")
        ));
    }
    let page_name = format!("{stem}_0.png");
    let outline_name =
        (!options.smooth && binary(&outlines.glyphs)).then(|| format!("{stem}_0_outline.png"));
    let (font, page) = bake(
        &outlines.glyphs,
        (outlines.line_height, outlines.baseline),
        &page_name,
        outline_name.as_deref(),
    )
    .map_err(|e| format!("{shown}: {e}"))?;
    let source = path
        .file_name()
        .map_or_else(|| stem.clone(), |n| n.to_string_lossy().into_owned());
    let ron = format!(
        "{}{}",
        header(&options.command, &source, options.px, options.smooth),
        font_ron(&font)
    );
    let mut files = vec![
        (format!("{stem}.ron"), ron.into_bytes()),
        (page_name, encode_png(page.width, page.height, &page.rgba)?),
    ];
    if let Some(name) = outline_name {
        let outline = dilated(&page);
        files.push((
            name,
            encode_png(outline.width, outline.height, &outline.rgba)?,
        ));
    }
    let out_dir = &options.out_dir;
    fs::create_dir_all(out_dir).map_err(|e| format!("creating {}: {e}", out_dir.display()))?;
    for (file, bytes) in &files {
        let path = out_dir.join(file);
        fs::write(&path, bytes).map_err(|e| format!("writing {}: {e}", path.display()))?;
    }
    let outline = if font.outline_pages.is_empty() {
        ""
    } else {
        " and its outline page"
    };
    Ok(format!(
        "text-font: {} glyphs, lines of {} px, a page of {}×{} px{outline} → {}",
        font.glyphs.len(),
        font.line_height,
        page.width,
        page.height,
        out_dir.display()
    ))
}

/// The RON's generated-file header: the tool as `command`, the source file
/// and the size it was drawn at.
fn header(command: &str, source: &str, px: u16, smooth: bool) -> String {
    let smooth = if smooth { " --smooth" } else { "" };
    format!(
        "// Generated by `{command} text-font --px {px}{smooth}` from {source}. Do not edit.\n// \
         A proportional font: each glyph's rect is on its page, beside this file.\n"
    )
}

/// Whether every glyph of `glyphs` has only alpha 0 or 255: what an
/// outline page draws the same as eight passes.
fn binary(glyphs: &BTreeMap<char, Raster>) -> bool {
    glyphs
        .values()
        .all(|g| g.alpha.iter().all(|&a| a == 0 || a == 255))
}

/// The eight places one pixel away, as the outline's eight passes draw a
/// glyph: `(dx, dy)`.
const AROUND: [(i64, i64); 8] = [
    (-1, -1),
    (0, -1),
    (1, -1),
    (-1, 0),
    (1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
];

/// `page`'s outline page: white, opaque where a pixel one of [`AROUND`]
/// away is opaque on `page` (`out[x, y]` is any of `page[x - dx, y -
/// dy]`), the pixel itself not counted; clear elsewhere.
fn dilated(page: &Image) -> Image {
    let (w, h) = (i64::from(page.width), i64::from(page.height));
    let alpha_at = |x: i64, y: i64| {
        let inside = (0..w).contains(&x) && (0..h).contains(&y);
        let at = usize::try_from((y * w + x) * 4 + 3).ok().filter(|_| inside);
        at.and_then(|i| page.rgba.get(i)).copied().unwrap_or(0)
    };
    let mut out = Image::filled(page.width, page.height, [255, 255, 255, 0]);
    for y in 0..h {
        for x in 0..w {
            if AROUND
                .iter()
                .any(|&(dx, dy)| alpha_at(x - dx, y - dy) == 255)
                && let Some(alpha) = usize::try_from((y * w + x) * 4 + 3)
                    .ok()
                    .and_then(|i| out.rgba.get_mut(i))
            {
                *alpha = 255;
            }
        }
    }
    out
}

/// The font of `glyphs` on lines `line_height` pixels apart with their
/// baseline at `baseline`, laid out on one page named `page_name`
/// ([`layout`]), and that page: white, each glyph's alpha at its rect.
/// With `outline_name`, the font names it its page's outline page, and
/// the glyphs are laid out to leave room for their outlines.
fn bake(
    glyphs: &BTreeMap<char, Raster>,
    (line_height, baseline): (u32, u32),
    page_name: &str,
    outline_name: Option<&str>,
) -> Result<(ProportionalFont, Image), String> {
    let small = |what: &str, v: u32| {
        u16::try_from(v).map_err(|_| format!("{what} {v} is over {} pixels", u16::MAX))
    };
    let mut font = ProportionalFont::new(small("a line height of", line_height)?);
    font.baseline = small("a baseline of", baseline)?;
    font.pages = vec![page_name.to_owned()];
    font.outline_pages = outline_name.into_iter().map(str::to_owned).collect();
    let margin = u32::from(outline_name.is_some());
    let (rects, width, height) = layout(glyphs, margin)?;
    let mut page = Image::filled(width, height, [255, 255, 255, 0]);
    for (&c, raster) in glyphs {
        let rect = rects.get(&c).copied().unwrap_or(NO_RECT);
        let offset = |v: i32| {
            i16::try_from(v).map_err(|_| format!("{}: an offset of {v} pixels", describe(c)))
        };
        let mut glyph = Glyph::new(0, rect, small(&describe(c), raster.advance)?);
        glyph.offset = (offset(raster.left)?, offset(raster.top)?);
        font.glyphs.insert(c, glyph);
        for y in 0..rect.h {
            for x in 0..rect.w {
                let at = (u64::from(rect.y + y) * u64::from(width) + u64::from(rect.x + x)) * 4 + 3;
                if let Some(alpha) = usize::try_from(at).ok().and_then(|i| page.rgba.get_mut(i)) {
                    *alpha = raster.at(x, y);
                }
            }
        }
    }
    Ok((font, page))
}

/// Where each glyph of `glyphs` goes on the page, and the page's width and
/// height: [`PAGE_WIDTH`] wide or as wide as the widest glyph and its
/// margins, the glyphs in code-point order, left to right, `margin + 1`
/// pixels apart and `margin` pixels in from each edge of the page, a row
/// started when the next doesn't fit, as far below the tallest glyph of the
/// row above. A margin of 1 leaves room for each glyph's outline. A glyph
/// with no pixels is `0 × 0` at `(0, 0)`. Fails for a page taller than
/// [`MAX_SIDE`].
fn layout(
    glyphs: &BTreeMap<char, Raster>,
    margin: u32,
) -> Result<(BTreeMap<char, ImageRect>, u32, u32), String> {
    let gap = margin + 1;
    let width = glyphs
        .values()
        .map(|g| g.w + 2 * margin)
        .fold(PAGE_WIDTH, u32::max);
    let (mut x, mut y, mut row) = (margin, margin, 0u32);
    let mut rects = BTreeMap::new();
    for (&c, glyph) in glyphs {
        if glyph.w == 0 || glyph.h == 0 {
            rects.insert(c, NO_RECT);
            continue;
        }
        if x > margin && x + glyph.w + margin > width {
            y += row + gap;
            (x, row) = (margin, 0);
        }
        rects.insert(
            c,
            ImageRect {
                x,
                y,
                w: glyph.w,
                h: glyph.h,
            },
        );
        x += glyph.w + gap;
        row = row.max(glyph.h);
    }
    let height = (y + row + margin).max(1);
    if height > MAX_SIDE || width > MAX_SIDE {
        return Err(format!(
            "its glyphs need a page of {width}×{height} pixels, and no side may be over \
             {MAX_SIDE}: draw it smaller (--px) or keep fewer glyphs"
        ));
    }
    Ok((rects, width, height))
}

/// What the RON form holds: a [`ProportionalFont`], without its outline
/// pages or its kerning when it has none.
#[derive(Serialize)]
struct FontBody<'a> {
    line_height: u16,
    baseline: u16,
    pages: &'a [String],
    #[serde(skip_serializing_if = "<[String]>::is_empty")]
    outline_pages: &'a [String],
    glyphs: BTreeMap<char, GlyphBody>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    kerning: &'a BTreeMap<(char, char), i16>,
}

/// A [`Glyph`], without its offset when it is none.
#[derive(Serialize)]
struct GlyphBody {
    page: u16,
    rect: ImageRect,
    #[serde(skip_serializing_if = "Offset::is_origin")]
    offset: Offset,
    advance: u16,
}

/// A glyph's offset, written as the pair it is.
#[derive(Serialize)]
#[serde(transparent)]
struct Offset((i16, i16));

impl Offset {
    /// Whether it moves the glyph nowhere.
    fn is_origin(&self) -> bool {
        self.0 == (0, 0)
    }
}

impl From<&Glyph> for GlyphBody {
    fn from(glyph: &Glyph) -> Self {
        Self {
            page: glyph.page,
            rect: glyph.rect,
            offset: Offset(glyph.offset),
            advance: glyph.advance,
        }
    }
}

/// `font` in the engine's RON form, one glyph a line, its lines ended by
/// LF on every system: what `ProportionalFontRon` reads back equal.
pub(crate) fn font_ron(font: &ProportionalFont) -> String {
    let body = FontBody {
        line_height: font.line_height,
        baseline: font.baseline,
        pages: &font.pages,
        outline_pages: &font.outline_pages,
        glyphs: font.glyphs.iter().map(|(&c, g)| (c, g.into())).collect(),
        kerning: &font.kerning,
    };
    // A glyph and a kerning pair each on one line, the pages on one.
    let config = shuyi_assets::ron::pretty_config()
        .depth_limit(2)
        .compact_arrays(true);
    // Plain data of strings, numbers and maps: it always serializes.
    let text = shuyi_assets::ron::to_string_pretty(&body, config).unwrap_or_default();
    format!("{text}\n")
}

#[cfg(test)]
mod tests;
