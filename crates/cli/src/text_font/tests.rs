//! The RON form's writer: one glyph a line, no offset, outline pages or
//! kerning written when there is none, and read back equal; and
//! `text-font` on the fixture TTF (ticket 3804), with its outline page
//! (ticket 4128).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use shuyi_assets::bundle::{Bundle, Layer};
use shuyi_assets::font::{Glyph, ProportionalFont};
use shuyi_assets::format::Formats;
use shuyi_assets::ron::parse_ron;

use super::{NO_RECT, PAGE_WIDTH, RunOptions, binary, font_ron, layout, run};
use crate::codec::decode_png;
use crate::font_atlas::outline::Raster;
use crate::font_atlas::outline::tests::{GLYPHS, fixture_ttf, trimmed};

/// A font in the RON form `font_ron` writes.
const WRITTEN: &str = "(
    line_height: 8,
    baseline: 7,
    pages: [\"a_0.png\", \"a_1.png\"],
    outline_pages: [\"a_0_outline.png\", \"a_1_outline.png\"],
    glyphs: {
        ' ': (page: 0, rect: (x: 0, y: 0, w: 0, h: 0), advance: 3),
        'A': (page: 0, rect: (x: 0, y: 0, w: 5, h: 7), advance: 6),
        'Ж': (page: 1, rect: (x: 0, y: 0, w: 7, h: 7), offset: (0, -1), advance: 8),
    },
    kerning: {
        ('A', ' '): -1,
    },
)
";

#[test]
fn a_font_is_written_one_glyph_a_line_and_reads_back_equal() {
    let font: ProportionalFont = parse_ron("a.ron", WRITTEN).unwrap();
    let text = font_ron(&font);
    assert_eq!(text, WRITTEN);
    assert!(!text.contains('\r'));
    assert_eq!(parse_ron::<ProportionalFont>("a.ron", &text), Ok(font));
}

#[test]
fn a_font_without_kerning_leaves_it_out() {
    let mut font = ProportionalFont::new(10);
    font.pages = vec!["b.png".to_owned()];
    let text = font_ron(&font);
    assert_eq!(
        text,
        "(\n    line_height: 10,\n    baseline: 10,\n    pages: [\"b.png\"],\n    glyphs: {},\n)\n"
    );
    assert_eq!(parse_ron::<ProportionalFont>("b.ron", &text), Ok(font));
}

/// A folder of its own for `name`, made empty, with the fixture TTF in it
/// as `fixture.ttf`.
fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("shuyi-text-font-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("fixture.ttf"), fixture_ttf()).unwrap();
    dir
}

/// `text-font fixture.ttf <dir>/out --px 8`, with `glyphs` and `smooth`.
fn options(dir: &Path, glyphs: &str, smooth: bool) -> RunOptions {
    RunOptions {
        command: "shuyi".to_owned(),
        font: dir.join("fixture.ttf"),
        out_dir: dir.join("out"),
        px: 8,
        smooth,
        glyphs: glyphs.to_owned(),
    }
}

/// Where the committed references are: this module's folder.
fn references() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src/text_font")
}

#[test]
fn text_font_on_the_fixture_writes_the_committed_references() {
    let dir = folder("references");
    let said = run(&options(&dir, "", false)).unwrap();
    let out = dir.join("out");
    assert_eq!(
        said,
        format!(
            "text-font: 6 glyphs, lines of 8 px, a page of 256×9 px and its outline page → {}",
            out.display()
        )
    );
    for file in ["fixture.ron", "fixture_0.png", "fixture_0_outline.png"] {
        let made = fs::read(out.join(file)).unwrap();
        let committed = references().join(file);
        if std::env::var_os("SHUYI_BLESS").is_some() {
            fs::write(&committed, &made).unwrap();
        }
        assert!(
            fs::read(&committed).is_ok_and(|kept| kept == made),
            "{} isn't what text-font writes: rewrite it with `SHUYI_BLESS=1 cargo test -p \
             shuyi-cli --lib text_font`",
            committed.display()
        );
    }
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_ron_loads_as_a_proportional_font_beside_its_page() {
    let dir = folder("loads");
    run(&options(&dir, "Ж", false)).unwrap();
    let out = dir.join("out");
    let files: BTreeMap<String, Vec<u8>> =
        ["fixture.ron", "fixture_0.png", "fixture_0_outline.png"]
            .into_iter()
            .map(|file| (format!("fonts/{file}"), fs::read(out.join(file)).unwrap()))
            .collect();
    let bundle = Bundle::new(vec![Layer::owned("base".to_owned(), files).unwrap()]);
    let font = Formats::standard()
        .load::<ProportionalFont>(&bundle, "fonts/fixture")
        .unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!((font.line_height, font.baseline), (8, 7));
    assert_eq!(font.pages, ["fixture_0.png"]);
    assert_eq!(font.outline_pages, ["fixture_0_outline.png"]);
    assert_eq!(font.glyphs.keys().collect::<String>(), " ,?ABWЖ");
    let comma = font.glyphs[&','];
    assert_eq!((comma.offset, comma.advance), ((1, 5), 4));
    assert_eq!((comma.rect.w, comma.rect.h), (2, 3));
    assert_eq!(font.glyphs[&'Ж'].advance, 8);
    assert!(font.kerning.is_empty());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn each_glyph_on_the_page_is_the_squares_it_was_drawn_with() {
    let dir = folder("pixels");
    run(&options(&dir, "", false)).unwrap();
    let out = dir.join("out");
    let ron = fs::read_to_string(out.join("fixture.ron")).unwrap();
    let font: ProportionalFont = parse_ron("fixture.ron", &ron).unwrap();
    let (w, h, rgba) = decode_png(&fs::read(out.join("fixture_0.png")).unwrap()).unwrap();
    assert_eq!((w, h), (256, 9));
    let pixel = |x: u32, y: u32| {
        let at = usize::try_from((y * w + x) * 4).unwrap();
        [rgba[at], rgba[at + 1], rgba[at + 2], rgba[at + 3]]
    };
    // White everywhere, opaque only where a square is.
    assert!(rgba.chunks(4).all(|p| p[..3] == [255, 255, 255]));
    assert!(rgba.chunks(4).all(|p| p[3] == 0 || p[3] == 255));
    for &(c, advance, rows) in GLYPHS.iter().filter(|g| g.0 != 'Ж') {
        let glyph = font.glyphs[&c];
        let (left, top, squares) = trimmed(rows);
        let offset = (i16::try_from(left).unwrap(), i16::try_from(top).unwrap());
        assert_eq!(glyph.offset, offset, "{c}");
        assert_eq!(glyph.advance, u16::try_from(advance).unwrap(), "{c}");
        let r = glyph.rect;
        let drawn: Vec<String> = (0..r.h)
            .map(|y| {
                (0..r.w)
                    .map(|x| {
                        if pixel(r.x + x, r.y + y)[3] == 255 {
                            '#'
                        } else {
                            '.'
                        }
                    })
                    .collect()
            })
            .collect();
        assert_eq!(drawn, squares, "{c}");
    }
    // In code-point order, two pixels apart from a pixel in, on the first
    // row.
    let xs: Vec<u32> = ",?ABW".chars().map(|c| font.glyphs[&c].rect.x).collect();
    assert_eq!(xs, [1, 5, 12, 19, 26]);
    assert!(",?ABW".chars().all(|c| font.glyphs[&c].rect.y == 1));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_outline_page_is_the_page_dilated_over_its_eight_neighbours() {
    let dir = folder("outline");
    run(&options(&dir, "Ж", false)).unwrap();
    let out = dir.join("out");
    let (w, h, page) = decode_png(&fs::read(out.join("fixture_0.png")).unwrap()).unwrap();
    let (ow, oh, outline) =
        decode_png(&fs::read(out.join("fixture_0_outline.png")).unwrap()).unwrap();
    assert_eq!((ow, oh), (w, h));
    let (w, h) = (i64::from(w), i64::from(h));
    let opaque = |x: i64, y: i64| {
        (0..w).contains(&x)
            && (0..h).contains(&y)
            && page[usize::try_from((y * w + x) * 4 + 3).unwrap()] == 255
    };
    for y in 0..h {
        for x in 0..w {
            let near = (-1..=1)
                .flat_map(|dy| (-1..=1).map(move |dx| (dx, dy)))
                .any(|(dx, dy)| (dx, dy) != (0, 0) && opaque(x + dx, y + dy));
            let at = usize::try_from((y * w + x) * 4).unwrap();
            let expected = [255, 255, 255, if near { 255 } else { 0 }];
            assert_eq!(outline[at..at + 4], expected, "({x}, {y})");
        }
    }
    // Something was outlined.
    assert!(outline.chunks(4).any(|p| p[3] == 255));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn smooth_keeps_the_coverage_and_says_so() {
    let dir = folder("smooth");
    let mut options = options(&dir, "", true);
    options.px = 4;
    run(&options).unwrap();
    let out = dir.join("out");
    let ron = fs::read_to_string(out.join("fixture.ron")).unwrap();
    assert!(ron.starts_with(
        "// Generated by `shuyi text-font --px 4 --smooth` from fixture.ttf. Do not edit.\n"
    ));
    let (_, _, rgba) = decode_png(&fs::read(out.join("fixture_0.png")).unwrap()).unwrap();
    assert!(rgba.chunks(4).any(|p| p[3] > 0 && p[3] < 255));
    // No outline page, and none named: the glyphs one pixel apart from
    // the corner, as before.
    assert!(!out.join("fixture_0_outline.png").exists());
    let font: ProportionalFont = parse_ron("fixture.ron", &ron).unwrap();
    assert_eq!(font.outline_pages, Vec::<String>::new());
    assert!(!ron.contains("outline_pages"));
    assert_eq!(font.glyphs[&','].rect.x, 0);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_font_lacking_a_character_of_glyphs_is_refused() {
    let dir = folder("lacks");
    let ttf = dir.join("fixture.ttf");
    assert_eq!(
        run(&options(&dir, "AЖzq", false)),
        Err(format!(
            "{}: the font lacks 2 character(s) of --glyphs: 'q' (U+0071), 'z' (U+007A)",
            ttf.display()
        ))
    );
    assert!(!dir.join("out").exists());
    let mut woff = options(&dir, "", false);
    woff.font = dir.join("fixture.woff");
    assert_eq!(
        run(&woff),
        Err(format!(
            "{}: text-font reads .ttf and .otf fonts, not this one",
            woff.font.display()
        ))
    );
    let mut missing = options(&dir, "", false);
    missing.font = dir.join("missing.otf");
    assert!(run(&missing).unwrap_err().starts_with("reading "));
    fs::write(dir.join("fake.ttf"), "not a font").unwrap();
    let mut fake = options(&dir, "", false);
    fake.font = dir.join("fake.ttf");
    assert!(
        run(&fake)
            .unwrap_err()
            .ends_with(": not a TrueType or OpenType font")
    );
    fs::remove_dir_all(&dir).unwrap();
}

/// `n` glyphs from `'a'` on, each `w × h` pixels.
fn rasters(n: u32, w: u32, h: u32) -> BTreeMap<char, Raster> {
    (0..n)
        .map(|i| {
            let c = char::from_u32(u32::from('a') + i).unwrap();
            let len = usize::try_from(w * h).unwrap();
            (
                c,
                Raster {
                    w,
                    h,
                    advance: w,
                    alpha: vec![255; len],
                    ..Raster::default()
                },
            )
        })
        .collect()
}

#[test]
fn a_row_starts_when_the_next_glyph_doesnt_fit() {
    // 50 + 1 + 50 + … : five fit in 256 (254 wide), the sixth starts a row
    // one pixel below the tallest of the first.
    let mut glyphs = rasters(6, 50, 4);
    glyphs.get_mut(&'b').unwrap().h = 9;
    let (rects, w, h) = layout(&glyphs, 0).unwrap();
    assert_eq!((w, h), (PAGE_WIDTH, 10 + 4));
    let at: Vec<(u32, u32)> = rects.values().map(|r| (r.x, r.y)).collect();
    assert_eq!(at, [(0, 0), (51, 0), (102, 0), (153, 0), (204, 0), (0, 10)]);
    // A glyph wider than 256 widens the page to itself.
    let (_, w, h) = layout(&rasters(2, 300, 4), 0).unwrap();
    assert_eq!((w, h), (300, 9));
    // No glyph with pixels: a page of one row.
    let (rects, w, h) = layout(&rasters(1, 0, 0), 0).unwrap();
    assert_eq!((w, h), (PAGE_WIDTH, 1));
    assert_eq!(rects[&'a'], NO_RECT);
}

#[test]
fn a_page_taller_than_max_side_is_refused() {
    // 41 rows of a 256-wide glyph 100 high: 41 × 101 − 1 = 4,140 pixels.
    let error = layout(&rasters(41, 256, 100), 0).unwrap_err();
    assert_eq!(
        error,
        "its glyphs need a page of 256×4140 pixels, and no side may be over 4096: draw it smaller \
         (--px) or keep fewer glyphs"
    );
    // 40 rows fit: 4,039.
    assert_eq!(layout(&rasters(40, 256, 100), 0).unwrap().2, 4039);
}

#[test]
fn with_a_margin_glyphs_are_two_apart_a_pixel_in_from_each_edge() {
    // 1 + 50 + 2 + 50 + … + 1: four fit in 256 (1 + 4 × 52 − 2 + 1 = 208),
    // and a fifth (260) doesn't; a row starts two below the tallest.
    let mut glyphs = rasters(5, 50, 4);
    glyphs.get_mut(&'b').unwrap().h = 9;
    let (rects, w, h) = layout(&glyphs, 1).unwrap();
    let at: Vec<(u32, u32)> = rects.values().map(|r| (r.x, r.y)).collect();
    assert_eq!(at, [(1, 1), (53, 1), (105, 1), (157, 1), (1, 12)]);
    assert_eq!((w, h), (PAGE_WIDTH, 12 + 4 + 1));
    // Each grown rectangle fits the page and meets no other.
    let mut font = ProportionalFont::new(8);
    font.pages = vec!["m_0.png".into()];
    font.outline_pages = vec!["m_0_outline.png".into()];
    for (&c, &rect) in &rects {
        font.glyphs.insert(c, Glyph::new(0, rect, 1));
    }
    assert_eq!(font.page_problems(0, w, h), Vec::<String>::new());
    // A glyph as wide as the page widens it by its margins.
    let (rects, w, _) = layout(&rasters(1, 256, 4), 1).unwrap();
    assert_eq!((w, rects[&'a'].x), (258, 1));
    // A glyph with no pixels is still nowhere.
    assert_eq!(layout(&rasters(1, 0, 0), 1).unwrap().0[&'a'], NO_RECT);
}

#[test]
fn only_glyphs_of_alpha_0_and_255_get_an_outline_page() {
    let mut glyphs = rasters(2, 2, 2);
    assert!(binary(&glyphs));
    glyphs.get_mut(&'b').unwrap().alpha[3] = 0;
    assert!(binary(&glyphs));
    glyphs.get_mut(&'a').unwrap().alpha[1] = 128;
    assert!(!binary(&glyphs));
}
