//! An outline page draws what the eight passes draw (ticket 4128): a run
//! outlined from a font's outline page paints the same pixels as the same
//! run outlined by drawing each glyph at the eight places one pixel away,
//! for glyphs whose alpha is only 0 or 255.
use alloc::collections::BTreeMap;

use proptest::prelude::*;
use shuyi_assets::font::{FontTable, Glyph, ProportionalFont};
use shuyi_assets::image::{ImageInfo, ImageRect, ImageTable};

use super::*;
use crate::frame::text::{Shadow, TextStyle};
use crate::frame::{Cell, Rect};

/// The console background in these tests.
const CLEAR: Rgb = Rgb::new(16, 16, 16);

/// The page's file, beside the fonts.
const PAGE: &str = "fonts/p_0.png";

/// The outline page's file, beside the fonts.
const OUTLINE: &str = "fonts/p_0_outline.png";

/// A glyph's mask: its width, and its rows of pixels, `true` opaque.
type Mask = (u32, Vec<Vec<bool>>);

/// Where each of `masks` goes on the page, as `text-font` lays out a font
/// with an outline page: one row, from `(1, 1)`, two pixels apart; and
/// the page's size, a pixel of margin all round.
fn laid_out(masks: &[Mask]) -> (Vec<ImageRect>, u32, u32) {
    let mut x = 1;
    let mut rects = Vec::new();
    for (w, rows) in masks {
        let h = u32::try_from(rows.len()).unwrap();
        rects.push(ImageRect { x, y: 1, w: *w, h });
        x += w + 2;
    }
    let height = rects.iter().map(|r| r.h).max().unwrap_or(0) + 2;
    (rects, x - 1, height)
}

/// The place in a picture's bytes of pixel `i`'s alpha.
fn at<T: TryInto<usize>>(i: T) -> usize {
    i.try_into().ok().unwrap() * 4 + 3
}

/// The page: white, each glyph's mask opaque at its rectangle.
fn page(masks: &[Mask], rects: &[ImageRect], (width, height): (u32, u32)) -> Image {
    let mut image = Image::filled(width, height, [255, 255, 255, 0]);
    for ((_, rows), r) in masks.iter().zip(rects) {
        for (y, row) in (r.y..).zip(rows) {
            for (x, &set) in (r.x..).zip(row) {
                if set {
                    image.rgba[at(y * width + x)] = 255;
                }
            }
        }
    }
    image
}

/// `page` dilated: a pixel opaque where one of its eight neighbours is,
/// the pixel itself not counted.
fn dilated(page: &Image) -> Image {
    let (w, h) = (i64::from(page.width), i64::from(page.height));
    let opaque = |x: i64, y: i64| {
        (0..w).contains(&x) && (0..h).contains(&y) && page.rgba[at(y * w + x)] == 255
    };
    let mut out = Image::filled(page.width, page.height, [255, 255, 255, 0]);
    for y in 0..h {
        for x in 0..w {
            let near = (-1..=1)
                .flat_map(|dy| (-1..=1).map(move |dx| (dx, dy)))
                .filter(|&d| d != (0, 0))
                .any(|(dx, dy)| opaque(x - dx, y - dy));
            if near {
                out.rgba[at(y * w + x)] = 255;
            }
        }
    }
    out
}

/// The run's colours and place: the glyphs', the outline's, a shadow's
/// with its offset, where the run starts and its clip.
#[derive(Debug, Clone)]
struct Run {
    text: String,
    color: Option<Rgb>,
    outline: Rgb,
    shadow: Option<(Rgb, i8, i8)>,
    at: (i32, i32),
    clip: PxRect,
}

/// The pictures of `run` in a font of `masks` (`'a'` the first, each
/// advancing by its `advances`), drawn with the eight passes, then from
/// its outline page, each at `scale` times the font's size; and how many
/// sprites each added.
fn both(
    masks: &[Mask],
    advances: &[u16],
    run: &Run,
    scale: u8,
) -> ((Image, usize), (Image, usize)) {
    let (rects, width, height) = laid_out(masks);
    let mut font = ProportionalFont::new(10);
    font.pages = vec!["p_0.png".into()];
    for ((c, rect), &advance) in ('a'..).zip(&rects).zip(advances) {
        font.glyphs.insert(c, Glyph::new(0, *rect, advance));
    }
    let mut outlined = font.clone();
    outlined.outline_pages = vec!["p_0_outline.png".into()];
    assert_eq!(
        outlined.page_problems(0, width, height),
        Vec::<String>::new()
    );
    let info = ImageInfo::new(width, height);
    let images = ImageTable::new([(PAGE, info), (OUTLINE, info)].into());
    let mut fonts = FontTable::new();
    let eight = fonts.insert("fonts/eight", font, &images).unwrap();
    let one = fonts.insert("fonts/one", outlined, &images).unwrap();
    let pixels = page(masks, &rects, (width, height));
    let pictures = BTreeMap::from([
        (images.id(OUTLINE).unwrap(), dilated(&pixels)),
        (images.id(PAGE).unwrap(), pixels),
    ]);
    let atlas = FontAtlasDef::new(8, 16, BTreeMap::from([(' ', 0)]), 1);
    let painter = Painter::new(atlas, Image::filled(8, 16, [0; 4]), pictures, CLEAR);
    let draw = |id| {
        let mut style = TextStyle::new(id);
        style.color = run.color;
        style.outline = Some(run.outline);
        style.shadow = run.shadow.map(|(c, dx, dy)| Shadow::new(c, dx, dy));
        let mut buf = GlyphBuffer::new(5, 2, Cell::new(' ', CLEAR, CLEAR)).with_glyph_scale(scale);
        let face = fonts.get(id).unwrap();
        buf.add_text_in(face, &run.text, run.at, &style, run.clip);
        (painter.render(&buf, 1), buf.sprites().len())
    };
    (draw(eight), draw(one))
}

/// Asserts the two pictures of `run` are equal.
fn same_pixels(masks: &[Mask], run: &Run) {
    let advances: Vec<u16> = masks
        .iter()
        .map(|(w, _)| u16::try_from(w + 1).unwrap())
        .collect();
    let ((eight, _), (one, _)) = both(masks, &advances, run, 1);
    assert!(eight == one, "{run:?}: the outline page draws other pixels");
}

/// A run of `text`, white outlined in black, at `at`, clipped to `clip`.
fn run(text: &str, at: (i32, i32), clip: PxRect) -> Run {
    Run {
        text: text.to_owned(),
        color: Some(Rgb::new(255, 255, 255)),
        outline: Rgb::new(0, 0, 0),
        shadow: None,
        at,
        clip,
    }
}

/// The whole buffer, in console pixels.
const ALL: PxRect = Rect::new(0, 0, 40, 32);

#[test]
fn a_one_pixel_glyph_outlines_the_same() {
    let dot = (1, vec![vec![true]]);
    same_pixels(core::slice::from_ref(&dot), &run("a", (5, 5), ALL));
    // At the buffer's corner, its outline half off it.
    same_pixels(&[dot], &run("aa", (0, 0), ALL));
}

#[test]
fn a_glyph_outlines_the_same_at_a_bigger_text_size() {
    let bar = (2, vec![vec![true, false], vec![true, true]]);
    for scale in [2, 3] {
        let ((eight, _), (one, _)) = both(&[bar.clone()], &[3], &run("a", (6, 6), ALL), scale);
        assert!(eight == one, "at scale {scale}");
    }
}

#[test]
fn a_glyph_touching_its_rectangles_edges_outlines_the_same() {
    let full = (3, vec![vec![true; 3]; 4]);
    let edges = (
        3,
        vec![
            vec![true, false, false],
            vec![false; 3],
            vec![false, false, true],
        ],
    );
    same_pixels(&[full, edges], &run("abba", (2, 3), ALL));
}

#[test]
fn a_clip_through_the_outline_cuts_it_the_same() {
    let full = (3, vec![vec![true; 3]; 4]);
    // The clip's left edge on the outline's left column, its top through
    // the glyph.
    same_pixels(
        core::slice::from_ref(&full),
        &run("a", (5, 5), Rect::new(4, 7, 20, 20)),
    );
    // A clip of one pixel of the outline.
    same_pixels(&[full], &run("a", (5, 5), Rect::new(4, 4, 1, 1)));
}

#[test]
fn an_outlined_glyph_is_three_sprites_with_an_outline_page_and_ten_without() {
    let full = (3, vec![vec![true; 3]; 4]);
    let mut run = run("aaa", (5, 5), ALL);
    run.shadow = Some((Rgb::new(9, 9, 9), 1, 1));
    let ((_, eight), (_, one)) = both(&[full], &[4], &run, 1);
    assert_eq!((eight, one), (3 * 10, 3 * 3));
}

/// A glyph's mask: 1 to 5 pixels each way, each pixel opaque or clear.
fn mask() -> impl Strategy<Value = Mask> {
    (1u32..6, 1usize..6).prop_flat_map(|(w, h)| {
        let row = proptest::collection::vec(any::<bool>(), usize::try_from(w).unwrap());
        (Just(w), proptest::collection::vec(row, h))
    })
}

/// A colour.
fn rgb() -> impl Strategy<Value = Rgb> {
    any::<[u8; 3]>().prop_map(|[r, g, b]| Rgb::new(r, g, b))
}

proptest! {
    #[test]
    fn an_outline_page_draws_the_eight_passes_pixels(
        masks in proptest::collection::vec(mask(), 1..4),
        advances in proptest::collection::vec(0u16..8, 3),
        picks in proptest::collection::vec(0usize..3, 1..6),
        color in proptest::option::of(rgb()),
        outline in rgb(),
        shadow in proptest::option::of((rgb(), -2i8..3, -2i8..3)),
        at in (-4i32..36, -4i32..28),
        clip in (-2i32..40, -2i32..32, 0i32..42, 0i32..34),
    ) {
        let text: String = picks
            .iter()
            .map(|&i| char::from_u32(u32::from('a') + u32::try_from(i % masks.len()).unwrap()).unwrap())
            .collect();
        let run = Run {
            text,
            color,
            outline,
            shadow,
            at,
            clip: Rect::new(clip.0, clip.1, clip.2, clip.3),
        };
        let ((eight, _), (one, _)) = both(&masks, &advances, &run, 1);
        prop_assert!(eight == one, "{:?}: the outline page draws other pixels", run);
    }
}
