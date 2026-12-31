//! The tests' own proportional font, made in code: boxes on one 24 × 8
//! page, a kerning pair (`A` then `V`), a glyph with an offset (`j`), a
//! space and the fallback glyph `?`; and the page's pixels, each glyph's
//! rectangle solid ([`page_bits`]).
use crate::prelude::*;
use alloc::collections::BTreeMap;

use shuyi_assets::font::{Face, FontId, FontTable, Glyph, ProportionalFont};
use shuyi_assets::image::{ImageInfo, ImageRect, ImageTable};

/// The page's path in [`images`].
pub(crate) const PAGE: &str = "fonts/test_0.png";
/// The font's id in [`fonts`].
pub(crate) const ID: &str = "fonts/test";
/// The page's size.
pub(crate) const PAGE_SIZE: (u16, u16) = (24, 8);
/// Bytes a row of [`page_bits`].
pub(crate) const PAGE_STRIDE: usize = 3;

/// A glyph: its character, its rectangle's left edge and width on the
/// page (6 pixels high from the top, but `j`'s 5), its offset and its
/// advance.
type Spec = (char, u32, u32, (i16, i16), u16);

/// Each glyph.
const GLYPHS: [Spec; 6] = [
    ('A', 0, 4, (0, 0), 5),
    ('V', 4, 4, (0, 0), 5),
    ('B', 8, 4, (0, 0), 5),
    ('j', 12, 2, (1, 3), 4),
    ('?', 16, 4, (0, 0), 5),
    (' ', 0, 0, (0, 0), 2),
];

/// The font: lines 8 pixels apart, `A` then `V` kerned 1 pixel closer.
pub(crate) fn font() -> ProportionalFont {
    let mut font = ProportionalFont::new(8);
    font.baseline = 6;
    font.pages = vec!["test_0.png".into()];
    for (c, x, w, offset, advance) in GLYPHS {
        let h = match (c, w) {
            (_, 0) => 0,
            ('j', _) => 5,
            _ => 6,
        };
        let mut glyph = Glyph::new(0, ImageRect { x, y: 0, w, h }, advance);
        glyph.offset = offset;
        font.glyphs.insert(c, glyph);
    }
    font.kerning.insert(('A', 'V'), -1);
    font
}

/// The page's pixels as a one-bit picture, [`PAGE_STRIDE`] bytes a row, a
/// byte's highest bit its left pixel: each glyph's rectangle set, the
/// rest clear. Its mask is the same.
pub(crate) fn page_bits() -> Vec<u8> {
    let mut bits = vec![0; PAGE_STRIDE * usize::from(PAGE_SIZE.1)];
    let at = |v: u32| usize::try_from(v).unwrap_or(usize::MAX);
    for glyph in font().glyphs.values() {
        let r = glyph.rect;
        for y in at(r.y)..at(r.y + r.h) {
            for x in at(r.x)..at(r.x + r.w) {
                bits[y * PAGE_STRIDE + x / 8] |= 0x80 >> (x % 8);
            }
        }
    }
    bits
}

/// The image table with the page.
pub(crate) fn images() -> ImageTable {
    ImageTable::new(BTreeMap::from([(
        PAGE,
        ImageInfo::new(u32::from(PAGE_SIZE.0), u32::from(PAGE_SIZE.1)),
    )]))
}

/// The font table with the font as [`ID`], and the font's id.
pub(crate) fn fonts() -> (FontTable, FontId) {
    let mut table = FontTable::new();
    let id = table
        .insert(ID, font(), &images())
        .unwrap_or_else(|e| panic!("{e}"));
    (table, id)
}

/// The page of the font [`ACCENTS`].
pub(crate) const ACCENTS_PAGE: &str = "fonts/accents_0.png";
/// Its outline page, of [`fonts_falling_back`] with `outlined`.
pub(crate) const ACCENTS_OUTLINE: &str = "fonts/accents_0_outline.png";
/// The id of a font of `A`, `é` and `ñ`, taller than the test font: lines
/// 12 pixels apart, 9 above the baseline and 3 below (the test font's 6
/// and 2).
pub(crate) const ACCENTS: &str = "fonts/accents";
/// The id of a font of `é`, `ア` and `?`, 3 pixels above the baseline and 5
/// below.
pub(crate) const KANA: &str = "fonts/kana";

/// The font table with the font as [`ID`], and [`ACCENTS`] and [`KANA`],
/// the fonts it falls back to in that order: each glyph 3 pixels wide and 4
/// apart, its foot on the baseline, two of a font's beside each other
/// kerned 1 pixel closer. [`ACCENTS`] has an outline page if `outlined`.
pub(crate) fn fonts_falling_back(outlined: bool) -> (FontTable, FontId) {
    let size = ImageInfo::new(24, 12);
    let images = ImageTable::new(BTreeMap::from([
        (PAGE, size),
        (ACCENTS_PAGE, size),
        (ACCENTS_OUTLINE, size),
        ("fonts/kana_0.png", size),
    ]));
    let made = |page: &str, (above, below): (u16, u16), chars: [char; 3]| {
        let mut font = ProportionalFont::new(above + below);
        font.baseline = above;
        font.pages = vec![page.to_owned()];
        let h = u32::from(above) - 2;
        for (x, c) in [1, 6, 11].into_iter().zip(chars) {
            let mut glyph = Glyph::new(0, ImageRect { x, y: 1, w: 3, h }, 4);
            glyph.offset = (0, 2);
            font.glyphs.insert(c, glyph);
            font.kerning.extend(chars.map(|next| ((c, next), -1)));
        }
        font
    };
    let mut accents = made("accents_0.png", (9, 3), ['A', 'é', 'ñ']);
    if outlined {
        accents.outline_pages = vec!["accents_0_outline.png".into()];
    }
    let mut table = FontTable::new();
    let mut insert = |id, font| {
        table
            .insert(id, font, &images)
            .unwrap_or_else(|e| panic!("{e}"))
    };
    let id = insert(ID, font());
    let accents = insert(ACCENTS, accents);
    let kana = insert(KANA, made("kana_0.png", (3, 5), ['é', 'ア', '?']));
    table
        .set_fallbacks(id, &[accents, kana])
        .unwrap_or_else(|e| panic!("{e}"));
    (table, id)
}

/// The font's face, falling back to [`ACCENTS`], then [`KANA`].
pub(crate) fn face_falling_back() -> Face {
    let (table, id) = fonts_falling_back(false);
    table.get(id).cloned().unwrap_or_else(|| unreachable!())
}

/// The font's face.
pub(crate) fn face() -> Face {
    let (table, id) = fonts();
    table.get(id).cloned().unwrap_or_else(|| unreachable!())
}

/// The face without its fallback glyph `?`.
pub(crate) fn face_without_fallback() -> Face {
    let mut face = face();
    face.font.glyphs.remove(&'?');
    face
}
