//! The tests' own proportional font, made in code: boxes on one 24 × 8
//! page, a kerning pair (`A` then `V`), a glyph with an offset (`j`), a
//! space and the fallback glyph `?`.
use alloc::collections::BTreeMap;

use shuyi_assets::font::{Face, FontId, FontTable, Glyph, ProportionalFont};
use shuyi_assets::image::{Image, ImageId, ImageInfo, ImageRect, ImageTable};

/// The page's path in [`images`].
pub(crate) const PAGE: &str = "fonts/test_0.png";
/// The font's id in [`fonts`].
pub(crate) const ID: &str = "fonts/test";
/// The page's size.
const SIZE: (u32, u32) = (24, 8);

/// Each glyph: its character, its rectangle's left edge and width on the
/// page (6 pixels high from the top, but `j`'s 5), its offset and its
/// advance.
const GLYPHS: [(char, u32, u32, (i16, i16), u16); 6] = [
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

/// The image table with the page.
pub(crate) fn images() -> ImageTable {
    ImageTable::new(BTreeMap::from([(PAGE, ImageInfo::new(SIZE.0, SIZE.1))]))
}

/// The font table with the font as [`ID`], and the font's id.
pub(crate) fn fonts() -> (FontTable, FontId) {
    let mut table = FontTable::new();
    let id = table
        .insert(ID, font(), &images())
        .unwrap_or_else(|e| panic!("{e}"));
    (table, id)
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

/// The page's id in [`images`].
pub(crate) fn page() -> ImageId {
    images().id(PAGE).unwrap_or_else(|| unreachable!())
}

/// The page's pixels: each glyph's rectangle solid white, the rest clear.
pub(crate) fn page_image() -> Image {
    let font = font();
    let (width, height) = SIZE;
    let mut rgba = vec![0; (width * height * 4) as usize];
    for glyph in font.glyphs.values() {
        let r = glyph.rect;
        for y in r.y..r.y + r.h {
            for x in r.x..r.x + r.w {
                let at = ((y * width + x) * 4) as usize;
                rgba[at..at + 4].copy_from_slice(&[255; 4]);
            }
        }
    }
    Image {
        width,
        height,
        rgba,
    }
}
