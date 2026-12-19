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
