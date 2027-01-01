//! The font table's tests: fonts found with their pages, a page the image
//! table lacks, and a cell font as a text font.
use super::*;
use crate::format::builtin_tests::{bundle, tiny_font_files};
use crate::image::{ImageInfo, ImageRect};

/// The tiny font's RON form and its two pages, without its `BMFont` form,
/// so the id `fonts/tiny` names one file.
fn tiny_bundle() -> &'static Bundle {
    let mut files = tiny_font_files();
    files.retain(|(path, _)| *path != "fonts/tiny.fnt");
    bundle(files)
}

/// An image table of the pictures at `paths`.
fn images(paths: &[&'static str]) -> ImageTable {
    ImageTable::new(paths.iter().map(|&p| (p, ImageInfo::new(16, 8))).collect())
}

#[test]
fn a_font_is_loaded_with_its_pages_from_the_image_table() {
    let images = images(&["fonts/tiny_0.png", "fonts/tiny_1.png"]);
    let table = FontTable::load(
        tiny_bundle(),
        &Formats::standard(),
        &images,
        &["fonts/tiny"],
    )
    .unwrap_or_else(|e| panic!("{e:?}"));
    let id = table.id("fonts/tiny").unwrap();
    assert_eq!(id.as_str(), "fonts/tiny");
    let face = table.get(id).unwrap();
    let pages: Vec<&str> = face.pages.iter().map(|p| p.path()).collect();
    assert_eq!(pages, ["fonts/tiny_0.png", "fonts/tiny_1.png"]);
    assert_eq!(face.font.line_height, 8);
    assert_eq!(table.id("fonts/other"), None);
    assert_eq!(FontTable::new().get(id), None);
}

#[test]
fn a_page_the_image_table_lacks_is_an_error_naming_it() {
    // Left out, as `ImageTable::load`'s `skip` list may leave it.
    let images = images(&["fonts/tiny_0.png"]);
    let errors = FontTable::load(
        tiny_bundle(),
        &Formats::standard(),
        &images,
        &["fonts/tiny"],
    )
    .unwrap_err();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0].file, "fonts/tiny");
    assert!(
        errors[0]
            .message
            .starts_with("its pages not in the image table: fonts/tiny_1.png ("),
        "{}",
        errors[0].message
    );
    // The same through `insert`.
    let font = Formats::standard()
        .load::<ProportionalFont>(tiny_bundle(), "fonts/tiny")
        .unwrap();
    let mut table = FontTable::new();
    let error = table.insert("fonts/tiny", font, &images).unwrap_err();
    assert_eq!(error, errors[0]);
    assert_eq!(table, FontTable::new());
}

#[test]
fn every_error_of_every_font_is_kept() {
    let images = images(&[]);
    let errors = FontTable::load(
        tiny_bundle(),
        &Formats::standard(),
        &images,
        &["fonts/tiny", "fonts/none"],
    )
    .unwrap_err();
    assert_eq!(errors.len(), 2, "{errors:?}");
    // Both of the tiny font's pages, in one error.
    assert!(
        errors[0]
            .message
            .contains(": fonts/tiny_0.png, fonts/tiny_1.png ("),
        "{}",
        errors[0].message
    );
    assert!(errors[1].file.contains("fonts/none"), "{:?}", errors[1]);
}

#[test]
fn a_cell_font_is_a_text_font_of_its_cells() {
    // Three cells a row: `A` in the second, `?` in the fourth (the next row).
    let glyphs = BTreeMap::from([(' ', 0), ('A', 1), ('?', 3)]);
    let atlas = FontAtlasDef::new(8, 16, glyphs, 3);
    let font = ProportionalFont::from_cells(&atlas, "atlas.png");
    assert_eq!(font.pages, ["atlas.png"]);
    assert_eq!((font.line_height, font.baseline), (16, 16));
    assert!(font.kerning.is_empty());
    let glyph = |c| *font.get(font.glyph(c).unwrap()).unwrap();
    let a = glyph('A');
    assert_eq!((a.page, a.offset, a.advance), (0, (0, 0), 8));
    assert_eq!(
        a.rect,
        ImageRect {
            x: 8,
            y: 0,
            w: 8,
            h: 16
        }
    );
    assert_eq!(
        glyph('?').rect,
        ImageRect {
            x: 0,
            y: 16,
            w: 8,
            h: 16
        }
    );
    assert_eq!(font.problems(" A?"), Vec::<String>::new());

    let images = images(&["fonts/atlas.png"]);
    let page = images.id("fonts/atlas.png").unwrap();
    let mut table = FontTable::new();
    let id = table.insert_cells("fonts/cells", &atlas, page);
    let face = table.get(id).unwrap();
    assert_eq!(face.pages, [page]);
    assert_eq!(face.font.glyphs, font.glyphs);
}

#[test]
fn each_pages_outline_page_is_found_beside_the_font() {
    let mut font = ProportionalFont::new(8);
    font.pages = vec!["o_0.png".into(), "o_1.png".into()];
    let images = images(&["fonts/o_0.png", "fonts/o_1.png", "fonts/o_0_outline.png"]);
    let mut table = FontTable::new();
    // Without outline pages: none a page.
    let id = table.insert("fonts/o", font.clone(), &images).unwrap();
    assert_eq!(table.get(id).unwrap().outlines, [None, None]);
    // With them: each found, and one the table lacks named with the pages.
    font.outline_pages = vec!["o_0_outline.png".into(), "o_1_outline.png".into()];
    let error = table.insert("fonts/o", font.clone(), &images).unwrap_err();
    assert!(
        error
            .message
            .starts_with("its pages not in the image table: fonts/o_1_outline.png ("),
        "{}",
        error.message
    );
    font.outline_pages.pop();
    // A list too short gives the pages past it none (`problems` names it).
    let id = table.insert("fonts/o", font, &images).unwrap();
    let outline = images.id("fonts/o_0_outline.png");
    assert_eq!(table.get(id).unwrap().outlines, [outline, None]);
    // A cell font has none.
    let atlas = FontAtlasDef::new(8, 16, BTreeMap::from([('A', 0)]), 1);
    let page = images.id("fonts/o_0.png").unwrap();
    let cells = table.insert_cells("fonts/cells", &atlas, page);
    assert_eq!(table.get(cells).unwrap().outlines, [None]);
}

/// A table of three cell fonts of one character each, `a`, `b` and `c`, on
/// one page, and their ids.
fn three() -> (FontTable, [FontId; 3]) {
    let images = images(&["fonts/o_0.png"]);
    let page = images.id("fonts/o_0.png").unwrap();
    let mut table = FontTable::new();
    let ids = [("fonts/a", 'a'), ("fonts/b", 'b'), ("fonts/c", 'c')].map(|(id, c)| {
        let atlas = FontAtlasDef::new(8, 16, BTreeMap::from([(c, 0)]), 1);
        table.insert_cells(id, &atlas, page)
    });
    (table, ids)
}

/// The characters of each fallback of `id`, in order.
fn fallbacks(table: &FontTable, id: FontId) -> Vec<Vec<char>> {
    let face = table.get(id).unwrap();
    let chars = |f: &Face| f.font.glyphs.keys().copied().collect();
    face.fallbacks().map(chars).collect()
}

/// Whether the first fallback of `of` is the table's own face of `id`, not
/// a copy.
fn shares(table: &FontTable, of: FontId, id: FontId) -> bool {
    Arc::ptr_eq(&table.faces[of.0].fallbacks[0].face, &table.faces[id.0])
}

#[test]
fn a_fonts_fallbacks_are_kept_in_order_and_shared() {
    let (mut table, [a, b, c]) = three();
    assert_eq!(table.get(a).unwrap().fallbacks().len(), 0);
    table.set_fallbacks(a, &[c, b]).unwrap();
    assert_eq!(fallbacks(&table, a), [['c'], ['b']]);
    assert_eq!(fallbacks(&table, b), Vec::<Vec<char>>::new());
    assert!(shares(&table, a, c));
    // Set again, the new list takes the old one's place.
    table.set_fallbacks(a, &[b]).unwrap();
    assert_eq!(fallbacks(&table, a), [['b']]);
    // A fallback given fallbacks of its own is still one font, not two.
    table.set_fallbacks(b, &[c]).unwrap();
    assert!(shares(&table, a, b));
    assert!(shares(&table, b, c));
    table.set_fallbacks(a, &[]).unwrap();
    assert_eq!(fallbacks(&table, a), Vec::<Vec<char>>::new());
}

#[test]
fn two_fonts_may_fall_back_to_each_other() {
    let (mut table, [a, b, _]) = three();
    table.set_fallbacks(a, &[b]).unwrap();
    table.set_fallbacks(b, &[a]).unwrap();
    assert_eq!(fallbacks(&table, a), [['b']]);
    assert_eq!(fallbacks(&table, b), [['a']]);
    // The order they were set in makes no other table.
    let (mut other, _) = three();
    other.set_fallbacks(b, &[a]).unwrap();
    other.set_fallbacks(a, &[b]).unwrap();
    assert_eq!(table, other);
}

#[test]
fn tables_with_other_fallbacks_are_not_equal() {
    let (mut table, [a, b, c]) = three();
    let mut other = table.clone();
    table.set_fallbacks(a, &[b]).unwrap();
    assert_ne!(table, other);
    // Setting one table's leaves its clone as it was.
    assert_eq!(fallbacks(&other, a), Vec::<Vec<char>>::new());
    other.set_fallbacks(a, &[c]).unwrap();
    assert_ne!(table, other);
    // The same id with another font, page or outline page behind it.
    let of = |face: Face| Fallback {
        id: b,
        face: Arc::new(face),
    };
    let same = || Face::clone(&table.faces[b.0]);
    assert_eq!(of(same()), of(same()));
    let mut face = same();
    face.font.line_height += 1;
    assert_ne!(of(face), of(same()));
    let mut face = same();
    face.pages.clear();
    assert_ne!(of(face), of(same()));
    let mut face = same();
    face.outlines.clear();
    assert_ne!(of(face), of(same()));
}

#[test]
fn a_fallback_the_table_lacks_or_the_font_itself_is_an_error() {
    let (mut table, [a, b, _]) = three();
    table.set_fallbacks(a, &[b]).unwrap();
    let before = table.clone();
    // An id of another table.
    let stranger = FontId("fonts/stranger");
    let error = table.set_fallbacks(a, &[a, b, stranger]).unwrap_err();
    assert_eq!(error.file, "fonts/a");
    assert_eq!(
        error.message,
        "it can't fall back so: fonts/a is the font itself, the font table has no fonts/stranger"
    );
    let error = table.set_fallbacks(stranger, &[b]).unwrap_err();
    assert_eq!(error.file, "fonts/stranger");
    assert_eq!(error.message, "the font table has no such font");
    assert_eq!(table, before);
}

#[test]
fn a_replaced_font_keeps_its_fallbacks_and_is_the_fallback_of_the_same_fonts() {
    let (mut table, [a, b, c]) = three();
    table.set_fallbacks(a, &[b]).unwrap();
    table.set_fallbacks(b, &[c]).unwrap();
    let atlas = FontAtlasDef::new(8, 16, BTreeMap::from([('d', 0)]), 1);
    let page = table.get(b).unwrap().pages[0];
    assert_eq!(table.insert_cells("fonts/b", &atlas, page), b);
    assert_eq!(fallbacks(&table, a), [['d']]);
    assert_eq!(fallbacks(&table, b), [['c']]);
    assert!(shares(&table, a, b));
}
