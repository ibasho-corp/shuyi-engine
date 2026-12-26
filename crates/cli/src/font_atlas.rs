//! `font-atlas [--no-text] [--wide [<set>=]<wide.bdf>]... [--bold <bold.bdf>] [--px <n> [--cell <w>x<h>]] <font.bdf>... <out-dir>`:
//! turns a BDF bitmap font, or a TTF or OTF drawn at `--px` pixels per em,
//! into a font atlas (`atlas.png` + `atlas.ron`, read as
//! [`shuyi_assets::font::FontAtlasDef`]) and its one-bit copy for a one-bit
//! screen (`atlas_1bit.bin`). It keeps the glyphs the font has of
//! [`ATLAS_RANGES`], of the characters the game's text uses and of the
//! glyphs the project requires ([`AtlasChars`]): when `shuyi.ron` names a
//! game tool program, `font-atlas` runs in it and reads the game's text
//! (`--no-text`: the ranges and the required glyphs only). Further BDF
//! files add glyphs the first lacks (a game's own, e.g. controller button
//! shapes). The atlas must have the glyphs the project requires
//! ([`crate::project::FontAtlas::required_glyphs`]); a character the text
//! uses that the fonts lack is named, and `check` fails on it.
//!
//! `--wide` adds a wide font (Japanese, Chinese), its cells twice as wide
//! as the narrow font's: the atlas keeps its glyphs of the characters the
//! text uses that the narrow fonts lack, and of the project's
//! `wide_glyphs`, each over two cells after the narrow glyphs. A BDF font
//! in JIS X 0208 (`CHARSET_REGISTRY "JISX0208..."`) is read as Unicode,
//! with the crate's `jis` feature (without it, such a font is refused).
//!
//! `--wide <set>=<wide.bdf>` makes a named wide set instead, and may be
//! given once per set ([`WideFont`]): the set keeps the wide characters of
//! the languages that name it (a pack's `lang.ron`'s `wide_font`, the
//! source's `SourceLang::wide_font`), their wide punctuation if they have
//! it wide, and the project's
//! `wide_set_glyphs` for it. An unnamed `--wide` keeps those of the
//! languages that name no set. The sets are laid out one after another,
//! in the order given, after the narrow glyphs.
//!
//! `--bold <bold.bdf>` adds the font's bold face, its cells the same size
//! ([`add_bold`]): the atlas keeps the bold shape of each
//! narrow glyph it has that the bold font has, after the wide sets, and
//! its `atlas.ron` names them (`bold`); a key cap's name is drawn in it.
//!
//! Every atlas says where its glyphs put ink (`ink`, [`ink_of`], and
//! `bold_ink` for the bold face's), which a key cap places its name by.
//!
//! A TTF or OTF font is read at tool time only (ADR-0178 §3), with
//! `--px <n>` ([`OutlineSize`], [`read_any`]): its glyphs the atlas keeps
//! are drawn unhinted at `n` pixels per em, a pixel half covered or more
//! set. Each cell is the widest advance of those glyphs by the font's line,
//! or `--cell <w>x<h>`; each glyph sits at its place from the pen and the
//! line's top, and one past its cell is cut and named in the summary. Every
//! other font drawn from outlines takes the font's cells, and a wide one
//! cells twice as wide. `text-font` ([`crate::text_font`]) bakes the same
//! fonts into a proportional font instead.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;
use shuyi_assets::font::{
    CellWidths, FontAtlasDef, FontInk, InkBox, WideSet, describe, is_combining_mark,
    is_wide_punctuation,
};
use shuyi_assets::image::{Image, ImageRect, MAX_SIDE};
use shuyi_assets::lang::Lang;

use crate::codec::encode_png;
use crate::project::FontAtlas;

/// Unicode ranges copied into the atlas (whatever the font has of them).
pub const ATLAS_RANGES: &[(char, char)] = &[
    (' ', '~'),               // ASCII
    ('\u{a0}', '\u{ff}'),     // Latin-1 supplement
    ('\u{2c7}', '\u{2c7}'),   // ˇ caron
    ('\u{391}', '\u{3c9}'),   // Greek (CP437 has several)
    ('\u{2010}', '\u{206f}'), // General punctuation (• † …)
    ('\u{2190}', '\u{21ff}'), // Arrows
    ('\u{2200}', '\u{22ff}'), // Mathematical operators (≈ ≤ ≥ ∞)
    ('\u{2300}', '\u{23ff}'), // Miscellaneous technical (⌂ ⌐)
    ('\u{2500}', '\u{25ff}'), // Box drawing, blocks, geometric shapes
    ('\u{2600}', '\u{26ff}'), // Miscellaneous symbols (☺ ♣ ♪)
    ('\u{2715}', '\u{2715}'), // ✕ (a controller's cross button)
];

/// Atlas cells per row.
pub const COLUMNS: u32 = 32;

/// The characters an atlas keeps, of those its font has: every one of
/// [`ATLAS_RANGES`], every character the game's text uses, and the glyphs
/// the project requires; never a combining mark or a control character.
/// Its wide sets keep the characters of the languages that draw from them
/// ([`wants_wide`](Self::wants_wide)). [`AtlasChars::default`] is the
/// ranges alone.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AtlasChars {
    /// The characters the text uses.
    used: BTreeSet<char>,
    /// The glyphs the project requires.
    required: BTreeSet<char>,
    /// The characters the text uses, by the wide set its language draws
    /// from (`None`: it names none).
    used_by_set: BTreeMap<Option<String>, BTreeSet<char>>,
    /// The punctuation the text uses that its language has wide
    /// ([`is_wide_punctuation`]), by the wide set it draws from.
    punctuation_by_set: BTreeMap<Option<String>, BTreeSet<char>>,
    /// The wide glyphs the project names for each set, whatever the text
    /// uses (`None`: the unnamed set).
    wide: BTreeMap<Option<String>, BTreeSet<char>>,
}

/// Whether an atlas may keep `c` at all: it isn't a control character or a
/// combining mark.
fn keepable(c: char) -> bool {
    !c.is_control() && !is_combining_mark(c)
}

impl AtlasChars {
    /// The ranges, every character of `lang`'s text ([`Lang::texts`]) and
    /// the glyphs of `required`.
    pub fn of_lang(lang: &Lang, required: &str) -> Self {
        let mut chars = Self {
            required: required.chars().filter(|&c| keepable(c)).collect(),
            ..Self::default()
        };
        let source = &lang.source_lang().code;
        for (at, text) in lang.texts() {
            // Only the language's set and punctuation matter here, not the
            // atlas's own wide glyphs.
            let widths = lang.widths(at.lang.unwrap_or(source), &CellWidths::NARROW);
            let set = widths.wide_font().map(str::to_owned);
            let punctuation = widths.wide_punctuation();
            for c in text.chars().filter(|&c| keepable(c)) {
                chars.used.insert(c);
                chars.used_by_set.entry(set.clone()).or_default().insert(c);
                if punctuation && is_wide_punctuation(c) {
                    let by_set = chars.punctuation_by_set.entry(set.clone());
                    by_set.or_default().insert(c);
                }
            }
        }
        chars
    }

    /// The same characters, and the glyphs of `wide` kept from the
    /// unnamed wide font whatever the text uses (a name entry's letters).
    #[must_use]
    pub fn with_wide(self, wide: &str) -> Self {
        self.with_wide_set(None, wide)
    }

    /// The same characters, and the glyphs of `wide` kept from the wide
    /// font of set `set` (`None`: the unnamed one) whatever the text uses.
    #[must_use]
    pub fn with_wide_set(mut self, set: Option<&str>, wide: &str) -> Self {
        let wide = wide.chars().filter(|&c| keepable(c)).collect();
        self.wide.insert(set.map(str::to_owned), wide);
        self
    }

    /// Whether the atlas keeps `c` in the wide set `set` (`None`: the
    /// unnamed one), if its font has it: a character the text of the
    /// languages drawing from that set uses, or one of the project's wide
    /// glyphs for it, that the narrow fonts (`narrow`) don't have; or
    /// punctuation those languages have wide.
    pub fn wants_wide(&self, c: char, narrow: &BitmapFont, set: Option<&str>) -> bool {
        let of = |by_set: &BTreeMap<Option<String>, BTreeSet<char>>| {
            by_set
                .get(&set.map(str::to_owned))
                .is_some_and(|chars| chars.contains(&c))
        };
        keepable(c)
            && (of(&self.punctuation_by_set)
                || (!(narrow.glyphs.contains_key(&c) && self.wants(c))
                    && (of(&self.used_by_set) || of(&self.wide))))
    }

    /// Whether the atlas keeps `c`, if its font has it.
    pub fn wants(&self, c: char) -> bool {
        keepable(c)
            && (ATLAS_RANGES.iter().any(|(lo, hi)| (lo..=hi).contains(&&c))
                || self.used.contains(&c)
                || self.required.contains(&c))
    }

    /// The characters the text uses, without control characters and
    /// combining marks.
    pub fn used(&self) -> &BTreeSet<char> {
        &self.used
    }
}

/// How many of the characters the text uses that the fonts lack
/// [`run`]'s summary lists by name.
const LACKED_SHOWN: usize = 20;

/// The one-bit atlas's file name, next to `atlas.png`.
pub const ONE_BIT_FILE: &str = "atlas_1bit.bin";

/// A bitmap font: fixed cell size, each glyph an on/off pixel grid placed
/// inside the cell (row-major, `cell_w × cell_h`).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct BitmapFont {
    /// Cell width in pixels.
    pub cell_w: u32,
    /// Cell height in pixels.
    pub cell_h: u32,
    /// Glyph pixels by character.
    pub glyphs: BTreeMap<char, Vec<bool>>,
}

impl BitmapFont {
    /// A font of cells `cell_w` pixels wide and `cell_h` high, with no
    /// glyph yet.
    #[must_use]
    pub fn new(cell_w: u32, cell_h: u32) -> Self {
        Self {
            cell_w,
            cell_h,
            glyphs: BTreeMap::new(),
        }
    }

    /// Adds `extra`'s glyphs. Fails if its cell size differs or it has a
    /// glyph this font already has: extra files add glyphs, they never
    /// change the font's own.
    pub fn add(&mut self, extra: Self) -> Result<(), String> {
        if (extra.cell_w, extra.cell_h) != (self.cell_w, self.cell_h) {
            return Err(format!(
                "cell size {}×{}, expected {}×{}",
                extra.cell_w, extra.cell_h, self.cell_w, self.cell_h
            ));
        }
        for (c, pixels) in extra.glyphs {
            if self.glyphs.insert(c, pixels).is_some() {
                return Err(format!("U+{:04X} is already in the font", u32::from(c)));
            }
        }
        Ok(())
    }
}

/// Numbered, trimmed lines of a BDF file.
type Lines<'a> = dyn Iterator<Item = (usize, &'a str)> + 'a;

/// The font bounding box: width, height, x offset, y offset.
type BoundingBox = [i64; 4];

/// What a BDF font's `ENCODING` numbers are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Encoding {
    /// Unicode code points (`ISO10646`, and any registry but JIS's).
    Unicode,
    /// JIS X 0208 codes, a row and a cell of 0x21 to 0x7E each.
    Jis,
}

impl Encoding {
    /// The encoding a `CHARSET_REGISTRY` value (quoted or not) names.
    fn of_registry(registry: &str) -> Self {
        let registry = registry.trim_matches('"').to_ascii_uppercase();
        if registry.starts_with("JISX0208") {
            Self::Jis
        } else {
            Self::Unicode
        }
    }

    /// The character of `ENCODING` number `code`, if it has one.
    fn char_of(self, code: i64) -> Option<char> {
        match self {
            Self::Unicode => u32::try_from(code).ok().and_then(char::from_u32),
            Self::Jis => jis_char(code),
        }
    }

    /// Whether this build reads fonts of this encoding: JIS X 0208's
    /// needs the `jis` feature.
    const fn read_here(self) -> bool {
        matches!(self, Self::Unicode) || cfg!(feature = "jis")
    }
}

/// Why a JIS font isn't read without the `jis` feature.
const NO_JIS: &str = "the font is in JIS X 0208 (CHARSET_REGISTRY JISX0208): turn on \
                      shuyi-cli's `jis` feature for the game's tools, or convert the font to \
                      Unicode";

/// The Unicode character of JIS X 0208 code `code` (row in the high byte,
/// cell in the low), read as its EUC-JP bytes (both bytes with their high
/// bit set), or `None` if it has none. Without the `jis` feature, none
/// ([`parse_bdf`] refuses such a font first).
#[cfg(not(feature = "jis"))]
fn jis_char(_: i64) -> Option<char> {
    None
}

/// The Unicode character of JIS X 0208 code `code` (row in the high byte,
/// cell in the low), read as its EUC-JP bytes (both bytes with their high
/// bit set), or `None` if it has none.
#[cfg(feature = "jis")]
fn jis_char(code: i64) -> Option<char> {
    let [_, _, _, _, _, _, row, cell] = code.to_be_bytes();
    let inside = |b: u8| (0x21..=0x7e).contains(&b);
    if !(inside(row) && inside(cell)) || code >> 16 != 0 {
        return None;
    }
    let bytes = [row | 0x80, cell | 0x80];
    let (text, malformed) = encoding_rs::EUC_JP.decode_without_bom_handling(&bytes);
    let mut chars = text.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) if !malformed => Some(c),
        _ => None,
    }
}

/// Parses a BDF font. Glyph bitmaps are positioned in the cell using the
/// font and glyph bounding boxes; pixels outside the cell are dropped. A
/// font whose `CHARSET_REGISTRY` is JIS X 0208's has its codes read as
/// Unicode (with the `jis` feature; refused without it); a code with no
/// Unicode character is left out.
pub fn parse_bdf(text: &str) -> Result<BitmapFont, String> {
    let mut lines = text.lines().enumerate().map(|(i, l)| (i + 1, l.trim()));
    let mut font_box: Option<BoundingBox> = None;
    let mut encoding = Encoding::Unicode;
    let mut glyphs = BTreeMap::new();
    while let Some((n, line)) = lines.next() {
        let mut words = line.split_whitespace();
        match words.next() {
            Some("FONTBOUNDINGBOX") => font_box = Some(numbers(words, n)?),
            Some("CHARSET_REGISTRY") => {
                encoding = Encoding::of_registry(words.next().unwrap_or_default());
                if !encoding.read_here() {
                    return Err(format!("line {n}: {NO_JIS}"));
                }
            }
            Some("STARTCHAR") => {
                let font_box =
                    font_box.ok_or(format!("line {n}: STARTCHAR before FONTBOUNDINGBOX"))?;
                if let (Some(c), pixels) = parse_char(&mut lines, font_box, encoding)? {
                    glyphs.insert(c, pixels);
                }
            }
            _ => {}
        }
    }
    let [w, h, _, _] = font_box.ok_or("no FONTBOUNDINGBOX")?;
    let size = |v: i64| u32::try_from(v).ok().filter(|&v| v > 0);
    let (Some(cell_w), Some(cell_h)) = (size(w), size(h)) else {
        return Err(format!("bad FONTBOUNDINGBOX size {w}×{h}"));
    };
    Ok(BitmapFont {
        cell_w,
        cell_h,
        glyphs,
    })
}

/// Parses one glyph, from after `STARTCHAR` through `ENDCHAR`. The char is
/// `None` for glyphs without a Unicode character in `encoding`.
fn parse_char(
    lines: &mut Lines<'_>,
    font_box: BoundingBox,
    font_encoding: Encoding,
) -> Result<(Option<char>, Vec<bool>), String> {
    let [cell_w, cell_h, _, _] = font_box;
    let mut encoding = None;
    let mut glyph_box = None;
    let mut pixels = vec![false; to_usize(cell_w * cell_h)];
    while let Some((n, line)) = lines.next() {
        let mut words = line.split_whitespace();
        match words.next() {
            Some("ENCODING") => {
                let [e] = numbers(words, n)?;
                encoding = font_encoding.char_of(e);
            }
            Some("BBX") => glyph_box = Some(numbers(words, n)?),
            Some("BITMAP") => {
                let glyph_box = glyph_box.ok_or(format!("line {n}: BITMAP before BBX"))?;
                parse_bitmap(lines, n, font_box, glyph_box, &mut pixels)?;
            }
            Some("ENDCHAR") => break,
            _ => {}
        }
    }
    Ok((encoding, pixels))
}

/// Reads a glyph's hex bitmap rows (after `BITMAP` on line `start`) and sets
/// the matching cell pixels.
fn parse_bitmap(
    lines: &mut Lines<'_>,
    start: usize,
    [cell_w, cell_h, font_x, font_y]: BoundingBox,
    [width, height, glyph_x, glyph_y]: BoundingBox,
    pixels: &mut [bool],
) -> Result<(), String> {
    // Rows from the cell top to the glyph top: cell ascent minus glyph top.
    let top = (cell_h + font_y) - (glyph_y + height);
    for row in 0..height {
        let (n, hex) = lines
            .next()
            .ok_or(format!("line {start}: bitmap ends early"))?;
        let bits =
            u128::from_str_radix(hex, 16).map_err(|e| format!("line {n}: bad bitmap row: {e}"))?;
        let row_bits = i64::try_from(hex.len() * 4).unwrap_or(0);
        for col in 0..width.min(row_bits) {
            let (x, y) = (glyph_x - font_x + col, top + row);
            let on = (bits >> (row_bits - 1 - col)) & 1 == 1;
            if on && (0..cell_w).contains(&x) && (0..cell_h).contains(&y) {
                pixels[to_usize(y * cell_w + x)] = true;
            }
        }
    }
    Ok(())
}

/// Parses exactly `N` integers from `words`.
fn numbers<'a, const N: usize>(
    words: impl Iterator<Item = &'a str>,
    line: usize,
) -> Result<[i64; N], String> {
    let v: Vec<i64> = words
        .map(str::parse)
        .collect::<Result<_, _>>()
        .map_err(|e| format!("line {line}: {e}"))?;
    v.try_into()
        .map_err(|v: Vec<i64>| format!("line {line}: expected {N} numbers, got {}", v.len()))
}

/// Non-negative `i64` → `usize` (callers only pass in-range values).
fn to_usize(v: i64) -> usize {
    usize::try_from(v).unwrap_or(0)
}

/// The atlas: the glyph map, plus its picture (white where the glyph is
/// set, transparent elsewhere).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Atlas {
    /// Layout and glyph map.
    pub def: FontAtlasDef,
    /// The picture.
    pub image: Image,
}

/// Lays out every glyph of `font` that `chars` wants, in codepoint order,
/// [`COLUMNS`] per row.
pub fn build_atlas(font: &BitmapFont, chars: &AtlasChars) -> Atlas {
    build_wide_atlas(font, None, chars)
}

/// [`build_atlas`], and after the narrow glyphs the glyphs of `wide` that
/// `chars` wants wide ([`AtlasChars::wants_wide`]), in codepoint order,
/// each over two cells of one row: the unnamed wide set.
/// [`build_atlas_with_sets`] says more.
pub fn build_wide_atlas(font: &BitmapFont, wide: Option<&BitmapFont>, chars: &AtlasChars) -> Atlas {
    let wide: Vec<(Option<&str>, &BitmapFont)> =
        wide.map(|wide| (None, wide)).into_iter().collect();
    build_atlas_with_sets(font, &wide, chars)
}

/// [`build_atlas`], and after the narrow glyphs each wide set of `wides`
/// (`None`: the unnamed one) in turn: the glyphs of its font that `chars`
/// wants in it ([`AtlasChars::wants_wide`]), in codepoint order, each over
/// two cells of one row. A wide font's cells must be twice as wide as
/// `font`'s and as tall ([`check_wide`]).
pub fn build_atlas_with_sets(
    font: &BitmapFont,
    wides: &[(Option<&str>, &BitmapFont)],
    chars: &AtlasChars,
) -> Atlas {
    let chosen: Vec<(&char, &Vec<bool>)> = font
        .glyphs
        .iter()
        .filter(|&(&c, _)| chars.wants(c))
        .collect();
    let mut next = u32::try_from(chosen.len()).unwrap_or(u32::MAX);
    let glyphs = chosen.iter().map(|&(&c, _)| c).zip(0..).collect();
    let mut def = FontAtlasDef::new(font.cell_w, font.cell_h, glyphs, COLUMNS);
    let mut placed_wide: Vec<(u32, &Vec<bool>)> = Vec::new();
    for &(set, wide) in wides {
        let mut cells = WideSet::new();
        let wanted = wide
            .glyphs
            .iter()
            .filter(|&(&c, _)| chars.wants_wide(c, font, set));
        for (&c, pixels) in wanted {
            if next % COLUMNS == COLUMNS - 1 {
                next += 1; // Never split across a row's end.
            }
            cells.insert(c, next);
            placed_wide.push((next, pixels));
            next += 2;
        }
        match set {
            None => def.wide = cells,
            Some(name) => {
                def.wide_sets.insert(name.to_owned(), cells);
            }
        }
    }
    def.ink = ink_of(font, &def.glyphs);
    let rows = next.div_ceil(COLUMNS).max(1);
    let (width, height) = (COLUMNS * font.cell_w, rows * font.cell_h);
    let mut rgba = vec![0u8; to_usize(i64::from(width) * i64::from(height) * 4)];
    let wide_rect = |index: u32| {
        let rect = def.cell_rect(index);
        ImageRect {
            w: rect.w * 2,
            ..rect
        }
    };
    let placed = chosen
        .iter()
        .map(|&(&c, pixels)| (def.glyph_rect(c), pixels))
        .chain(
            placed_wide
                .iter()
                .map(|&(i, pixels)| (Some(wide_rect(i)), pixels)),
        );
    for (rect, pixels) in placed {
        let Some(rect) = rect else {
            continue;
        };
        for (i, _) in pixels.iter().enumerate().filter(|&(_, &on)| on) {
            let i = u32::try_from(i).unwrap_or(0);
            let (x, y) = (rect.x + i % rect.w, rect.y + i / rect.w);
            let at = to_usize((i64::from(y) * i64::from(width) + i64::from(x)) * 4);
            rgba[at..at + 4].copy_from_slice(&[255; 4]);
        }
    }
    Atlas {
        def,
        image: Image {
            width,
            height,
            rgba,
        },
    }
}

/// The leftmost, top, rightmost and bottom pixel `pixels` (a glyph of a
/// font `w` pixels wide) ink; `None` for a blank glyph.
fn ink_box(pixels: &[bool], w: usize) -> Option<InkBox> {
    let at = |v: usize| u32::try_from(v).unwrap_or(u32::MAX);
    let lit = pixels.iter().enumerate().filter(|&(_, &on)| on);
    lit.map(|(i, _)| (at(i % w), at(i / w)))
        .fold(None, |ink: Option<InkBox>, (x, y)| {
            Some(match ink {
                None => InkBox::new(x, y, x, y),
                Some(b) => {
                    InkBox::new(b.left.min(x), b.top.min(y), b.right.max(x), b.bottom.max(y))
                }
            })
        })
}

/// Where the glyphs of `font` that `glyphs` keeps put ink ([`FontInk`]):
/// the capitals' box, each edge the one most capitals `A`–`Z` share (the
/// smaller of two as common), so a `Q`'s tail doesn't move it; and the
/// columns of each printable ASCII glyph whose ink doesn't span the
/// capitals'. Terminus 8 × 16's capitals are columns 1 to 6, rows 2 to 11,
/// and its `W` columns 0 to 6. `None` if it keeps no capital with ink.
pub fn ink_of(font: &BitmapFont, glyphs: &BTreeMap<char, u32>) -> Option<FontInk> {
    let w = to_usize(i64::from(font.cell_w)).max(1);
    let kept = |c: &char| glyphs.contains_key(c);
    let boxes: Vec<InkBox> = ('A'..='Z')
        .filter(kept)
        .filter_map(|c| font.glyphs.get(&c))
        .filter_map(|pixels| ink_box(pixels, w))
        .collect();
    let most = |edge: fn(&InkBox) -> u32| {
        let mut counts: BTreeMap<u32, usize> = BTreeMap::new();
        for ink in &boxes {
            *counts.entry(edge(ink)).or_default() += 1;
        }
        // The first of the most common: `max_by_key` keeps the last.
        counts
            .into_iter()
            .rev()
            .max_by_key(|&(_, n)| n)
            .map(|(v, _)| v)
    };
    let capitals = InkBox::new(
        most(|b| b.left)?,
        most(|b| b.top)?,
        most(|b| b.right)?,
        most(|b| b.bottom)?,
    );
    let mut ink = FontInk::new(capitals);
    for c in (' '..='~').filter(kept) {
        let Some(own) = font.glyphs.get(&c).and_then(|pixels| ink_box(pixels, w)) else {
            continue;
        };
        if (own.left, own.right) != (capitals.left, capitals.right) {
            ink.columns.insert(c, [own.left, own.right]);
        }
    }
    Some(ink)
}

/// `atlas` with the bold face `bold`: the bold shape of each
/// narrow glyph it has that `bold` has, in codepoint order after all its
/// other cells, and their ink. Fails if `bold`'s cells aren't the atlas's
/// size.
pub fn add_bold(atlas: Atlas, bold: &BitmapFont) -> Result<Atlas, String> {
    let Atlas { mut def, image } = atlas;
    if (bold.cell_w, bold.cell_h) != (def.cell_w, def.cell_h) {
        return Err(format!(
            "a bold font's cells are the font's size: {}×{}, not {}×{}",
            def.cell_w, def.cell_h, bold.cell_w, bold.cell_h
        ));
    }
    let shapes: Vec<(char, &Vec<bool>)> = def
        .glyphs
        .keys()
        .filter_map(|c| bold.glyphs.get(c).map(|pixels| (*c, pixels)))
        .collect();
    let first = def.cell_end();
    def.bold = shapes.iter().map(|&(c, _)| c).zip(first..).collect();
    def.bold_ink = ink_of(bold, &def.bold);
    let cells = first + u32::try_from(shapes.len()).unwrap_or(u32::MAX);
    let height = cells.div_ceil(COLUMNS).max(1) * def.cell_h;
    let mut rgba = image.rgba;
    rgba.resize(to_usize(i64::from(image.width) * i64::from(height) * 4), 0);
    for (c, pixels) in shapes {
        let Some(rect) = def.bold_rect(c) else {
            continue;
        };
        for (i, _) in pixels.iter().enumerate().filter(|&(_, &on)| on) {
            let i = u32::try_from(i).unwrap_or(0);
            let (x, y) = (rect.x + i % rect.w, rect.y + i / rect.w);
            let at = to_usize((i64::from(y) * i64::from(image.width) + i64::from(x)) * 4);
            rgba[at..at + 4].copy_from_slice(&[255; 4]);
        }
    }
    Ok(Atlas {
        def,
        image: Image {
            width: image.width,
            height,
            rgba,
        },
    })
}

/// Whether `wide` fits beside `font` as its wide font: its cells twice as
/// wide and as tall.
pub fn check_wide(font: &BitmapFont, wide: &BitmapFont) -> Result<(), String> {
    let want = (font.cell_w * 2, font.cell_h);
    if (wide.cell_w, wide.cell_h) == want {
        Ok(())
    } else {
        Err(format!(
            "a wide font's cells are twice as wide as the font's: {}×{}, not {}×{}",
            want.0, want.1, wide.cell_w, wide.cell_h
        ))
    }
}

/// The one-bit atlas ([`ONE_BIT_FILE`]) of the atlas
/// picture `image` laid out as `def`: each glyph in
/// cell index order, one byte per pixel row, the highest bit the left
/// pixel, set where the picture isn't see-through; a wide glyph's two
/// halves are two cells like any other. Fails for cells wider than 8
/// pixels.
pub fn one_bit(def: &FontAtlasDef, image: &Image) -> Result<Vec<u8>, String> {
    if def.cell_w > 8 {
        return Err(format!(
            "the one-bit atlas holds cells up to 8 pixels wide, not {}",
            def.cell_w
        ));
    }
    let count = def.cell_end();
    let mut out = Vec::with_capacity(to_usize(i64::from(count) * i64::from(def.cell_h)));
    for index in 0..count {
        let cell = def.cell_rect(index);
        for y in cell.y..cell.y + cell.h {
            let mut row = 0u8;
            for x in cell.x..cell.x + cell.w {
                let alpha =
                    to_usize((i64::from(y) * i64::from(image.width) + i64::from(x)) * 4 + 3);
                let lit = image.rgba.get(alpha).is_some_and(|&a| a > 0);
                row |= u8::from(lit) << (7 - (x - cell.x));
            }
            out.push(row);
        }
    }
    Ok(out)
}

/// What `atlas.ron` holds: a [`FontAtlasDef`], without its `wide`, its
/// `wide_sets`, its `bold` or its ink when there are none, so an atlas without them is
/// written as before.
#[derive(Serialize)]
struct AtlasRonBody<'a> {
    cell_w: u32,
    cell_h: u32,
    columns: u32,
    glyphs: &'a BTreeMap<char, u32>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    wide: &'a WideSet,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    wide_sets: &'a BTreeMap<String, WideSet>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    bold: &'a BTreeMap<char, u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    ink: Option<&'a FontInk>,
    #[serde(skip_serializing_if = "Option::is_none")]
    bold_ink: Option<&'a FontInk>,
}

/// The `atlas.ron` text for `def`, with a generated-file header naming
/// the tool as `command` and pointing at `readme`, if there is one.
pub fn atlas_ron(
    def: &FontAtlasDef,
    source_name: &str,
    command: &str,
    readme: Option<&str>,
) -> Result<String, String> {
    // LF on every OS, so regenerating never churns line endings.
    // A glyph's ink columns on one line each (`'W': (0, 6),`).
    let config = shuyi_assets::ron::pretty_config().compact_arrays(true);
    let body = AtlasRonBody {
        cell_w: def.cell_w,
        cell_h: def.cell_h,
        columns: def.columns,
        glyphs: &def.glyphs,
        wide: &def.wide,
        wide_sets: &def.wide_sets,
        bold: &def.bold,
        ink: def.ink.as_ref(),
        bold_ink: def.bold_ink.as_ref(),
    };
    let body = shuyi_assets::ron::to_string_pretty(&body, config).map_err(|e| e.to_string())?;
    let first = format!("// Generated by `{command} font-atlas` from {source_name}. Do not edit");
    let maps = "Maps each glyph to its cell in atlas.png.";
    Ok(match readme {
        Some(readme) => format!("{first};\n// see {readme}. {maps}\n{body}\n"),
        None => format!("{first}.\n// {maps}\n{body}\n"),
    })
}

/// Reads and parses the BDF font at `path`.
pub fn read_font(path: &Path) -> Result<BitmapFont, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("reading {}: {e}", path.display()))?;
    parse_bdf(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// The size a TTF or OTF font is drawn at for an atlas (`--px`), and its
/// cell when pinned (`--cell`): without one, the cell is the widest
/// advance of the glyphs kept by the line's height ([`read_any`]).
///
/// `#[non_exhaustive]` (ADR-0039, kind 4): built with [`OutlineSize::new`]
/// and [`OutlineSize::with_cell`].
///
/// ```
/// # use shuyi_cli::font_atlas::OutlineSize;
/// let size = OutlineSize::new(8).with_cell((8, 8));
/// assert_eq!((size.px, size.cell), (8, Some((8, 8))));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct OutlineSize {
    /// Pixels per em: the font's size.
    pub px: u16,
    /// Each cell's width and height in pixels, if pinned.
    pub cell: Option<(u32, u32)>,
}

impl OutlineSize {
    /// The size `px` pixels per em, its cell measured from the font.
    pub const fn new(px: u16) -> Self {
        Self { px, cell: None }
    }

    /// The same size, each cell `cell`: a width then a height in pixels.
    #[must_use]
    pub const fn with_cell(self, cell: (u32, u32)) -> Self {
        Self {
            cell: Some(cell),
            ..self
        }
    }
}

/// The cell `--cell` names: `<w>x<h>` in pixels, each more than 0.
pub(crate) fn parse_cell(arg: &str) -> Option<(u32, u32)> {
    let (w, h) = arg.split_once(['x', 'X', '×'])?;
    let size = |v: &str| v.parse::<u32>().ok().filter(|&v| v > 0);
    Some((size(w)?, size(h)?))
}

/// Reads the font at `path` by its extension: a `.bdf` whole
/// ([`read_font`]; `wants` unused, as [`build_atlas`] keeps the characters
/// the atlas wants), a `.ttf` or `.otf` drawn at `outline`'s size with the
/// glyphs `wants` keeps, each cut into a cell ([`OutlineSize`]). Returns
/// the font and the characters of the glyphs that reached past their cells
/// and were cut, in code-point order. Fails on a TTF or OTF without a size
/// and on any other extension.
pub fn read_any(
    path: &Path,
    outline: Option<OutlineSize>,
    wants: &dyn Fn(char) -> bool,
) -> Result<(BitmapFont, Vec<char>), String> {
    read_cells(path, outline, wants, 1)
}

/// [`read_any`], its cells `span` atlas cells wide: 2 for a wide font,
/// whose glyphs each take two of the atlas's cells.
fn read_cells(
    path: &Path,
    outline: Option<OutlineSize>,
    wants: &dyn Fn(char) -> bool,
    span: u32,
) -> Result<(BitmapFont, Vec<char>), String> {
    let extension = path
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase);
    match extension.as_deref() {
        Some("bdf") => Ok((read_font(path)?, Vec::new())),
        Some("ttf" | "otf") => {
            let shown = path.display();
            let size = outline.ok_or_else(|| {
                format!(
                    "{shown}: a TTF or OTF font is drawn at a size: give it in pixels per em with \
                     --px <n>"
                )
            })?;
            let bytes = fs::read(path).map_err(|e| format!("reading {shown}: {e}"))?;
            let outlines = outline::rasterize(&bytes, size.px, false, wants)
                .map_err(|e| format!("{shown}: {e}"))?;
            in_cells(&outlines, size.cell, span).map_err(|e| format!("{shown}: {e}"))
        }
        _ => Err(format!(
            "{}: font-atlas reads .bdf, .ttf and .otf fonts, not this one",
            path.display()
        )),
    }
}

/// `outlines` as a cell font: each cell `cell`, or else the widest advance
/// by the line's height, each glyph's opaque pixels at its place in it.
/// Returns the characters of the glyphs cut at their cell's edge too. A
/// cell spans `span` of the atlas's cells (2 for a wide font).
fn in_cells(
    outlines: &outline::Outlines,
    cell: Option<(u32, u32)>,
    span: u32,
) -> Result<(BitmapFont, Vec<char>), String> {
    let widest = outlines.glyphs.values().map(|g| g.advance).max();
    let (cell_w, cell_h) = match cell {
        Some(cell) => cell,
        None => (widest.unwrap_or(0), outlines.line_height),
    };
    if cell_w == 0 || cell_h == 0 {
        return Err(format!(
            "cells of {cell_w}×{cell_h} pixels: the font has no glyph of the characters the \
             atlas keeps with an advance, or no line height"
        ));
    }
    // The atlas's picture is `COLUMNS` cells wide, and no picture's side is
    // over `MAX_SIDE`: a larger cell is refused before any is made. A wide
    // glyph spans two of its cells.
    let widest = MAX_SIDE / COLUMNS * span;
    if cell_w > widest || cell_h > MAX_SIDE {
        return Err(format!(
            "cells of {cell_w}×{cell_h} pixels: a cell is at most {widest} pixels wide, so the \
             atlas's {COLUMNS} columns fit a picture's {MAX_SIDE}, and at most {MAX_SIDE} high"
        ));
    }
    let to_index = |v: u32| to_usize(i64::from(v));
    let mut glyphs = BTreeMap::new();
    let mut cut = Vec::new();
    for (&c, raster) in &outlines.glyphs {
        let mut pixels = vec![false; to_index(cell_w) * to_index(cell_h)];
        let mut past = false;
        for y in 0..raster.h {
            for x in (0..raster.w).filter(|&x| raster.at(x, y) > 0) {
                let at = |origin: i32, v: u32| i64::from(origin) + i64::from(v);
                let (cx, cy) = (at(raster.left, x), at(raster.top, y));
                let inside =
                    (0..i64::from(cell_w)).contains(&cx) && (0..i64::from(cell_h)).contains(&cy);
                if inside {
                    pixels[to_usize(cy * i64::from(cell_w) + cx)] = true;
                } else {
                    past = true;
                }
            }
        }
        if past {
            cut.push(c);
        }
        glyphs.insert(c, pixels);
    }
    let font = BitmapFont {
        cell_w,
        cell_h,
        glyphs,
    };
    Ok((font, cut))
}

/// A wide font `font-atlas` reads: the set it makes and its BDF file.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct WideFont {
    /// The wide set's name, the atlas's own word that a pack's `wide_font`
    /// names; `None` for the unnamed set.
    pub set: Option<String>,
    /// The BDF file.
    pub path: PathBuf,
}

impl WideFont {
    /// The wide font in BDF file `path`, making the wide set named `set`
    /// (`None` for the unnamed set).
    #[must_use]
    pub fn new(set: Option<String>, path: PathBuf) -> Self {
        Self { set, path }
    }

    /// The wide font `--wide` names: `<set>=<font.bdf>`, or `<font.bdf>`
    /// for the unnamed set. A set's name holds no `/` or `\`, so a path
    /// with an `=` in a folder's name is still a path.
    pub fn parse(arg: &str) -> Self {
        match arg.split_once('=') {
            Some((set, path)) if !set.is_empty() && !set.contains(['/', '\\']) => Self {
                set: Some(set.to_owned()),
                path: PathBuf::from(path),
            },
            _ => Self {
                set: None,
                path: PathBuf::from(arg),
            },
        }
    }
}

/// The line of [`run`]'s summary naming the characters the text uses that
/// `font` and the wide fonts `wides` lack, the first [`LACKED_SHOWN`] by
/// name; `None` if they have them all.
fn lacked(font: &BitmapFont, wides: &[BitmapFont], chars: &AtlasChars) -> Option<String> {
    let lacked: Vec<char> = chars
        .used()
        .iter()
        .copied()
        .filter(|c| !font.glyphs.contains_key(c))
        .filter(|c| !wides.iter().any(|wide| wide.glyphs.contains_key(c)))
        .collect();
    if lacked.is_empty() {
        return None;
    }
    let mut named: Vec<String> = lacked
        .iter()
        .take(LACKED_SHOWN)
        .map(|&c| describe(c))
        .collect();
    if lacked.len() > LACKED_SHOWN {
        named.push(format!("and {} more", lacked.len() - LACKED_SHOWN));
    }
    Some(format!(
        "font-atlas: the fonts lack {} character(s) the text uses: {}",
        lacked.len(),
        named.join(", ")
    ))
}

/// What [`run`] makes an atlas from, and where it writes it.
///
/// `#[non_exhaustive]` (ADR-0039, kind 4): built with `default()` and its
/// fields assigned, so a new option is a field, not an argument.
///
/// ```
/// # use shuyi_cli::font_atlas::RunOptions;
/// let mut options = RunOptions::default();
/// options.fonts = vec!["fonts/cells.bdf".into()];
/// options.out_dir = "assets/fonts".into();
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct RunOptions {
    /// The project's `font_atlas` part: the glyphs the atlas must hold.
    pub rules: FontAtlas,
    /// What `atlas.ron`'s header calls the tool (`shuyi`).
    pub command: String,
    /// The fonts: the first is the font, the rest add glyphs to it.
    pub fonts: Vec<PathBuf>,
    /// The wide fonts, each its own set (one set once).
    pub wides: Vec<WideFont>,
    /// The folder the atlas's files go in.
    pub out_dir: PathBuf,
    /// The characters the atlas keeps.
    pub chars: AtlasChars,
    /// The font's bold face, if there is one ([`add_bold`]).
    pub bold: Option<PathBuf>,
    /// The size a TTF or OTF font is drawn at, and its cell if pinned
    /// (`--px`, `--cell`); `None` reads BDF fonts only ([`read_any`]).
    pub outline: Option<OutlineSize>,
}

/// Runs the command: reads the fonts `options.fonts` and the wide fonts
/// `options.wides`, and writes the glyphs `options.chars` wants to
/// `atlas.png`, `atlas.ron` and `atlas_1bit.bin` in `options.out_dir`,
/// with the bold face `options.bold` if one is named. Fails if the result lacks a glyph `options.rules` require; a
/// character the text uses that the fonts lack is named in the summary,
/// not a failure.
pub fn run(options: &RunOptions) -> Result<String, String> {
    let RunOptions {
        rules,
        command,
        fonts: font_paths,
        wides,
        out_dir,
        chars,
        bold,
        outline,
    } = options;
    let font_path = font_paths.first().ok_or("no font given")?;
    let wants = |c: char| chars.wants(c);
    let (font, mut cut) = read_fonts(font_paths, *outline, &wants)?;
    // Every other font drawn from outlines fits the font's cells.
    let pinned = outline.map(|size| size.with_cell((font.cell_w, font.cell_h)));
    let (wide_fonts, wide_cut) = read_wides(wides, &font, *outline, chars)?;
    cut.extend(wide_cut);
    let by_set: Vec<(Option<&str>, &BitmapFont)> = wides
        .iter()
        .map(|wide| wide.set.as_deref())
        .zip(&wide_fonts)
        .collect();
    let mut atlas = build_atlas_with_sets(&font, &by_set, chars);
    if let Some(path) = bold {
        let (face, bold_cut) = read_any(path, pinned, &wants)?;
        cut.extend(bold_cut);
        atlas = add_bold(atlas, &face).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    let problems = atlas.def.problems(&rules.required_glyphs);
    if !problems.is_empty() {
        return Err(format!(
            "{}: unusable atlas:\n  {}",
            font_path.display(),
            problems.join("\n  ")
        ));
    }
    let names: Vec<String> = font_paths
        .iter()
        .chain(wides.iter().map(|wide| &wide.path))
        .chain(bold)
        .filter_map(|p| p.file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .collect();
    let ron = atlas_ron(
        &atlas.def,
        &names.join(" + "),
        command,
        rules.readme.as_deref(),
    )?;
    let png = encode_png(atlas.image.width, atlas.image.height, &atlas.image.rgba)?;
    let bits = one_bit(&atlas.def, &atlas.image)?;
    fs::create_dir_all(out_dir).map_err(|e| format!("creating {}: {e}", out_dir.display()))?;
    for (file, bytes) in [
        ("atlas.png", png.as_slice()),
        ("atlas.ron", ron.as_bytes()),
        (ONE_BIT_FILE, bits.as_slice()),
    ] {
        let path = out_dir.join(file);
        fs::write(&path, bytes).map_err(|e| format!("writing {}: {e}", path.display()))?;
    }
    let wide_count = wide_count(&atlas.def, wides);
    let bold_count = match atlas.def.bold.len() {
        0 => String::new(),
        n => format!(" and {n} bold"),
    };
    let mut summary = format!(
        "font-atlas: {} glyphs{wide_count}{bold_count}, {}×{} px → {}",
        atlas.def.glyphs.len(),
        atlas.image.width,
        atlas.image.height,
        out_dir.display()
    );
    if let Some(lacked) = lacked(&font, &wide_fonts, chars) {
        summary.push('\n');
        summary.push_str(&lacked);
    }
    if let Some(cut) = cut_line(cut) {
        summary.push('\n');
        summary.push_str(&cut);
    }
    Ok(summary)
}

/// The line of [`run`]'s summary naming the glyphs that reached past
/// their cells and were cut ([`read_any`]); `None` if none was.
fn cut_line(mut cut: Vec<char>) -> Option<String> {
    cut.sort_unstable();
    cut.dedup();
    if cut.is_empty() {
        return None;
    }
    let named: Vec<String> = cut.iter().map(|&c| describe(c)).collect();
    Some(format!(
        "font-atlas: {} glyph(s) reach past their cells and are cut: {} (a larger --cell keeps \
         them whole)",
        cut.len(),
        named.join(", ")
    ))
}

/// The font of `paths`: the first, and the glyphs each other adds, every
/// one read with [`read_any`] keeping what `wants` keeps, the others' cells
/// pinned to the first's when drawn from outlines. Returns the characters
/// of the glyphs cut at their cells' edges too.
fn read_fonts(
    paths: &[PathBuf],
    outline: Option<OutlineSize>,
    wants: &dyn Fn(char) -> bool,
) -> Result<(BitmapFont, Vec<char>), String> {
    let (first, extras) = paths.split_first().ok_or("no font given")?;
    let (mut font, mut cut) = read_any(first, outline, wants)?;
    let pinned = outline.map(|size| size.with_cell((font.cell_w, font.cell_h)));
    for path in extras {
        let (extra, extra_cut) = read_any(path, pinned, wants)?;
        cut.extend(extra_cut);
        font.add(extra)
            .map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok((font, cut))
}

/// The wide fonts `wides` beside `font`, one a set, each read with
/// [`read_any`] keeping what `chars` wants in its set, its cells twice as
/// wide as `font`'s when drawn from outlines ([`check_wide`]). Returns the
/// characters of the glyphs cut at their cells' edges too.
fn read_wides(
    wides: &[WideFont],
    font: &BitmapFont,
    outline: Option<OutlineSize>,
    chars: &AtlasChars,
) -> Result<(Vec<BitmapFont>, Vec<char>), String> {
    let wide_size = outline.map(|size| size.with_cell((font.cell_w * 2, font.cell_h)));
    let mut sets = BTreeSet::new();
    let mut read = Vec::new();
    let mut cut = Vec::new();
    for wide in wides {
        let set = wide.set.as_deref();
        if !sets.insert(set) {
            return Err(match set {
                Some(set) => format!("two wide fonts for the set {set:?}"),
                None => "two wide fonts for the unnamed set".to_owned(),
            });
        }
        let path = &wide.path;
        let wants = |c: char| chars.wants_wide(c, font, set);
        let (wide_font, wide_cut) = read_cells(path, wide_size, &wants, 2)?;
        cut.extend(wide_cut);
        check_wide(font, &wide_font).map_err(|e| format!("{}: {e}", path.display()))?;
        read.push(wide_font);
    }
    Ok((read, cut))
}

/// What [`run`]'s summary says of the wide glyphs: ` and 3 wide` for the
/// unnamed set alone, ` and wide sets ja 2, zh-Hans 3` with named ones,
/// nothing without a wide font.
fn wide_count(def: &FontAtlasDef, wides: &[WideFont]) -> String {
    let count = |set: Option<&str>| def.wide_set(set).map_or(0, BTreeMap::len);
    match wides {
        [] => String::new(),
        [WideFont { set: None, .. }] => format!(" and {} wide", def.wide.len()),
        _ => {
            let sets: Vec<String> = wides
                .iter()
                .map(|wide| {
                    let name = wide.set.as_deref().unwrap_or("unnamed");
                    format!("{name} {}", count(wide.set.as_deref()))
                })
                .collect();
            format!(" and wide sets {}", sets.join(", "))
        }
    }
}

pub(crate) mod outline;

#[cfg(test)]
mod outline_tests;

#[cfg(test)]
mod ink_tests;

#[cfg(test)]
mod bold_tests;

#[cfg(test)]
mod tests {
    use super::*;

    /// [`super::run`] on these options.
    fn run(
        rules: &FontAtlas,
        command: &str,
        fonts: &[PathBuf],
        wides: &[WideFont],
        out_dir: &Path,
        chars: &AtlasChars,
    ) -> Result<String, String> {
        super::run(&RunOptions {
            rules: rules.clone(),
            command: command.to_owned(),
            fonts: fonts.to_vec(),
            wides: wides.to_vec(),
            out_dir: out_dir.to_owned(),
            chars: chars.clone(),
            bold: None,
            outline: None,
        })
    }
    use crate::codec::decode_png;

    /// What a project requires: the fallback glyph and two letters.
    fn rules() -> FontAtlas {
        FontAtlas {
            required_glyphs: "?Ab".to_owned(),
            ..FontAtlas::default()
        }
    }

    /// A 4×4 font (descent 1): 'A' is a 2×2 box at the baseline's left,
    /// 'b' a single pixel with an x offset, one unencoded glyph.
    const TINY: &str = "STARTFONT 2.1\n\
        FONTBOUNDINGBOX 4 4 0 -1\n\
        CHARS 3\n\
        STARTCHAR A\nENCODING 65\nBBX 2 2 0 0\nBITMAP\nC0\n80\nENDCHAR\n\
        STARTCHAR b\nENCODING 98\nBBX 1 1 2 -1\nBITMAP\n80\nENDCHAR\n\
        STARTCHAR none\nENCODING -1\nBBX 1 1 0 0\nBITMAP\n80\nENDCHAR\n\
        ENDFONT\n";

    fn grid(font: &BitmapFont, c: char) -> Vec<String> {
        let px = &font.glyphs[&c];
        px.chunks(to_usize(i64::from(font.cell_w)))
            .map(|row| row.iter().map(|&on| if on { '#' } else { '.' }).collect())
            .collect()
    }

    #[test]
    fn parses_and_positions_glyphs() {
        let font = parse_bdf(TINY).unwrap();
        assert_eq!((font.cell_w, font.cell_h), (4, 4));
        assert_eq!(font.glyphs.keys().collect::<String>(), "Ab");
        assert_eq!(grid(&font, 'A'), ["....", "##..", "#...", "...."]);
        assert_eq!(grid(&font, 'b'), ["....", "....", "....", "..#."]);
    }

    #[test]
    fn font_x_offset_shifts_glyphs() {
        // The font box starts 1 px left of the origin, so a glyph at x = 0
        // lands in cell column 1.
        let bdf = "FONTBOUNDINGBOX 4 2 -1 0\n\
            STARTCHAR a\nENCODING 97\nBBX 1 1 0 0\nBITMAP\n80\nENDCHAR\n";
        let font = parse_bdf(bdf).unwrap();
        assert_eq!(grid(&font, 'a'), ["....", ".#.."]);
    }

    #[test]
    fn parse_errors() {
        assert!(
            parse_bdf("STARTCHAR A\n")
                .unwrap_err()
                .contains("before FONTBOUNDINGBOX")
        );
        assert_eq!(parse_bdf("").unwrap_err(), "no FONTBOUNDINGBOX");
        assert!(
            parse_bdf("FONTBOUNDINGBOX 0 4 0 0\n")
                .unwrap_err()
                .contains("bad FONTBOUNDINGBOX")
        );
        assert!(
            parse_bdf("FONTBOUNDINGBOX 4 4 0\n")
                .unwrap_err()
                .contains("expected 4 numbers, got 3")
        );
        assert!(
            parse_bdf("FONTBOUNDINGBOX 4 x 0 0\n")
                .unwrap_err()
                .starts_with("line 1: ")
        );
        let no_bbx = "FONTBOUNDINGBOX 4 4 0 0\nSTARTCHAR A\nBITMAP\n";
        assert!(
            parse_bdf(no_bbx)
                .unwrap_err()
                .contains("line 3: BITMAP before BBX")
        );
        let short = "FONTBOUNDINGBOX 4 4 0 0\nSTARTCHAR A\nBBX 1 2 0 0\nBITMAP\n80\n";
        assert!(parse_bdf(short).unwrap_err().contains("bitmap ends early"));
        let bad = "FONTBOUNDINGBOX 4 4 0 0\nSTARTCHAR A\nBBX 1 1 0 0\nBITMAP\nzz\n";
        assert!(parse_bdf(bad).unwrap_err().contains("bad bitmap row"));
    }

    #[test]
    fn atlas_layout_and_pixels() {
        let atlas = build_atlas(&parse_bdf(TINY).unwrap(), &AtlasChars::default());
        assert_eq!(atlas.def.columns, COLUMNS);
        assert_eq!(atlas.def.glyphs, [('A', 0), ('b', 1)].into());
        assert_eq!((atlas.image.width, atlas.image.height), (COLUMNS * 4, 4));
        let lit = |x: u32, y: u32| {
            atlas.image.rgba[to_usize(i64::from((y * atlas.image.width + x) * 4 + 3))] == 255
        };
        assert!(lit(0, 1) && lit(1, 1) && lit(0, 2));
        assert!(!lit(1, 2) && !lit(0, 0));
        assert!(lit(4 + 2, 3));
        let lit_count = atlas
            .image
            .rgba
            .chunks(4)
            .filter(|p| p == &[255; 4])
            .count();
        assert_eq!(lit_count, 4);
        assert!(
            atlas
                .image
                .rgba
                .chunks(4)
                .all(|p| p == [255; 4] || p == [0; 4])
        );
    }

    #[test]
    fn ron_round_trips_with_header() {
        let def = build_atlas(&parse_bdf(TINY).unwrap(), &AtlasChars::default()).def;
        let text = atlas_ron(&def, "tiny.bdf", "shuyi", None).unwrap();
        assert!(text.starts_with(
            "// Generated by `shuyi font-atlas` from tiny.bdf. Do not edit.\n\
             // Maps each glyph to its cell in atlas.png.\n("
        ));
        assert!(!text.contains("\r\n"), "LF only");
        assert_eq!(ron::from_str::<FontAtlasDef>(&text).unwrap(), def);
        let text = atlas_ron(&def, "a + b", "tools", Some("fonts/README.md")).unwrap();
        assert!(text.starts_with(
            "// Generated by `tools font-atlas` from a + b. Do not edit;\n\
             // see fonts/README.md. Maps each glyph to its cell in atlas.png.\n("
        ));
        assert_eq!(ron::from_str::<FontAtlasDef>(&text).unwrap(), def);
    }

    #[test]
    fn run_rejects_fonts_missing_required_glyphs() {
        let dir = std::env::temp_dir().join(format!("shuyi-font-atlas-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let bdf = dir.join("tiny.bdf");
        fs::write(&bdf, TINY).unwrap();
        let run = |fonts: &[PathBuf], out: &Path| {
            run(&rules(), "shuyi", fonts, &[], out, &AtlasChars::default())
        };
        let err = run(std::slice::from_ref(&bdf), &dir.join("out")).unwrap_err();
        assert!(err.contains("missing required glyphs"), "{err}");
        assert!(!dir.join("out").exists());
        assert!(
            run(&[dir.join("missing.bdf")], &dir)
                .unwrap_err()
                .starts_with("reading ")
        );
        // An extra font that can't be read or doesn't fit is named.
        let err = run(&[bdf.clone(), dir.join("missing.bdf")], &dir).unwrap_err();
        assert!(err.starts_with("reading ") && err.contains("missing.bdf"));
        let err = run(&[bdf.clone(), bdf], &dir).unwrap_err();
        assert!(err.contains("tiny.bdf: U+0041 is already in the font"));
        assert_eq!(run(&[], &dir).unwrap_err(), "no font given");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn run_writes_the_atlas_its_one_bit_copy_and_the_ron() {
        let dir = std::env::temp_dir().join(format!("shuyi-font-run-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let bdf = dir.join("tiny.bdf");
        let question = "STARTCHAR q\nENCODING 63\nBBX 1 1 0 0\nBITMAP\n80\nENDCHAR\n";
        fs::write(&bdf, TINY.replace("ENDFONT", question)).unwrap();
        let out = dir.join("out");
        let said = run(
            &rules(),
            "shuyi",
            std::slice::from_ref(&bdf),
            &[],
            &out,
            &AtlasChars::default(),
        )
        .unwrap();
        assert_eq!(
            said,
            format!("font-atlas: 3 glyphs, 128×4 px → {}", out.display())
        );
        let (w, h, _) = decode_png(&fs::read(out.join("atlas.png")).unwrap()).unwrap();
        assert_eq!((w, h), (128, 4));
        let ron = fs::read_to_string(out.join("atlas.ron")).unwrap();
        assert!(ron.starts_with("// Generated by `shuyi font-atlas` from tiny.bdf."));
        assert_eq!(fs::read(out.join(ONE_BIT_FILE)).unwrap().len(), 3 * 4);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn extra_fonts_add_glyphs_and_never_replace_one() {
        let extra = |body: &str| parse_bdf(&format!("FONTBOUNDINGBOX 4 4 0 -1\n{body}")).unwrap();
        let mut font = parse_bdf(TINY).unwrap();
        let c = "STARTCHAR c\nENCODING 99\nBBX 1 1 0 0\nBITMAP\n80\nENDCHAR\n";
        font.add(extra(c)).unwrap();
        assert_eq!(font.glyphs.keys().collect::<String>(), "Abc");
        assert_eq!(grid(&font, 'c'), ["....", "....", "#...", "...."]);
        assert_eq!(grid(&font, 'A'), ["....", "##..", "#...", "...."]);
        // The same glyph again, or another cell size: refused.
        assert_eq!(
            font.add(extra(c)).unwrap_err(),
            "U+0063 is already in the font"
        );
        let wide = parse_bdf("FONTBOUNDINGBOX 5 4 0 -1\n").unwrap();
        assert_eq!(font.add(wide).unwrap_err(), "cell size 5×4, expected 4×4");
        let tall = parse_bdf("FONTBOUNDINGBOX 4 5 0 -1\n").unwrap();
        assert_eq!(font.add(tall).unwrap_err(), "cell size 4×5, expected 4×4");
    }

    /// `TINY` with `?`, and `Ж`, `ł` and a combining acute (U+0301), none
    /// of them in the ranges.
    fn wider() -> String {
        let glyph = |name: &str, code: u32| {
            format!("STARTCHAR {name}\nENCODING {code}\nBBX 1 1 0 0\nBITMAP\n80\nENDCHAR\n")
        };
        let extra = [
            ("q", 63),
            ("zhe", 0x416),
            ("lstroke", 0x142),
            ("acute", 0x301),
        ]
        .map(|(name, code)| glyph(name, code))
        .concat();
        TINY.replace("ENDFONT", &extra)
    }

    /// English screen text `menu.title` written `text`.
    fn text(text: &str) -> Lang {
        let english = [("menu.title".to_owned(), text.to_owned())];
        Lang::new(english.into(), BTreeMap::new())
    }

    #[test]
    fn the_atlas_keeps_the_ranges_the_text_and_the_required_glyphs() {
        let chars = AtlasChars::of_lang(&text("Жar\u{301}\n"), "Ł");
        let used: String = chars.used().iter().collect();
        assert_eq!(used, "arЖ", "no control character or combining mark");
        for c in ['A', 'é', '♣', 'Ж', 'Ł'] {
            assert!(chars.wants(c), "{c:?}");
        }
        for c in ['ł', '\u{301}', '\n', '\u{7}'] {
            assert!(!chars.wants(c), "{c:?}");
        }
        // The ranges alone, as before.
        let ranges = AtlasChars::default();
        assert!(ranges.used().is_empty());
        assert!(ranges.wants('A') && ranges.wants('é') && !ranges.wants('Ж'));
        assert!(!AtlasChars::of_lang(&Lang::default(), "\u{301}").wants('\u{301}'));
    }

    #[test]
    fn the_atlas_has_the_texts_glyphs_in_code_point_order() {
        let font = parse_bdf(&wider()).unwrap();
        let plain = build_atlas(&font, &AtlasChars::default());
        assert_eq!(plain.def.drawn().collect::<String>(), "?Ab");
        let chars = AtlasChars::of_lang(&text("Ж ł e\u{301}"), "");
        let atlas = build_atlas(&font, &chars);
        assert_eq!(atlas.def.drawn().collect::<String>(), "?AbłЖ");
        // The ranges' glyphs keep their cells; the text's come after.
        assert_eq!(atlas.def.glyphs[&'b'], plain.def.glyphs[&'b']);
        assert_eq!(atlas.def.glyphs[&'Ж'], 4);
    }

    #[test]
    fn run_keeps_the_texts_characters_and_names_those_the_fonts_lack() {
        let dir = std::env::temp_dir().join(format!("shuyi-font-text-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let bdf = dir.join("wider.bdf");
        fs::write(&bdf, wider()).unwrap();
        let out = dir.join("out");
        let chars = AtlasChars::of_lang(&text("ЖłЖЯ∑b\u{301}"), "");
        let said = run(
            &rules(),
            "shuyi",
            std::slice::from_ref(&bdf),
            &[],
            &out,
            &chars,
        )
        .unwrap();
        assert_eq!(
            said,
            format!(
                "font-atlas: 5 glyphs, 128×4 px → {}\nfont-atlas: the fonts lack 2 character(s) \
                 the text uses: 'Я' (U+042F), '∑' (U+2211)",
                out.display()
            )
        );
        let ron = fs::read_to_string(out.join("atlas.ron")).unwrap();
        let def: FontAtlasDef = ron::from_str(&ron).unwrap();
        assert_eq!(def.drawn().collect::<String>(), "?AbłЖ");
        // A text of every character but the few the summary lists.
        let many: String = ('\u{4e00}'..'\u{4e19}').collect();
        let chars = AtlasChars::of_lang(&text(&many), "");
        let said = run(
            &rules(),
            "shuyi",
            std::slice::from_ref(&bdf),
            &[],
            &out,
            &chars,
        )
        .unwrap();
        assert!(said.contains("lack 25 character(s)"), "{said}");
        let last = format!("{}, and 5 more", describe('\u{4e13}'));
        assert!(said.ends_with(&last), "{said}");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_templates_atlas_is_what_font_atlas_makes_of_its_bdf() {
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../templates/shuyi-default/base");
        let shuyi_ron = fs::read_to_string(base.join("shuyi.ron")).unwrap();
        let config = crate::project::Config::parse(&shuyi_ron).unwrap();
        let rules = config.font_atlas.unwrap();
        assert_eq!(rules.required_glyphs, shuyi_ui::basic::BASIC_GLYPHS);
        let font = read_font(&base.join("files-src/ter-u16n.bdf")).unwrap();
        // A new game's text uses nothing outside the ranges: the atlas is
        // the ranges' alone.
        let atlas = build_atlas(&font, &AtlasChars::default());
        let committed = base.join("crates/game/files/font");
        let png = fs::read(committed.join("atlas.png")).unwrap();
        let (width, height, rgba) = decode_png(&png).unwrap();
        assert_eq!((width, height), (atlas.image.width, atlas.image.height));
        assert!(
            rgba == atlas.image.rgba,
            "the template's atlas.png is stale"
        );
        let command = config.command.as_deref().unwrap_or("shuyi");
        let ron = atlas_ron(&atlas.def, "ter-u16n.bdf", command, rules.readme.as_deref()).unwrap();
        let written = fs::read_to_string(committed.join("atlas.ron")).unwrap();
        assert_eq!(
            written.replace("\r\n", "\n"),
            ron,
            "the template's atlas.ron is stale"
        );
        let found = atlas.def.problems(&rules.required_glyphs);
        assert!(found.is_empty(), "{found:?}");
    }

    proptest::proptest! {
        /// Every character of the text is used, unless it is a control
        /// character or a combining mark.
        #[test]
        fn every_character_of_the_text_is_used_but_controls_and_marks(
            texts in proptest::collection::vec("\\PC{0,8}|[a\\n\u{301}é\u{7}]{0,4}", 1..4),
        ) {
            let english: BTreeMap<String, String> = texts
                .iter()
                .enumerate()
                .map(|(i, text)| (format!("k.{i}"), text.clone()))
                .collect();
            let chars = AtlasChars::of_lang(&Lang::new(english, BTreeMap::new()), "");
            for c in texts.iter().flat_map(|t| t.chars()) {
                let kept = !c.is_control() && !is_combining_mark(c);
                proptest::prop_assert_eq!(chars.used().contains(&c), kept, "{:?}", c);
            }
        }
    }

    /// A wide fixture font of ours: `口`, `田`, `日` and `一`, 16 × 16.
    fn wide_fixture(jis: bool) -> BitmapFont {
        let name = if jis {
            "wide-16-jis.bdf"
        } else {
            "wide-16.bdf"
        };
        read_font(&fixtures().join(name)).unwrap()
    }

    /// The unnamed wide font at `path`.
    fn unnamed(path: &Path) -> WideFont {
        WideFont::new(None, path.to_owned())
    }

    /// The fixture fonts' folder.
    fn fixtures() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/fonts")
    }

    /// `TINY` made 8 × 16, as narrow as the wide fixture is wide.
    fn narrow_8_by_16() -> BitmapFont {
        parse_bdf(&TINY.replace("FONTBOUNDINGBOX 4 4 0 -1", "FONTBOUNDINGBOX 8 16 0 -2")).unwrap()
    }

    #[test]
    fn a_bitmap_font_starts_with_its_cell_and_no_glyph() {
        let font = BitmapFont::new(8, 16);
        assert_eq!((font.cell_w, font.cell_h), (8, 16));
        assert!(font.glyphs.is_empty());
    }

    #[test]
    fn a_wide_font_is_its_set_and_its_file() {
        let named = WideFont::new(Some("ja".to_owned()), PathBuf::from("wide.bdf"));
        assert_eq!(named.set.as_deref(), Some("ja"));
        assert_eq!(named.path, Path::new("wide.bdf"));
        assert_eq!(named, WideFont::parse("ja=wide.bdf"));
        assert_eq!(
            WideFont::new(None, "wide.bdf".into()),
            WideFont::parse("wide.bdf")
        );
    }

    #[test]
    fn a_jis_font_is_read_as_unicode() {
        let (unicode, jis) = (wide_fixture(false), wide_fixture(true));
        assert_eq!(unicode.glyphs.keys().collect::<String>(), "一口日田");
        assert_eq!(jis, unicode);
        assert_eq!((jis.cell_w, jis.cell_h), (16, 16));
        assert_eq!(jis_char(0x2422), Some('あ'));
        assert_eq!(jis_char(0x3021), Some('亜'));
        for none in [0x2020, 0x7f21, 0x0024_2121, -1, 0x2e21] {
            assert_eq!(jis_char(none), None, "{none:#x}");
        }
        assert_eq!(Encoding::of_registry("\"jisx0208.1983\""), Encoding::Jis);
        assert_eq!(Encoding::of_registry("\"ISO10646\""), Encoding::Unicode);
    }

    #[test]
    fn the_wide_glyphs_are_the_texts_the_narrow_font_lacks_and_the_projects() {
        let narrow = narrow_8_by_16();
        let wide = wide_fixture(false);
        // The text uses 田, 日 and A (the narrow font has A); the project
        // names 一. 口 is neither.
        let chars = AtlasChars::of_lang(&text("田日A"), "").with_wide("一");
        let atlas = build_wide_atlas(&narrow, Some(&wide), &chars);
        assert_eq!(atlas.def.glyphs.keys().collect::<String>(), "Ab");
        assert_eq!(atlas.def.wide.keys().collect::<String>(), "一日田");
        // After the narrow glyphs, two cells each.
        assert_eq!(atlas.def.wide[&'一'], 2);
        assert_eq!(atlas.def.wide[&'日'], 4);
        assert_eq!(atlas.def.problems(""), Vec::<String>::new());
        assert_eq!(
            atlas
                .def
                .image_problems(atlas.image.width, atlas.image.height),
            Vec::<String>::new()
        );
        // The pixels of 一 (its bar on rows 7 and 8), over its two cells.
        let lit = |x: u32, y: u32| {
            atlas.image.rgba[to_usize(i64::from((y * atlas.image.width + x) * 4 + 3))]
        };
        let rect = atlas.def.wide_rect('一').unwrap();
        assert_eq!((rect.x, rect.w), (16, 16));
        assert!((rect.x + 1..rect.x + 15).all(|x| lit(x, 7) == 255 && lit(x, 8) == 255));
        assert!((rect.x..rect.x + 16).all(|x| lit(x, 6) == 0));
        // Without the wide font, none; and none the narrow font has.
        let plain = build_atlas(&narrow, &chars);
        assert!(plain.def.wide.is_empty());
        let both = AtlasChars::of_lang(&text("田"), "").with_wide("A");
        let atlas = build_wide_atlas(&narrow, Some(&wide), &both);
        assert_eq!(atlas.def.wide.keys().collect::<String>(), "田");
        assert!(atlas.def.glyphs.contains_key(&'A'));
    }

    #[test]
    fn a_wide_glyph_never_starts_in_a_rows_last_cell() {
        // 31 narrow glyphs leave the first row's last cell free: the wide
        // glyph starts the next row.
        let glyph = |c: char| {
            let code = u32::from(c);
            format!("STARTCHAR {c}\nENCODING {code}\nBBX 1 1 0 0\nBITMAP\n80\nENDCHAR\n")
        };
        let narrow: String = ('!'..'@').map(glyph).collect();
        let narrow = parse_bdf(&format!("FONTBOUNDINGBOX 8 16 0 -2\n{narrow}")).unwrap();
        assert_eq!(narrow.glyphs.len(), 31);
        let chars = AtlasChars::default().with_wide("一口");
        let atlas = build_wide_atlas(&narrow, Some(&wide_fixture(false)), &chars);
        assert_eq!(atlas.def.wide[&'一'], COLUMNS);
        assert_eq!(atlas.def.wide[&'口'], COLUMNS + 2);
        assert_eq!(atlas.def.problems(""), Vec::<String>::new());
        // The one-bit copy holds every cell up to the last wide glyph's
        // right half, each half an ordinary cell.
        let bits = one_bit(&atlas.def, &atlas.image).unwrap();
        assert_eq!(bits.len(), to_usize(i64::from(COLUMNS + 4) * 16));
        let right_half_of_one = to_usize(i64::from(COLUMNS + 1) * 16);
        assert_eq!(bits[right_half_of_one + 7], 0b1111_1110);
    }

    #[test]
    fn run_writes_the_wide_glyphs_and_refuses_a_wide_font_of_another_size() {
        let dir = std::env::temp_dir().join(format!("shuyi-font-wide-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let bdf = dir.join("narrow.bdf");
        let question = "STARTCHAR q\nENCODING 63\nBBX 1 1 0 0\nBITMAP\n80\nENDCHAR\n";
        let narrow = TINY
            .replace("FONTBOUNDINGBOX 4 4 0 -1", "FONTBOUNDINGBOX 8 16 0 -2")
            .replace("ENDFONT", question);
        fs::write(&bdf, narrow).unwrap();
        let out = dir.join("out");
        let wide = fixtures().join("wide-16-jis.bdf");
        let chars = AtlasChars::of_lang(&text("日本"), "");
        let fonts = std::slice::from_ref(&bdf);
        let said = run(&rules(), "shuyi", fonts, &[unnamed(&wide)], &out, &chars).unwrap();
        assert_eq!(
            said,
            format!(
                "font-atlas: 3 glyphs and 1 wide, 256×16 px → {}\nfont-atlas: the fonts lack \
                 1 character(s) the text uses: '本' (U+672C)",
                out.display()
            )
        );
        let ron = fs::read_to_string(out.join("atlas.ron")).unwrap();
        assert!(
            ron.starts_with(
                "// Generated by `shuyi font-atlas` from narrow.bdf + wide-16-jis.bdf."
            )
        );
        let def: FontAtlasDef = ron::from_str(&ron).unwrap();
        assert_eq!(def.wide, [('日', 3)].into());
        assert_eq!(fs::read(out.join(ONE_BIT_FILE)).unwrap().len(), 5 * 16);
        // Without wide glyphs, `atlas.ron` has no `wide` at all.
        let plain = build_atlas(&narrow_8_by_16(), &AtlasChars::default()).def;
        let text = atlas_ron(&plain, "a", "shuyi", None).unwrap();
        assert!(!text.contains("wide"), "{text}");
        assert_eq!(ron::from_str::<FontAtlasDef>(&text).unwrap(), plain);
        // A wide font not twice as wide is refused.
        let err = run(&rules(), "shuyi", fonts, &[unnamed(&bdf)], &out, &chars).unwrap_err();
        assert!(
            err.ends_with("a wide font's cells are twice as wide as the font's: 16×16, not 8×16"),
            "{err}"
        );
        fs::remove_dir_all(&dir).unwrap();
    }

    /// English's `menu.title`, and a pack per `(code, lang.ron's extra
    /// fields, its text)`.
    fn packs(list: &[(&str, &str, &str)]) -> Lang {
        use shuyi_assets::lang::{LangCode, PackRules, pack_from_sources};
        let english: BTreeMap<String, String> =
            [("menu.title".to_owned(), "Start".to_owned())].into();
        let rules = PackRules::new(
            |_, _| None,
            &shuyi_assets::dialogue::NoTokens,
            shuyi_assets::dialogue::DialogueLimits::new(40, 3).with_max_text(200),
            &shuyi_assets::font::CellWidths::NARROW,
        );
        let packs = list
            .iter()
            .map(|&(code, extra, text)| {
                let info = format!(r#"(name: "{code}", made_by: Machine{extra})"#);
                let ui = format!(r#"[(key: "menu.title", source: "Start", text: "{text}")]"#);
                let pack =
                    pack_from_sources(("lang.ron", &info), ("ui.ron", &ui), &english, &rules);
                (LangCode::new(code).unwrap(), pack.unwrap())
            })
            .collect();
        Lang::new(english, packs)
    }

    #[test]
    fn a_wide_font_names_its_set_before_an_equals_sign() {
        let parsed = |arg: &str| {
            let wide = WideFont::parse(arg);
            (wide.set, wide.path)
        };
        let path = |p: &str| PathBuf::from(p);
        assert_eq!(
            parsed("ja=fonts/ja.bdf"),
            (Some("ja".to_owned()), path("fonts/ja.bdf"))
        );
        assert_eq!(
            parsed("zh-Hans=zh.bdf"),
            (Some("zh-Hans".to_owned()), path("zh.bdf"))
        );
        assert_eq!(parsed("fonts/ja.bdf"), (None, path("fonts/ja.bdf")));
        // An `=` in a folder's name, or with no set before it, is a path's.
        assert_eq!(parsed("a=b/c.bdf"), (Some("a".to_owned()), path("b/c.bdf")));
        assert_eq!(parsed("fonts/a=b.bdf"), (None, path("fonts/a=b.bdf")));
        assert_eq!(parsed("fonts\\a=b.bdf"), (None, path("fonts\\a=b.bdf")));
        assert_eq!(parsed("=b.bdf"), (None, path("=b.bdf")));
    }

    #[test]
    fn each_set_keeps_the_characters_of_the_languages_that_draw_from_it() {
        let narrow = narrow_8_by_16();
        let (ja, zh) = (
            read_font(&fixtures().join("wide-16-ja.bdf")).unwrap(),
            read_font(&fixtures().join("wide-16-zh.bdf")).unwrap(),
        );
        let lang = packs(&[
            ("ja", r#", wide_font: Some("ja")"#, "直日"),
            ("ko", "", "田"),
            (
                "zh-Hans",
                r#", wide_font: Some("zh-Hans"), wide_punctuation: true"#,
                "“直简”…",
            ),
        ]);
        let chars = AtlasChars::of_lang(&lang, "").with_wide_set(Some("ja"), "一");
        // Wide punctuation goes in the set of the language that has it
        // wide, even where the narrow font has it too.
        let mut with_ellipsis = narrow.clone();
        with_ellipsis.glyphs.insert('…', Vec::new());
        assert!(chars.wants_wide('…', &with_ellipsis, Some("zh-Hans")));
        assert!(!chars.wants_wide('…', &with_ellipsis, Some("ja")));
        assert!(!chars.wants_wide('…', &with_ellipsis, None));
        assert!(chars.wants_wide('一', &narrow, Some("ja")));
        assert!(!chars.wants_wide('一', &narrow, Some("zh-Hans")));
        let wides = [
            (Some("ja"), &ja),
            (Some("zh-Hans"), &zh),
            (None, &wide_fixture(false)),
        ];
        let atlas = build_atlas_with_sets(&narrow, &wides, &chars);
        let def = &atlas.def;
        let keys = |set: Option<&str>| def.wide_set(set).unwrap().keys().collect::<String>();
        // The ja font has no 一: the set keeps what it has.
        assert_eq!(keys(Some("ja")), "日直");
        assert_eq!(keys(Some("zh-Hans")), "“”…直简");
        // The unnamed set keeps the text of the languages that name none.
        assert_eq!(keys(None), "田");
        // One after another, in the order given, after the narrow glyphs.
        assert_eq!(def.glyphs.keys().collect::<String>(), "Ab");
        assert_eq!(
            (
                def.wide_cell(Some("ja"), '日'),
                def.wide_cell(Some("ja"), '直')
            ),
            (Some(2), Some(4))
        );
        assert_eq!(def.wide_cell(Some("zh-Hans"), '直'), Some(12));
        assert_eq!(def.wide_cell(None, '田'), Some(16));
        assert_eq!(def.problems(""), Vec::<String>::new());
        assert_eq!(
            def.image_problems(atlas.image.width, atlas.image.height),
            Vec::<String>::new()
        );
        // Every wide character is drawn from its language's set; only the
        // narrow letters the tiny narrow font lacks are left.
        let undrawn = shuyi_assets::font::undrawn(def, &lang);
        for c in "日直简“”…田".chars() {
            let said = describe(c);
            assert!(
                undrawn.iter().all(|e| !e.message.starts_with(&said)),
                "{undrawn:?}"
            );
        }
        // `atlas.ron` keeps the sets, and reads back the same.
        let ron = atlas_ron(def, "a", "shuyi", None).unwrap();
        assert!(ron.contains("wide_sets"), "{ron}");
        assert_eq!(ron::from_str::<FontAtlasDef>(&ron).unwrap(), *def);
        let bits = one_bit(def, &atlas.image).unwrap();
        assert_eq!(bits.len(), to_usize(i64::from(18 * 16)));
    }

    #[test]
    fn the_source_keeps_its_characters_in_the_set_it_names() {
        use shuyi_assets::lang::{LangCode, SourceLang};
        let source = SourceLang::new(LangCode::new("zh-Hans").unwrap(), "中文")
            .with_wide_font("zh-Hans")
            .with_wide_punctuation(true);
        let ui: BTreeMap<String, String> = [("menu.title".to_owned(), "“直简”".to_owned())].into();
        let lang = Lang::new(ui.clone(), BTreeMap::new()).with_source_lang(source);
        let chars = AtlasChars::of_lang(&lang, "");
        let mut narrow = narrow_8_by_16();
        narrow.glyphs.insert('“', Vec::new());
        // Its characters and its wide punctuation go in its set, and no other.
        for c in "直简“".chars() {
            assert!(chars.wants_wide(c, &narrow, Some("zh-Hans")), "{c}");
            assert!(!chars.wants_wide(c, &narrow, None), "{c}");
        }
        // Without the fields, the unnamed set keeps them, the quotes narrow.
        let plain = Lang::new(ui, BTreeMap::new());
        let chars = AtlasChars::of_lang(&plain, "");
        assert!(chars.wants_wide('直', &narrow, None));
        assert!(!chars.wants_wide('“', &narrow, None));
        assert!(!chars.wants_wide('直', &narrow, Some("zh-Hans")));
    }

    #[test]
    fn run_writes_named_sets_and_refuses_two_fonts_for_one() {
        let dir = std::env::temp_dir().join(format!("shuyi-font-sets-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let bdf = dir.join("narrow.bdf");
        let question = "STARTCHAR q\nENCODING 63\nBBX 1 1 0 0\nBITMAP\n80\nENDCHAR\n";
        let narrow = TINY
            .replace("FONTBOUNDINGBOX 4 4 0 -1", "FONTBOUNDINGBOX 8 16 0 -2")
            .replace("ENDFONT", question);
        fs::write(&bdf, narrow).unwrap();
        let out = dir.join("out");
        let set =
            |set: &str, file: &str| WideFont::new(Some(set.to_owned()), fixtures().join(file));
        let lang = packs(&[
            ("ja", r#", wide_font: Some("ja")"#, "直"),
            ("zh-Hans", r#", wide_font: Some("zh-Hans")"#, "直简"),
        ]);
        let chars = AtlasChars::of_lang(&lang, "");
        let fonts = std::slice::from_ref(&bdf);
        let wides = [
            set("ja", "wide-16-ja.bdf"),
            set("zh-Hans", "wide-16-zh.bdf"),
        ];
        let said = run(&rules(), "shuyi", fonts, &wides, &out, &chars).unwrap();
        assert!(
            said.starts_with("font-atlas: 3 glyphs and wide sets ja 1, zh-Hans 2, 256×16 px"),
            "{said}"
        );
        let ron = fs::read_to_string(out.join("atlas.ron")).unwrap();
        assert!(
            ron.starts_with(
                "// Generated by `shuyi font-atlas` from narrow.bdf + wide-16-ja.bdf + \
                 wide-16-zh.bdf."
            ),
            "{ron}"
        );
        let def: FontAtlasDef = ron::from_str(&ron).unwrap();
        assert!(def.wide.is_empty());
        assert_eq!(def.wide_cell(Some("zh-Hans"), '简'), Some(7));
        // The unnamed set beside a named one is named so in the summary.
        let both = [
            set("ja", "wide-16-ja.bdf"),
            unnamed(&fixtures().join("wide-16.bdf")),
        ];
        let said = run(&rules(), "shuyi", fonts, &both, &out, &chars).unwrap();
        assert!(said.contains(" and wide sets ja 1, unnamed 0,"), "{said}");
        // One font a set.
        let twice = [set("ja", "wide-16-ja.bdf"), set("ja", "wide-16-zh.bdf")];
        let err = run(&rules(), "shuyi", fonts, &twice, &out, &chars).unwrap_err();
        assert_eq!(err, "two wide fonts for the set \"ja\"");
        let twice = [
            unnamed(&fixtures().join("wide-16.bdf")),
            unnamed(&fixtures().join("wide-16.bdf")),
        ];
        let err = run(&rules(), "shuyi", fonts, &twice, &out, &chars).unwrap_err();
        assert_eq!(err, "two wide fonts for the unnamed set");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_one_bit_atlas_packs_rows_left_pixel_highest() {
        let atlas = build_atlas(&parse_bdf(TINY).unwrap(), &AtlasChars::default());
        let bits = one_bit(&atlas.def, &atlas.image).unwrap();
        // 'A' (index 0) then 'b' (index 1), four rows each.
        assert_eq!(bits, [0, 0b1100_0000, 0b1000_0000, 0, 0, 0, 0, 0b0010_0000]);
        let mut wide = atlas.def;
        wide.cell_w = 9;
        assert_eq!(
            one_bit(&wide, &atlas.image).unwrap_err(),
            "the one-bit atlas holds cells up to 8 pixels wide, not 9"
        );
        let empty = FontAtlasDef::default();
        let found = one_bit(&empty, &Image::default()).unwrap();
        assert!(found.is_empty(), "{found:?}");
    }
}
