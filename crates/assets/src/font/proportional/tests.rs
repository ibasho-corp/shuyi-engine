//! A proportional font's tests: its checks, one case each, and how layout
//! reads it (`glyph`, `get`, `kerning`), on the tiny fixture.
use proptest::prelude::*;

use super::*;
use crate::format::builtin_tests::{TINY_RON, bundle, tiny_font_files};

/// The tiny fixture, read alone.
fn tiny() -> ProportionalFont {
    parse_ron("tiny.ron", TINY_RON).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn layout_reads_the_font_by_glyph() {
    let font = tiny();
    let (a, v) = (font.glyph('A').unwrap(), font.glyph('V').unwrap());
    assert_eq!(font.kerning(a, v), -1);
    // No pair the other way, and none with a glyph the font lacks.
    assert_eq!(font.kerning(v, a), 0);
    assert_eq!(font.glyph('B'), None);
    let zhe = font.get(font.glyph('Ж').unwrap()).unwrap();
    assert_eq!((zhe.page, zhe.offset, zhe.advance), (1, (0, 1), 8));
    assert_eq!(
        zhe.rect,
        ImageRect {
            x: 0,
            y: 0,
            w: 7,
            h: 7
        }
    );
    // A font without the glyph gives none for it.
    assert_eq!(ProportionalFont::new(8).get(a), None);
}

#[test]
fn a_new_font_has_its_baseline_at_the_bottom_and_nothing_else() {
    let font = ProportionalFont::new(12);
    assert_eq!((font.line_height, font.baseline), (12, 12));
    assert!(font.pages.is_empty() && font.glyphs.is_empty() && font.kerning.is_empty());
    assert_eq!(font.problems(""), Vec::<String>::new());
}

#[test]
fn each_problem_of_a_font_on_its_own_is_named() {
    assert_eq!(tiny().problems("AV Ж"), Vec::<String>::new());
    let mut zero = tiny();
    zero.line_height = 0;
    zero.baseline = 0;
    assert_eq!(zero.problems(""), ["line_height must be greater than 0"]);
    let mut low = tiny();
    low.baseline = 9;
    assert_eq!(
        low.problems(""),
        ["baseline 9 is below the line, which is 8 pixels high"]
    );
    let mut one_page = tiny();
    one_page.pages.pop();
    assert_eq!(
        one_page.problems(""),
        ["'Ж' (U+0416) is on page 1, but the font has 1 page(s)"]
    );
    assert_eq!(
        tiny().problems("BAB?"),
        ["missing required glyphs: '?' (U+003F), 'B' (U+0042)"]
    );
    let mut kerned = tiny();
    kerned.kerning.insert(('V', 'W'), 1);
    assert_eq!(
        kerned.problems(""),
        ["kerning 'V' (U+0056) then 'W' (U+0057) names 'W' (U+0057), which the font lacks"]
    );
}

#[test]
fn a_glyph_outside_its_page_is_named() {
    let font = tiny();
    assert_eq!(font.page_problems(0, 16, 8), Vec::<String>::new());
    assert_eq!(font.page_problems(1, 7, 7), Vec::<String>::new());
    assert_eq!(
        font.page_problems(1, 7, 6),
        ["glyph 'Ж' (U+0416): its rect at (0, 0), 7×7, reaches past page 1, which is 7×6 pixels"]
    );
    // A rectangle at the far end of the numbers doesn't wrap around.
    let mut far = ProportionalFont::new(8);
    let rect = ImageRect {
        x: u32::MAX,
        y: 0,
        w: 2,
        h: 1,
    };
    far.glyphs.insert('x', Glyph::new(0, rect, 1));
    assert_eq!(far.page_problems(0, 16, 8).len(), 1);
}

#[test]
fn pages_are_found_beside_the_font_file() {
    // The same font one folder down finds its pages there.
    let files: Vec<(&'static str, Vec<u8>)> = tiny_font_files()
        .into_iter()
        .map(|(path, bytes)| (&*Box::leak(format!("ui/{path}").into_boxed_str()), bytes))
        .collect();
    let files = bundle(files);
    let format = ProportionalFontRon::default();
    let file = AssetPath::in_bundle(files, "ui/fonts/tiny.ron");
    let read = format.read(&file, TINY_RON, &DecodeCx::in_bundle(files));
    assert_eq!(read, Ok(tiny()));
    // At the root, none of them is there.
    let errors = format
        .read(
            &AssetPath::new("tiny.ron"),
            TINY_RON,
            &DecodeCx::in_bundle(files),
        )
        .unwrap_err();
    let shown: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert_eq!(
        shown,
        [
            "base/tiny_0.png: file not found in asset bundle",
            "base/tiny_1.png: file not found in asset bundle"
        ]
    );
    // A file that isn't a PNG is said so.
    let broken = bundle(vec![
        ("tiny_0.png", b"not a picture".to_vec()),
        ("tiny_1.png", crate::image::png_header(8, 8)),
    ]);
    let file = AssetPath::in_bundle(broken, "tiny.ron");
    let errors = format
        .read(&file, TINY_RON, &DecodeCx::in_bundle(broken))
        .unwrap_err();
    assert_eq!(
        errors[0].to_string(),
        "base/tiny_0.png: not a valid PNG file"
    );
}

/// A font of `A` and `V` on one page with an outline page, `A` at `(1, 1)`
/// and `V` `gap` pixels to its right, each 3 × 4.
fn outlined(gap: u32) -> ProportionalFont {
    let mut font = ProportionalFont::new(8);
    font.pages = vec!["o_0.png".into()];
    font.outline_pages = vec!["o_0_outline.png".into()];
    let rect = ImageRect {
        x: 1,
        y: 1,
        w: 3,
        h: 4,
    };
    font.glyphs.insert('A', Glyph::new(0, rect, 4));
    let v = ImageRect {
        x: 1 + 3 + gap,
        ..rect
    };
    font.glyphs.insert('V', Glyph::new(0, v, 4));
    font
}

#[test]
fn an_old_font_file_without_outline_pages_loads_with_none() {
    assert_eq!(tiny().outline_pages, Vec::<String>::new());
    assert_eq!(ProportionalFont::new(8).outline_pages, Vec::<String>::new());
}

#[test]
fn outline_pages_are_one_a_page_or_none() {
    let mut font = tiny();
    font.outline_pages = vec!["tiny_0_outline.png".into()];
    assert_eq!(
        font.problems(""),
        ["the font has 1 outline page(s) for its 2 page(s): one a page, or none"]
    );
    font.outline_pages.push("tiny_1_outline.png".into());
    assert_eq!(font.problems(""), Vec::<String>::new());
}

#[test]
fn a_glyphs_outline_is_its_rect_grown_by_a_pixel() {
    let glyph = |x, y, w, h| Glyph::new(0, ImageRect { x, y, w, h }, 1);
    let grown = ImageRect {
        x: 0,
        y: 2,
        w: 5,
        h: 6,
    };
    assert_eq!(glyph(1, 3, 3, 4).outline_rect(), Some(grown));
    // At the page's top or left edge, with no pixels, or at the numbers'
    // end: none.
    assert_eq!(glyph(0, 3, 3, 4).outline_rect(), None);
    assert_eq!(glyph(1, 0, 3, 4).outline_rect(), None);
    assert_eq!(glyph(1, 1, 0, 0).outline_rect(), None);
    assert_eq!(glyph(1, 1, u32::MAX, 1).outline_rect(), None);
}

#[test]
fn an_outline_leaving_its_page_or_meeting_another_is_named() {
    // Two apart, a pixel of margin: 1 + 3 + 2 + 3 + 1 = 10 wide, 6 high.
    let font = outlined(2);
    assert_eq!(font.page_problems(0, 10, 6), Vec::<String>::new());
    assert_eq!(
        font.page_problems(0, 9, 6),
        [
            "glyph 'V' (U+0056): its outline, its rect at (6, 1), 3×4, grown by one pixel, \
             leaves page 0, which is 9×6 pixels"
        ]
    );
    // One apart, the outlines share a column.
    assert_eq!(
        outlined(1).page_problems(0, 10, 6),
        [
            "glyph 'A' (U+0041)'s outline meets glyph 'V' (U+0056)'s on page 0: lay glyphs \
             with an outline page two pixels apart"
        ]
    );
    // At the page's left edge, its outline would start before it.
    let mut edge = outlined(2);
    edge.glyphs.get_mut(&'A').unwrap().rect.x = 0;
    assert_eq!(edge.page_problems(0, 10, 6).len(), 1);
    // A space, and one picture under two characters, are no problem.
    let mut shared = outlined(2);
    let a = shared.glyphs[&'A'];
    shared.glyphs.insert('Á', a);
    let space = ImageRect {
        x: 0,
        y: 0,
        w: 0,
        h: 0,
    };
    shared.glyphs.insert(' ', Glyph::new(0, space, 2));
    assert_eq!(shared.page_problems(0, 10, 6), Vec::<String>::new());
    // A page without an outline page is checked as before: touching
    // glyphs, at its edge, are fine.
    let mut plain = outlined(0);
    plain.outline_pages.clear();
    plain.glyphs.get_mut(&'A').unwrap().rect.x = 0;
    assert_eq!(plain.page_problems(0, 10, 6), Vec::<String>::new());
}

#[test]
fn outline_pages_are_read_beside_the_font_file_at_their_pages_size() {
    // `V` at `v`: 6 lays the two two pixels apart.
    let ron = |v: u32| {
        format!(
            "(
    line_height: 8,
    baseline: 7,
    pages: [\"o_0.png\"],
    outline_pages: [\"o_0_outline.png\"],
    glyphs: {{
        'A': (page: 0, rect: (x: 1, y: 1, w: 3, h: 4), advance: 4),
        'V': (page: 0, rect: (x: {v}, y: 1, w: 3, h: 4), advance: 4),
    }},
)"
        )
    };
    let format = ProportionalFontRon::default();
    let read_at = |v: u32, files: Vec<(&'static str, Vec<u8>)>| {
        let files = bundle(files);
        let file = AssetPath::in_bundle(files, "o.ron");
        format
            .read(&file, &ron(v), &DecodeCx::in_bundle(files))
            .map_err(|e| e.iter().map(ToString::to_string).collect::<Vec<_>>())
    };
    let read = |files| read_at(6, files);
    let png = crate::image::png_header;
    let loaded = read(vec![
        ("o_0.png", png(10, 6)),
        ("o_0_outline.png", png(10, 6)),
    ])
    .unwrap();
    assert_eq!(loaded.outline_pages, ["o_0_outline.png"]);
    assert_eq!(
        read(vec![("o_0.png", png(10, 6))]),
        Err(vec![
            "base/o_0_outline.png: file not found in asset bundle".to_owned()
        ])
    );
    assert_eq!(
        read(vec![
            ("o_0.png", png(10, 6)),
            ("o_0_outline.png", png(10, 7))
        ]),
        Err(vec![
            "base/o_0_outline.png: an outline page of 10×7 pixels, and its page is 10×6: it \
             must be its page's size"
                .to_owned()
        ])
    );
    // One apart: the outlines meet, named with the page.
    let errors = read_at(
        5,
        vec![("o_0.png", png(10, 6)), ("o_0_outline.png", png(10, 6))],
    )
    .unwrap_err();
    assert_eq!(
        errors,
        [
            "base/o.ron: glyph 'A' (U+0041)'s outline meets glyph 'V' (U+0056)'s on page 0: \
             lay glyphs with an outline page two pixels apart (o_0.png)"
        ]
    );
}

#[test]
fn a_glyph_of_no_width_or_no_height_has_no_outline() {
    let mut font = outlined(2);
    for (c, w, h) in [('a', 0, 4), ('b', 3, 0)] {
        let rect = ImageRect { x: 1, y: 1, w, h };
        let glyph = Glyph::new(0, rect, 1);
        assert_eq!(glyph.outline_rect(), None, "{c}");
        font.glyphs.insert(c, glyph);
    }
    // Neither leaves the page nor meets `A`, though each lies on it.
    assert_eq!(font.page_problems(0, 10, 6), Vec::<String>::new());
    // An outline leaving the page's bottom is named: both glyphs'.
    assert_eq!(font.page_problems(0, 10, 5).len(), 2);
}

/// A glyph on a page of up to 14 × 14 pixels: its rectangle, `0 × 0`
/// sometimes.
fn small_rect() -> impl Strategy<Value = ImageRect> {
    (0u32..10, 0u32..10, 0u32..5, 0u32..5).prop_map(|(x, y, w, h)| ImageRect { x, y, w, h })
}

proptest! {
    #[test]
    fn the_outline_checks_are_what_the_grown_rectangles_pixels_say(
        rects in proptest::collection::vec(small_rect(), 1..6),
        width in 1u32..15,
        height in 1u32..15,
    ) {
        let mut font = ProportionalFont::new(8);
        font.pages = vec!["o_0.png".into()];
        font.outline_pages = vec!["o_0_outline.png".into()];
        for (c, &rect) in ('a'..).zip(&rects) {
            font.glyphs.insert(c, Glyph::new(0, rect, 1));
        }
        // Each glyph's outline, in pixels from -1, if it has pixels.
        let grown: Vec<Option<[i64; 4]>> = rects
            .iter()
            .map(|r| {
                let (x, y) = (i64::from(r.x) - 1, i64::from(r.y) - 1);
                (r.w > 0 && r.h > 0).then(|| [x, y, x + i64::from(r.w) + 2, y + i64::from(r.h) + 2])
            })
            .collect();
        let leaving = grown
            .iter()
            .flatten()
            .filter(|[x, y, right, bottom]| {
                *x < 0 || *y < 0 || *right > i64::from(width) || *bottom > i64::from(height)
            })
            .count();
        // Every pair of different rectangles sharing a pixel of outline.
        let pixel = |g: &[i64; 4], px: i64, py: i64| (g[0]..g[2]).contains(&px) && (g[1]..g[3]).contains(&py);
        let mut meeting = 0;
        for (i, a) in grown.iter().enumerate() {
            for (j, b) in grown.iter().enumerate().skip(i + 1) {
                let (Some(a), Some(b)) = (a, b) else { continue };
                let shares = (-1..16).any(|py| (-1..16).any(|px| pixel(a, px, py) && pixel(b, px, py)));
                if rects[i] != rects[j] && shares {
                    meeting += 1;
                }
            }
        }
        let problems = font.page_problems(0, width, height);
        let named = |words: &str| problems.iter().filter(|p| p.contains(words)).count();
        prop_assert_eq!(named("its outline,"), leaving, "{:?}", problems);
        prop_assert_eq!(named("outline meets"), meeting, "{:?}", problems);
    }
}
