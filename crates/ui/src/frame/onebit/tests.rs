//! The one-bit renderer, pixel by pixel. Pictures are text, a row a line:
//! `#` black, `.` white.

use alloc::rc::Rc;
use alloc::string::String;

use super::test_map::{Swatch, c, test_map};
use shuyi_assets::font::FontAtlasDef;
use shuyi_assets::image::ImageId;

use super::*;
use crate::frame::console::ConsoleSpec;
use crate::frame::glyph_buffer::{Blend, Cell, Layer, Overlay, Rect, Sprite};
use crate::prelude::*;

/// A test font of 8 × 16 cells: `X` a 2 × 2 block (columns 3–4, rows
/// 6–7), `?` the two top corners, `[` its left column, `]` its right one,
/// `"` two dots one pixel apart (columns 2 and 4 of row 8).
fn test_font() -> (FontAtlasDef, Vec<u8>) {
    let atlas = FontAtlasDef::new(
        8,
        16,
        [('X', 0), ('?', 1), ('[', 2), (']', 3), ('"', 4)].into(),
        32,
    );
    let mut bits = vec![0u8; 5 * 16];
    bits[6] = 0b0001_1000;
    bits[7] = 0b0001_1000;
    bits[16] = 0b1000_0001;
    bits[32..48].fill(0b1000_0000);
    bits[48..64].fill(0b0000_0001);
    bits[72] = 0b0010_1000;
    (atlas, bits)
}

/// A buffer of `w × h` Playdate cells, blank on white.
fn buf(w: u16, h: u16) -> GlyphBuffer {
    let blank = Cell::new(' ', c(Swatch::Black), c(Swatch::White));
    GlyphBuffer::with_spec(ConsoleSpec::text(50, 15).sized(w, h), blank)
}

/// `buf` rendered with the test font and `images`.
fn draw_with(buf: &GlyphBuffer, images: &impl Images) -> Box<Frame> {
    let (atlas, bits) = test_font();
    let font = Font::new(&atlas, &bits).unwrap();
    let mut frame = Box::new([0u8; FRAME_BYTES]);
    render(buf, &font, images, &test_map(), &mut frame);
    frame
}

fn draw(buf: &GlyphBuffer) -> Box<Frame> {
    draw_with(buf, &())
}

/// The pixels of `w × h` from `(x, y)`.
fn text(frame: &Frame, x: i32, y: i32, w: i32, h: i32) -> Vec<String> {
    (y..y + h)
        .map(|y| {
            (x..x + w)
                .map(|x| if is_white(frame, x, y) { '.' } else { '#' })
                .collect()
        })
        .collect()
}

/// The top-left 8 × 4 pixels of a cell filled in `swatch`.
fn fill_of(swatch: Swatch) -> Vec<String> {
    let mut b = buf(2, 1);
    b.fill_rect(b.bounds(), Cell::new(' ', c(Swatch::Black), c(swatch)));
    text(&draw(&b), 0, 0, 8, 4)
}

#[test]
fn each_role_fills_its_pattern() {
    assert_eq!(fill_of(Swatch::White), ["........"; 4]);
    assert_eq!(fill_of(Swatch::Black), ["########"; 4]);
    assert_eq!(fill_of(Swatch::BlackEdged), ["########"; 4]);
    assert_eq!(fill_of(Swatch::Invert), ["########"; 4]);
    assert_eq!(
        fill_of(Swatch::Grey),
        ["#.#.#.#.", ".#.#.#.#", "#.#.#.#.", ".#.#.#.#"]
    );
    assert_eq!(
        fill_of(Swatch::Dots),
        ["#...#...", "........", "..#...#.", "........"]
    );
    assert_eq!(
        fill_of(Swatch::Diagonals),
        ["#...#...", ".#...#..", "..#...#.", "...#...#"]
    );
    assert_eq!(
        fill_of(Swatch::Dashes),
        ["##..##..", "##..##..", "..##..##", "..##..##"]
    );
}

/// The patterns are the screen's, not the cell's: they run on across
/// cells and repeat every 4 rows.
#[test]
fn patterns_line_up_across_cells() {
    let map = test_map();
    for swatch in Swatch::ALL {
        let mut b = buf(3, 2);
        b.fill_rect(b.bounds(), Cell::new(' ', c(Swatch::Black), c(swatch)));
        let frame = draw(&b);
        let shade = map.ground(c(swatch));
        for y in 0..32 {
            for x in 0..24 {
                assert_eq!(
                    is_white(&frame, x, y),
                    shade.is_white(x, y),
                    "{swatch:?} ({x}, {y})"
                );
                assert_eq!(
                    shade.is_white(x, y),
                    shade.is_white(x + 8, y + 4),
                    "{swatch:?} repeats"
                );
            }
        }
    }
}

#[test]
fn glyphs_draw_black_on_white_and_white_on_black() {
    let mut b = buf(2, 1);
    b.print(0, 0, "X", c(Swatch::Black), c(Swatch::White));
    b.print(1, 0, "X", c(Swatch::White), c(Swatch::Black));
    let frame = draw(&b);
    assert_eq!(
        text(&frame, 0, 5, 16, 4),
        [
            "........########",
            "...##...###..###",
            "...##...###..###",
            "........########"
        ]
    );
    assert_eq!(text(&frame, 8, 0, 8, 1), ["########"]);
}

/// An edged glyph (enemies' letters over grey) keeps a white edge one
/// pixel wide, corners too, which may reach into the next cell; the edge
/// of one glyph never covers another glyph.
#[test]
fn edged_glyphs_keep_a_white_edge() {
    let mut b = buf(2, 3);
    b.fill_rect(
        b.bounds(),
        Cell::new(' ', c(Swatch::Black), c(Swatch::Grey)),
    );
    b.print_fg(0, 1, "][", c(Swatch::BlackEdged));
    let frame = draw(&b);
    // x 4 to 11, from the row above the glyphs: `]` is x 7, `[` x 8.
    assert_eq!(
        text(&frame, 4, 15, 8, 3),
        [".#.....#", "#..##.#.", ".#.##..#"]
    );
    // And the row below them.
    assert_eq!(
        text(&frame, 4, 31, 8, 3),
        [".#.##..#", "#.....#.", ".#.#.#.#"]
    );
    // Without the edge, only the grey.
    let mut plain = b.clone();
    plain.print_fg(0, 1, "][", c(Swatch::Black));
    assert_eq!(
        text(&draw(&plain), 4, 15, 8, 3),
        [".#.#.#.#", "#.###.#.", ".#.###.#"]
    );
    // An X's edge: the block and a ring round it.
    let mut b = buf(1, 1);
    b.fill_rect(
        b.bounds(),
        Cell::new('X', c(Swatch::BlackEdged), c(Swatch::Black)),
    );
    assert_eq!(
        text(&draw(&b), 0, 4, 8, 6),
        [
            "########", "##....##", "##.##.##", "##.##.##", "##....##", "########"
        ]
    );
}

/// The edge fills a one-pixel gap inside a glyph too.
#[test]
fn the_white_edge_fills_a_gap_between_two_pixels() {
    let mut b = buf(1, 1);
    b.fill_rect(
        b.bounds(),
        Cell::new('"', c(Swatch::BlackEdged), c(Swatch::Black)),
    );
    assert_eq!(
        text(&draw(&b), 0, 7, 8, 3),
        ["#.....##", "#.#.#.##", "#.....##"]
    );
}

#[test]
fn a_glyph_can_be_drawn_in_a_pattern() {
    let mut b = buf(1, 1);
    b.print(0, 0, "[", c(Swatch::Grey), c(Swatch::White));
    let frame = draw(&b);
    assert_eq!(text(&frame, 0, 0, 2, 4), ["#.", "..", "#.", ".."]);
}

#[test]
fn a_missing_glyph_is_the_fallback_and_a_space_is_nothing() {
    let mut b = buf(2, 1);
    b.print(0, 0, "é ", c(Swatch::Black), c(Swatch::White));
    let frame = draw(&b);
    assert_eq!(
        text(&frame, 0, 0, 16, 2),
        ["#......#........", "................"]
    );
    // A font without the fallback draws nothing for a glyph it lacks.
    let mut atlas = test_font().0;
    atlas.glyphs = [('X', 0)].into();
    let bits = test_font().1;
    let font = Font::new(&atlas, &bits).unwrap();
    let mut frame = Box::new([0u8; FRAME_BYTES]);
    render(&b, &font, &(), &test_map(), &mut frame);
    assert_eq!(text(&frame, 0, 0, 8, 1), ["........"]);
}

/// The test font with a wide `田` in cells 5 and 6: its left half's first
/// row the left four pixels, its right half's the right two; and a wide
/// `い` of no pixels in cells 7 and 8.
fn wide_font() -> (FontAtlasDef, Vec<u8>) {
    let (mut atlas, mut bits) = test_font();
    atlas.wide.insert('田', 5);
    atlas.wide.insert('い', 7);
    bits.resize(9 * 16, 0);
    bits[80] = 0b1111_0000;
    bits[96] = 0b0000_0011;
    (atlas, bits)
}

#[test]
fn a_wide_glyph_draws_a_half_in_each_of_its_cells() {
    let widths = shuyi_assets::font::CellWidths::wide(['田']);
    let mut b = buf(4, 1).with_widths(widths);
    b.print(0, 0, "田X", c(Swatch::Black), c(Swatch::White));
    let (atlas, bits) = wide_font();
    let font = Font::new(&atlas, &bits).unwrap();
    let mut frame = Box::new([0u8; FRAME_BYTES]);
    render(&b, &font, &(), &test_map(), &mut frame);
    assert_eq!(text(&frame, 0, 0, 24, 1), ["####..........##........"]);
    assert_eq!(text(&frame, 16, 6, 8, 1), ["...##..."], "the X after it");
    // Printed narrow, without its continuation: the fallback.
    let mut narrow = buf(2, 1);
    narrow.print(0, 0, "田", c(Swatch::Black), c(Swatch::White));
    render(&narrow, &font, &(), &test_map(), &mut frame);
    assert_eq!(text(&frame, 0, 0, 8, 1), ["#......#"]);
    // A one-bit atlas shorter than the wide glyph's halves is refused.
    assert!(Font::new(&atlas, &bits[..6 * 16]).is_err());
}

#[test]
fn a_wide_glyph_draws_from_the_set_its_language_names_first() {
    use shuyi_assets::font::CellWidths;
    // A second `田` in the set `zh`, cells 9 and 10: its left half's
    // first row the outer pixels, its right half's the leftmost.
    let (mut atlas, mut bits) = wide_font();
    atlas.wide_sets.insert("zh".to_owned(), [('田', 9)].into());
    bits.resize(11 * 16, 0);
    bits[9 * 16] = 0b1000_0001;
    bits[10 * 16] = 0b1000_0000;
    let font = Font::new(&atlas, &bits).unwrap();
    let mut frame = Box::new([0u8; FRAME_BYTES]);
    let mut slow = Box::new([0u8; FRAME_BYTES]);
    for (set, row) in [
        (Some("zh"), "#......##......."),
        (None, "####..........##"),
        (Some("ja"), "####..........##"),
    ] {
        let widths = CellWidths::wide(['田']).in_lang(set, false);
        let mut b = buf(4, 1).with_widths(widths);
        b.print(0, 0, "田", c(Swatch::Black), c(Swatch::White));
        render(&b, &font, &(), &test_map(), &mut frame);
        assert_eq!(text(&frame, 0, 0, 16, 1), [row], "{set:?}");
        super::reference::render(&b, &font, &(), &test_map(), &mut slow);
        assert_eq!(*frame, *slow, "{set:?}");
    }
}

/// A buffer of `w` cells 6 pixels wide, its wide glyphs `田` and `い`, with
/// `text` printed from its third cell.
fn narrow_cells(w: u16, text: &str) -> GlyphBuffer {
    let spec = ConsoleSpec {
        cols: w,
        rows: 1,
        cell_w: 6,
        cell_h: 16,
    };
    let blank = Cell::new(' ', c(Swatch::Black), c(Swatch::White));
    let mut b = GlyphBuffer::with_spec(spec, blank)
        .with_widths(shuyi_assets::font::CellWidths::wide(['田', 'い']));
    b.print(2, 0, text, c(Swatch::Black), c(Swatch::White));
    b
}

/// A wide glyph replaced by another: its continuation cell is the same, but
/// what it draws isn't, and it is drawn again. On cells 6 pixels wide the
/// right half's last two pixels (24 and 25) lie past what the first cell's
/// change reaches.
#[test]
fn a_continuation_is_drawn_again_when_its_first_half_changes() {
    let (atlas, bits) = wide_font();
    let font = Font::new(&atlas, &bits).unwrap();
    let (old, new) = (narrow_cells(6, "田"), narrow_cells(6, "い"));
    assert_eq!(
        old.get(3, 0),
        new.get(3, 0),
        "the continuations are the same"
    );
    let mut frame = Box::new([0u8; FRAME_BYTES]);
    render(&old, &font, &(), &test_map(), &mut frame);
    assert_eq!(text(&frame, 22, 0, 4, 1), ["..##"]);
    render_changed(&old, &new, &font, &(), &test_map(), &mut frame);
    let mut full = Box::new([0u8; FRAME_BYTES]);
    render(&new, &font, &(), &test_map(), &mut full);
    assert_eq!(text(&frame, 22, 0, 4, 1), ["...."]);
    assert_eq!(*frame, *full);
}

/// A wide glyph that didn't change isn't drawn again: a pixel of its
/// continuation's tile spoiled on purpose stays spoiled.
#[test]
fn an_unchanged_wide_glyph_is_not_drawn_again() {
    let (atlas, bits) = wide_font();
    let font = Font::new(&atlas, &bits).unwrap();
    let mut b = buf(6, 1).with_widths(shuyi_assets::font::CellWidths::wide(['田']));
    b.print(2, 0, "田", c(Swatch::Black), c(Swatch::White));
    let mut frame = Box::new([0u8; FRAME_BYTES]);
    render(&b, &font, &(), &test_map(), &mut frame);
    // The continuation is cell 3: pixels 24 to 31 of row 0, byte 3.
    frame[3] ^= 0b0100_0000;
    let spoiled = frame.clone();
    render_changed(&b, &b, &font, &(), &test_map(), &mut frame);
    assert_eq!(*frame, *spoiled);
}

/// Cells, then `Under` items, then glyphs, then `Over` items; inverts
/// last of all.
#[test]
fn items_draw_under_and_over_the_glyphs() {
    let mut b = buf(1, 1);
    b.print(0, 0, "[", c(Swatch::White), c(Swatch::White));
    // Under: black behind the white glyph, which shows over it.
    b.add_overlay(Overlay::new(
        Rect::new(0, 0, 4, 2),
        c(Swatch::Black),
        Layer::Under,
    ));
    // Over: black covering the glyph's second row.
    b.add_overlay(Overlay::new(
        Rect::new(0, 1, 1, 1),
        c(Swatch::Black),
        Layer::Over,
    ));
    let frame = draw(&b);
    assert_eq!(text(&frame, 0, 0, 5, 3), [".###.", "####.", "....."]);
}

#[test]
fn an_invert_rectangle_flips_white_grey_and_black() {
    let mut b = buf(3, 1);
    b.set(1, 0, Cell::new(' ', c(Swatch::Black), c(Swatch::Grey)));
    b.set(2, 0, Cell::new('X', c(Swatch::White), c(Swatch::Black)));
    let invert = Overlay::new(Rect::new(4, 0, 18, 8), c(Swatch::Invert), Layer::Under);
    b.add_overlay(invert);
    // Drawn after the invert, it is still flipped.
    b.add_overlay(Overlay::new(
        Rect::new(0, 0, 6, 1),
        c(Swatch::Black),
        Layer::Over,
    ));
    let frame = draw(&b);
    assert_eq!(
        text(&frame, 0, 0, 24, 8),
        [
            "####..##.#.#.#.#......##",
            "....#####.#.#.#.......##",
            "....####.#.#.#.#......##",
            "....#####.#.#.#.......##",
            "....####.#.#.#.#......##",
            "....#####.#.#.#.......##",
            "....####.#.#.#.#...##.##",
            "....#####.#.#.#....##.##",
        ]
    );
}

/// A test picture 4 × 2: white, black, white, black over black, its
/// bottom row see-through but for its first pixel.
const PICTURE: [u8; 2] = [0b1010_0000, 0];
const PICTURE_MASK: [u8; 2] = [0b1111_0000, 0b1000_0000];

/// A made-up image's id.
fn picture_id() -> ImageId {
    let size = shuyi_assets::image::ImageInfo::new(4, 2);
    let table = shuyi_assets::image::ImageTable::new([("p.png", size)].into());
    table.id("p.png").unwrap()
}

/// The test picture as [`picture_id`], or no picture at all if `none`.
struct TestImages {
    none: bool,
}

impl Images for TestImages {
    fn image(&self, id: ImageId) -> Option<Image<'_>> {
        (!self.none && id == picture_id())
            .then(|| Image::new(4, 2, &PICTURE, Some(&PICTURE_MASK)))
            .flatten()
    }
}

/// The test picture twice its size at the top-left of a grey cell, as
/// `edit` makes it.
fn sprite_frame(edit: impl Fn(Sprite) -> Sprite, none: bool) -> Vec<String> {
    let mut b = buf(1, 1);
    b.fill_rect(
        b.bounds(),
        Cell::new(' ', c(Swatch::Black), c(Swatch::Grey)),
    );
    let sprite = Sprite::new(
        picture_id(),
        Rect::new(0, 0, 4, 2),
        Rect::new(0, 0, 8, 4),
        Layer::Over,
    );
    b.add_sprite(edit(sprite));
    text(&draw_with(&b, &TestImages { none }), 0, 0, 8, 4)
}

#[test]
fn a_sprite_draws_its_one_bit_picture() {
    let grey = ["#.#.#.#.", ".#.#.#.#", "#.#.#.#.", ".#.#.#.#"];
    // Each picture pixel 2 × 2; see-through pixels show the grey.
    assert_eq!(
        sprite_frame(|s| s, false),
        ["..##..##", "..##..##", "###.#.#.", "##.#.#.#"]
    );
    assert_eq!(
        sprite_frame(|s| Sprite { flip_x: true, ..s }, false),
        ["##..##..", "##..##..", "#.#.#.##", ".#.#.###"]
    );
    // Only its clip.
    let left = |s: Sprite| Sprite {
        clip: Rect::new(0, 0, 3, 4),
        ..s
    };
    assert_eq!(
        sprite_frame(left, false),
        ["..#.#.#.", "..##.#.#", "###.#.#.", "##.#.#.#"]
    );
    // A silhouette in one ink, a pattern fixed to the screen.
    let solid = |ink: Swatch| move |s: Sprite| s.painted(Paint::Solid(c(ink)));
    assert_eq!(
        sprite_frame(solid(Swatch::Black), false),
        ["########", "########", "###.#.#.", "##.#.#.#"]
    );
    assert_eq!(
        sprite_frame(solid(Swatch::Dots), false),
        ["#...#...", "........", "..#.#.#.", "...#.#.#"]
    );
    // Dimmed: every other pixel white. Shaded: as it is.
    assert_eq!(
        sprite_frame(|s| s.painted(Paint::Dimmed), false),
        ["..#...#.", "...#...#", "#.#.#.#.", ".#.#.#.#"]
    );
    let dusk = shuyi_assets::lighting::Light::default();
    assert_eq!(
        sprite_frame(|s| s.painted(Paint::Shaded(dusk)), false),
        sprite_frame(|s| s, false)
    );
    // Darkened to black (game ADR-0075): where it shows, black, as a black
    // silhouette is; at full brightness, as it is.
    let dark = |brightness| move |s: Sprite| Sprite { brightness, ..s };
    assert_eq!(
        sprite_frame(dark(0), false),
        sprite_frame(solid(Swatch::Black), false)
    );
    assert_eq!(sprite_frame(dark(255), false), sprite_frame(|s| s, false));
    // Faded out: none of it; with no picture, a grey rectangle.
    let faded = |opacity| move |s: Sprite| Sprite { opacity, ..s };
    assert_eq!(sprite_frame(faded(0), false), grey);
    let mut b = buf(1, 1);
    b.fill_rect(
        b.bounds(),
        Cell::new(' ', c(Swatch::Black), c(Swatch::White)),
    );
    b.add_sprite(Sprite::new(
        picture_id(),
        Rect::new(0, 0, 4, 2),
        Rect::new(1, 1, 3, 2),
        Layer::Under,
    ));
    let frame = draw_with(&b, &TestImages { none: true });
    assert_eq!(
        text(&frame, 0, 0, 5, 4),
        [".....", ".#.#.", "..#..", "....."]
    );
}

#[test]
fn a_one_bit_packs_bundle_gives_the_picture_at_each_images_path() {
    use shuyi_assets::bitmap::encode;
    use shuyi_assets::bundle::{Bundle, Layer as BundleLayer};
    let file = encode((4, 2), (4, 2), &[&PICTURE], Some(&PICTURE_MASK)).unwrap();
    let bundle_of = |bytes: Vec<u8>| {
        let files: &'static [(&'static str, &'static [u8])] =
            Box::leak(vec![("p.png", &*Box::leak(bytes.into_boxed_slice()))].into_boxed_slice());
        Bundle::new(vec![BundleLayer::table("pack", files)])
    };
    let mut b = buf(1, 1);
    b.fill_rect(
        b.bounds(),
        Cell::new(' ', c(Swatch::Black), c(Swatch::Grey)),
    );
    let sprite = Sprite::new(
        picture_id(),
        Rect::new(0, 0, 4, 2),
        Rect::new(0, 0, 8, 4),
        Layer::Over,
    );
    b.add_sprite(sprite);
    let from_pack = text(&draw_with(&b, &bundle_of(file.clone())), 0, 0, 8, 4);
    assert_eq!(from_pack, sprite_frame(|s| s, false));
    // The same picture in a pack read file by file is handed out owned,
    // with nothing to lend the frame: no picture, a grey rectangle, and no
    // failure (ADR-0128 §3: such a game keeps its pictures as its own).
    let by_file = {
        use shuyi_assets::pack::{self, Content, InMemory, Index, PackInfo};
        let info = PackInfo::new("test", None, shuyi_core::ContentHash(0));
        let files = [("p.png".to_owned(), Content::Raw(file))].into();
        let bytes: &'static [u8] = pack::write(&info, &files).leak();
        let source: &'static InMemory = Box::leak(Box::new(InMemory::new(bytes)));
        let index = Index::read(bytes, "test").unwrap();
        Bundle::new(vec![index.into_layer("pack", source)])
    };
    assert!(by_file.bytes("p.png").is_some());
    assert_eq!(
        text(&draw_with(&b, &by_file), 0, 0, 8, 4),
        sprite_frame(|s| s, true)
    );
    // A PNG at its path is no one-bit picture: a grey rectangle.
    let png = bundle_of(b"\x89PNG\r\n\x1a\n".to_vec());
    assert_eq!(
        text(&draw_with(&b, &png), 0, 0, 8, 4),
        sprite_frame(|s| s, true)
    );
}

/// Any image's id: [`One`] gives every id its picture.
struct One<'a>(Image<'a>);

impl Images for One<'_> {
    fn image(&self, _: ImageId) -> Option<Image<'_>> {
        Some(self.0)
    }
}

/// `image` drawn as an image of `source` size would be: `src` of it
/// stretched to `dest`, over a grey cell.
fn drawn(image: Image<'_>, src: Rect, dest: Rect, flip_x: bool) -> Vec<String> {
    let mut b = buf(1, 1);
    b.fill_rect(
        b.bounds(),
        Cell::new(' ', c(Swatch::Black), c(Swatch::Grey)),
    );
    let sprite = Sprite::new(picture_id(), src, dest, Layer::Over);
    b.add_sprite(Sprite { flip_x, ..sprite });
    text(&draw_with(&b, &One(image)), 0, 0, 8, 4)
}

/// An 8 × 4 picture made from a 4 × 2 image enlarged twice before it was
/// dithered (game ADR-0085): drawn at the image's double size, each of its
/// pixels is one screen pixel, not a doubled one.
#[test]
fn an_enlarged_picture_draws_a_screen_pixel_a_pixel() {
    const BIG: [u8; 4] = [0b1100_0000, 0b0110_0000, 0b0011_0000, 0b0001_1000];
    let big = Image::new(8, 4, &BIG, None).unwrap().with_source(4, 2);
    let whole = Rect::new(0, 0, 4, 2);
    let rows = ["..######", "#..#####", "##..####", "###..###"];
    assert_eq!(drawn(big, whole, Rect::new(0, 0, 8, 4), false), rows);
    let flipped = ["######..", "#####..#", "####..##", "###..###"];
    assert_eq!(drawn(big, whole, Rect::new(0, 0, 8, 4), true), flipped);
    // The image's right half: the picture's right half, stretched.
    let right = drawn(big, Rect::new(2, 0, 2, 2), Rect::new(0, 0, 8, 4), false);
    assert_eq!(right, ["########", "########", "########", "..######"]);
    // At the image's own size: every other pixel of the picture, on the
    // grey cell.
    let small = drawn(big, whole, Rect::new(0, 0, 4, 2), false);
    assert_eq!(small, [".####.#.", "#.##.#.#", "#.#.#.#.", ".#.#.#.#"]);
    // A side of 0 leaves the source size as it was.
    assert_eq!(big.with_source(0, 0), big);
    assert_eq!(
        Image::new(8, 4, &BIG, None)
            .unwrap()
            .with_source(0, 0)
            .source_width,
        8
    );
}

/// With the picture its source's size, the sampling is plain nearest
/// sampling of the source (1032's).
#[test]
fn a_picture_its_sources_size_samples_as_before() {
    for start in 0..3 {
        for len in 1..6 {
            for dest in 1..9 {
                for d in 0..dest {
                    let plain = start + (2 * d + 1) * len / (2 * dest);
                    for size in [1u16, 7, 40] {
                        assert_eq!(Image::sample(d, start, len, dest, size, size), plain);
                    }
                }
            }
        }
    }
    // A source side of 0 is taken as 1, never a division by nothing.
    assert_eq!(Image::sample(0, 0, 1, 1, 4, 0), 2);
}

/// A picture the converter made (`shuyi_assets::bitmap::convert`), read
/// from its file, draws pixel for pixel as converted, see-through where
/// the image was. The converter is `std`-only (ADR-0008 §5), so this test
/// is too.
#[cfg(feature = "std")]
#[test]
fn a_converted_picture_draws_as_converted() {
    use shuyi_assets::bitmap::Bitmap;
    use shuyi_assets::bitmap::convert::{Method, Rgba, convert};
    let (black, white, clear) = ([0, 0, 0, 255], [255; 4], [0; 4]);
    let pixels = [white, black, clear, white, black, white, white, black];
    let rgba: alloc::vec::Vec<u8> = pixels.concat();
    let image = Rgba::new(4, 2, &rgba).unwrap();
    let file = convert(&image, (2, 1), &[Method::BAYER, Method::BAYER]).unwrap();
    let bitmap = Bitmap::parse(&file).unwrap();
    let picture = Image::from_bitmap(&bitmap, 1).unwrap();
    assert_eq!(Image::from_bitmap(&bitmap, 2), None);
    let frame = drawn(picture, Rect::new(0, 0, 4, 2), Rect::new(0, 0, 8, 4), false);
    for (y, row) in (0u16..).zip(&frame) {
        for (x, pixel) in (0u16..).zip(row.chars()) {
            let grey = (x + y) % 2 == 1;
            let expected = bitmap.pixel(1, x, y).unwrap_or(grey);
            assert_eq!(pixel == '.', expected, "({x}, {y})");
        }
    }
    // The see-through pixels (columns 4 and 5 of the top rows) show the
    // grey cell under the picture.
    assert_eq!(frame, ["..###...", "..##.#..", "##....##", "##....##"]);
}

/// A sprite away from the buffer's corner: its picture starts at its own
/// top-left.
#[test]
fn a_sprite_draws_where_it_is_placed() {
    let mut b = buf(1, 1);
    b.add_sprite(Sprite::new(
        picture_id(),
        Rect::new(0, 0, 4, 2),
        Rect::new(3, 2, 4, 2),
        Layer::Over,
    ));
    let frame = draw_with(&b, &TestImages { none: false });
    assert_eq!(
        text(&frame, 2, 1, 6, 4),
        ["......", "..#.#.", ".#....", "......"]
    );
}

/// A sprite at a scale that isn't whole takes the picture pixel under
/// each screen pixel's centre; and only its `src`.
#[test]
fn a_sprite_samples_pixel_centres_and_its_src() {
    let draw_one = |src: Rect, dest: Rect| {
        let mut b = buf(1, 1);
        b.add_sprite(Sprite::new(picture_id(), src, dest, Layer::Over));
        let frame = draw_with(&b, &TestImages { none: false });
        text(&frame, 0, 0, 6, 3)
    };
    // 4 × 2 at 1.5 ×: picture columns 0, 1, 1, 2, 3, 3 and rows 0, 1, 1.
    assert_eq!(
        draw_one(Rect::new(0, 0, 4, 2), Rect::new(0, 0, 6, 3)),
        [".##.##", "#.....", "#....."]
    );
    // Picture pixels 1 and 2 of the top row: black, white.
    assert_eq!(
        draw_one(Rect::new(1, 0, 2, 1), Rect::new(0, 0, 2, 1)),
        ["#.....", "......", "......"]
    );
    // The bottom row's first pixel, alone.
    assert_eq!(
        draw_one(Rect::new(0, 1, 1, 1), Rect::new(0, 0, 1, 1)),
        ["#.....", "......", "......"]
    );
}

/// A sprite fading out loses its pixels in a Bayer 4 × 4 order.
#[test]
fn a_fading_sprite_dithers() {
    let count = |opacity: u8| {
        (0..4)
            .flat_map(|y| (0..4).map(move |x| (x, y)))
            .filter(|&(x, y)| shows(opacity, x, y))
            .count()
    };
    assert_eq!(count(255), 16);
    assert_eq!(count(0), 0);
    assert_eq!(count(128), 8);
    assert_eq!(count(127), 8);
    assert_eq!(count(112), 7);
    // The last rank, 15, shows from 248: 247 × 16 is just 15 × 255 + 127.
    assert_eq!(count(247), 15);
    assert_eq!(count(248), 16);
    assert_eq!(count(64), 4);
    assert!(!shows(1, 0, 0) && shows(8, 0, 0));
    // The ranks are 0 to 15, each once.
    let mut ranks: Vec<u32> = BAYER.iter().flatten().copied().collect();
    ranks.sort_unstable();
    assert_eq!(ranks, (0..16).collect::<Vec<u32>>());
}

#[test]
fn image_sizes_are_checked() {
    assert_eq!(Image::stride(0), 0);
    assert_eq!(Image::stride(1), 1);
    assert_eq!(Image::stride(8), 1);
    assert_eq!(Image::stride(9), 2);
    assert!(Image::new(9, 2, &[0; 4], None).is_some());
    assert!(Image::new(9, 2, &[0; 3], None).is_none());
    assert!(Image::new(9, 2, &[0; 4], Some(&[0; 3])).is_none());
    assert!(Image::new(9, 2, &[0; 4], Some(&[0; 4])).is_some());
    let image = Image::new(9, 2, &[0x80, 0x80, 0, 0], None).unwrap();
    assert_eq!(image.pixel(0, 0), Some(true));
    assert_eq!(image.pixel(8, 0), Some(true));
    assert_eq!(image.pixel(1, 0), Some(false));
    assert_eq!(image.pixel(0, 1), Some(false));
    assert_eq!(image.pixel(9, 0), None);
    assert_eq!(image.pixel(-1, 0), None);
    assert_eq!(image.pixel(0, 2), None);
    assert_eq!(image.pixel(0, -1), None);
}

#[test]
fn a_font_must_fit_the_one_bit_atlas() {
    let (atlas, bits) = test_font();
    assert!(Font::new(&atlas, &bits).is_ok());
    assert!(Font::new(&atlas, &bits[..79]).is_err());
    let mut wide = atlas.clone();
    wide.cell_w = 9;
    assert!(Font::new(&wide, &bits).is_err());
    let none = FontAtlasDef::default();
    assert!(Font::new(&none, &[]).is_ok());
}

/// A backdrop's scene shows through the see-through cells of its window,
/// at its zoom; solid cells cover it.
#[test]
fn a_backdrop_shows_behind_see_through_cells() {
    let mut scene = buf(2, 1);
    scene.print(0, 0, "X", c(Swatch::Black), c(Swatch::White));
    let scene = Rc::new(scene);
    let mut b = buf(3, 2);
    b.fill_rect(
        Rect::new(0, 0, 2, 2),
        Cell::see_through(' ', c(Swatch::Black)),
    );
    b.set_backdrop(Rc::clone(&scene), Rect::new(0, 0, 3, 2), (0.0, 0.0), 2);
    // The X is 4 × 4 at (6, 12); the solid third column covers the scene.
    let frame = draw(&b);
    assert_eq!(
        text(&frame, 4, 10, 6, 8),
        [
            "......", "......", "..####", "..####", "..####", "..####", "......", "......"
        ]
    );
    assert!(is_white(&frame, 16, 12));
    // Cut to the first cell: the X's right half is gone.
    b.set_backdrop(Rc::clone(&scene), Rect::new(0, 0, 1, 1), (0.0, 0.0), 2);
    assert_eq!(text(&draw(&b), 4, 12, 8, 1), ["..##...."]);
    // Panned by 3 scene pixels.
    b.set_backdrop(scene, Rect::new(0, 0, 1, 1), (3.0, 0.0), 2);
    let frame = draw(&b);
    assert_eq!(
        text(&frame, 0, 11, 8, 6)[1..],
        ["####....", "####....", "####....", "####....", "........"]
    );
    assert_eq!(text(&frame, 0, 11, 8, 1), ["........"]);
    // A window lower down, the scene panned down a scene pixel: the X's
    // rows 6 and 7 are 5 and 6 below the window's top, at zoom 2.
    b.set_backdrop(
        Rc::clone(&scene_of(&b)),
        Rect::new(0, 1, 1, 1),
        (0.0, 1.0),
        2,
    );
    assert_eq!(
        text(&draw(&b), 4, 25, 4, 6),
        ["....", "..##", "..##", "..##", "..##", "...."]
    );
}

/// A half-size backdrop is drawn as at zoom 1, from the same scene pixel,
/// by both renderers.
#[test]
fn a_half_size_backdrop_is_drawn_1_to_1_from_its_origin() {
    let mut scene = buf(4, 2);
    scene.print(1, 1, "X", c(Swatch::Black), c(Swatch::White));
    let scene = Rc::new(scene);
    let mut half = buf(3, 2);
    half.fill_rect(half.bounds(), Cell::see_through(' ', c(Swatch::Black)));
    let mut whole = half.clone();
    let clip = Rect::new(0, 0, 3, 2);
    half.set_backdrop_scaled(
        Rc::clone(&scene),
        clip,
        (3.0, 5.0),
        crate::frame::BackdropScale::Half,
    );
    whole.set_backdrop(scene, clip, (3.0, 5.0), 1);
    let (atlas, bits) = test_font();
    let font = Font::new(&atlas, &bits).unwrap();
    let mut slow = Box::new([0u8; FRAME_BYTES]);
    reference::render(&half, &font, &(), &test_map(), &mut slow);
    assert_eq!(*draw(&half), *draw(&whole));
    assert_eq!(*slow, *draw(&whole));
}

/// The scene of `b`'s backdrop.
fn scene_of(b: &GlyphBuffer) -> Rc<GlyphBuffer> {
    Rc::new(b.backdrop().unwrap().scene().clone())
}

/// A scene's cells, glyphs and sprites away from its corner, in a window
/// away from the screen's, all at zoom 2.
#[test]
fn a_zoomed_scene_draws_everything_in_place() {
    let mut scene = buf(2, 2);
    scene.print(0, 0, "[", c(Swatch::Black), c(Swatch::White));
    scene.set(1, 1, Cell::new(' ', c(Swatch::Black), c(Swatch::Black)));
    scene.add_sprite(Sprite::new(
        picture_id(),
        Rect::new(0, 0, 4, 2),
        Rect::new(8, 0, 4, 2),
        Layer::Over,
    ));
    let mut b = buf(5, 6);
    b.fill_rect(b.bounds(), Cell::see_through(' ', c(Swatch::Black)));
    // The window's top-left is screen pixel (8, 16).
    b.set_backdrop(Rc::new(scene), Rect::new(1, 1, 4, 5), (0.0, 0.0), 2);
    let frame = draw_with(&b, &TestImages { none: false });
    let black = |x, y| !is_white(&frame, x, y);
    // `[`: two pixels wide, all 32 rows tall.
    assert!(black(8, 16) && black(9, 47));
    assert!(!black(10, 30) && !black(8, 48) && !black(7, 30));
    // Scene cell (1, 1): screen 24..40 × 48..80.
    assert!(black(24, 48) && black(39, 79));
    assert!(!black(23, 60) && !black(24, 47) && !black(40, 60) && !black(30, 80));
    // The picture at scene pixel (8, 0), each pixel 2 × 2.
    assert_eq!(
        text(&frame, 24, 16, 8, 5),
        ["..##..##", "..##..##", "##......", "##......", "........"]
    );
}

#[test]
fn what_lies_past_the_screen_is_cut_off() {
    let mut b = GlyphBuffer::with_spec(
        ConsoleSpec::text(100, 32),
        Cell::new(' ', c(Swatch::Black), c(Swatch::Black)),
    );
    b.add_overlay(Overlay::new(
        Rect::new(396, 236, 10, 10),
        c(Swatch::Invert),
        Layer::Over,
    ));
    let frame = draw(&b);
    assert_eq!(text(&frame, 394, 234, 6, 6)[5], "##....");
    assert!(!is_white(&frame, 0, 0));
    // The two unused bytes of each row stay white.
    assert!(frame.chunks(ROW_BYTES).all(|row| row[50..] == [u8::MAX; 2]));
    assert!(!is_white(&frame, 400, 0) && !is_white(&frame, 0, 240));
    assert!(!is_white(&frame, -1, 0) && !is_white(&frame, 0, -1));
}

/// A run of pixels not on a byte boundary, across bytes, clipped at both
/// ends.
#[test]
fn runs_cross_bytes_and_clip() {
    let mut frame = Box::new([u8::MAX; FRAME_BYTES]);
    let mut target = Target {
        frame: &mut frame,
        clip: Clip {
            x0: 5,
            y0: 1,
            x1: 20,
            y1: 3,
        },
    };
    let bits = 0b1011u64 << 60 | 1;
    target.run(1, 3, bits, Pen::Paint(Shade::rows([0; 8])));
    target.run(2, 3, u64::MAX, Pen::Flip);
    target.run(0, 3, u64::MAX, Pen::Paint(Shade::rows([0; 8])));
    target.run(3, 3, u64::MAX, Pen::Paint(Shade::rows([0; 8])));
    target.run(2, -60, u64::MAX, Pen::Flip);
    assert_eq!(
        text(&frame, 0, 0, 24, 4),
        [
            "........................",
            ".....##.................",
            ".....###############....",
            "........................"
        ]
    );
    assert_eq!(widen(0b1000_0001, 1), 0x81 << 56);
    assert_eq!(widen(0b1000_0001, 2), 0xc003 << 48);
    assert_eq!(widen(0b0100_0000, 4), 0x0f << 56);
}

#[test]
fn pictures_behind_a_borrow_are_the_same_pictures() {
    let bits = [0xF0];
    let image = Image::new(8, 1, &bits, None).unwrap_or_else(|| panic!());
    let one = One(image);
    let borrowed: &dyn Images = &one;
    assert_eq!(
        <&dyn Images as Images>::image(&borrowed, picture_id()),
        Some(image)
    );
}

#[test]
fn a_gizmo_draws_its_runs_in_both_renderers() {
    use crate::frame::gizmo::{GizmoItem, GizmoRole, GizmoShape};
    let mut b = buf(1, 1);
    let line = GizmoShape::Line {
        from: (1, 1),
        to: (3, 1),
    };
    b.add_gizmo(GizmoItem::new("t", GizmoRole::Note, line, c(Swatch::Black)));
    let want = ["......", ".###..", "......"];
    assert_eq!(text(&draw(&b), 0, 0, 6, 3), want);
    let (atlas, bits) = test_font();
    let font = Font::new(&atlas, &bits).unwrap();
    let mut slow = Box::new([0u8; FRAME_BYTES]);
    reference::render(&b, &font, &(), &test_map(), &mut slow);
    assert_eq!(text(&slow, 0, 0, 6, 3), want);
}

#[test]
fn the_dots_pattern_is_a_pixel_in_eight_on_staggered_rows() {
    let dots = Shade::from(Pattern::new(Base::Dots));
    for y in 0..8 {
        for x in 0..8 {
            // Black every fourth pixel of every other row, the rows staggered.
            let black = y % 2 == 0 && x % 4 == y % 4;
            assert_eq!(dots.is_white(x, y), !black, "({x}, {y})");
        }
    }
    let inverted = Shade::from(Pattern::new(Base::Dots).inverted());
    assert!(inverted.is_white(0, 0) && !inverted.is_white(1, 0) && !inverted.is_white(0, 1));
}

/// Each swatch is its own role: black with a white edge for glyphs, black
/// that flips for rectangles, the rest plain.
#[test]
fn each_swatch_is_its_role() {
    let map = test_map();
    for swatch in Swatch::ALL {
        let rgb = c(swatch);
        assert_eq!(map.role_of(rgb), Some(swatch.name()));
        assert_eq!(
            map.glyph(rgb).edged,
            swatch == Swatch::BlackEdged,
            "{swatch:?}"
        );
        assert_eq!(map.shape(rgb).flips, swatch == Swatch::Invert, "{swatch:?}");
        assert_eq!(map.glyph(rgb).rows, map.shape(rgb).rows, "{swatch:?}");
        assert_eq!(map.ground(rgb).rows, map.shape(rgb).rows, "{swatch:?}");
    }
}

/// The renderer's own grey (a missing picture, a dimmed one) is
/// [`Base::Dither50`]'s pixels, as the reference draws it.
#[test]
fn the_renderers_grey_is_the_dither50_pattern() {
    assert_eq!(GREY, Shade::from(Pattern::new(Base::Dither50)));
    assert_eq!(WHITE, Shade::from(Pattern::new(Base::White)));
}

/// A help line on a white panel, its words in a black `text_dim` and its
/// key in a white `key` on a black `key_bg`: the reference renderer draws
/// the key's glyph white on black and the word's black on white.
#[test]
fn a_help_lines_key_is_drawn_in_its_key_roles() {
    use crate::frame::color::{EngineColor, KEY, KEY_BG, Palette, tests::engine_def};
    use crate::text::StyledText;
    let mut def = engine_def();
    for (name, rgb) in [
        ("text_dim", [0; 3]),
        ("panel", [255; 3]),
        (KEY, [255; 3]),
        (KEY_BG, [0; 3]),
    ] {
        def.colors.insert(name.to_owned(), rgb);
    }
    let palette = Palette::new::<EngineColor>(&def).unwrap();
    let roles = r#"(roles: {
        "text_dim": (fg: Black), "panel": (fg: White), "key": (fg: White), "key_bg": (fg: Black),
    })"#;
    let map = PatternMapDef::from_source("help@onebit.ron", roles).unwrap();
    let shades = PatternMap::new(palette.iter(), &map);
    let (dim, panel) = (
        palette.engine(EngineColor::TextDim),
        palette.engine(EngineColor::Panel),
    );
    let mut b = GlyphBuffer::with_spec(
        ConsoleSpec::text(50, 15).sized(3, 1),
        Cell::new(' ', dim, panel),
    );
    let mut hint = StyledText::new();
    hint.push_key("X").push_plain(" X");
    b.print_styled(0, 0, &hint, palette.text_colors_on(dim, panel));
    let (atlas, bits) = test_font();
    let font = Font::new(&atlas, &bits).unwrap();
    let mut frame = Box::new([0u8; FRAME_BYTES]);
    reference::render(&b, &font, &(), &shades, &mut frame);
    // The key's X (columns 3-4, rows 6-7 of its cell) white on black.
    assert_eq!(
        text(&frame, 0, 5, 8, 4),
        ["########", "###..###", "###..###", "########"]
    );
    // The word's X black on white.
    assert_eq!(
        text(&frame, 16, 5, 8, 4),
        ["........", "...##...", "...##...", "........"]
    );
    // The space between them is the panel's.
    assert_eq!(text(&frame, 8, 5, 8, 1), ["........"]);
}

/// The tests' proportional font's page as its one-bit picture: each
/// glyph's rectangle white and drawn.
struct FontPage(Vec<u8>);

impl Images for FontPage {
    fn image(&self, id: ImageId) -> Option<Image<'_>> {
        let page = crate::frame::text::test_font::face().pages[0];
        let (w, h) = crate::frame::text::test_font::PAGE_SIZE;
        (id == page)
            .then(|| Image::new(w, h, &self.0, Some(&self.0)))
            .flatten()
    }
}

/// A text run drawn by the one-bit renderer: `AV` (its `V` kerned a pixel
/// closer, so the two boxes touch) white, from (2, 2), on a grey ground,
/// with a black outline one pixel all round.
#[test]
fn an_outlined_run_draws_its_glyphs_and_its_outline() {
    use crate::frame::text::{TextStyle, test_font};
    let mut b = buf(2, 1);
    b.fill_rect(
        b.bounds(),
        Cell::new(' ', c(Swatch::Black), c(Swatch::Grey)),
    );
    let face = test_font::face();
    let (_, id) = test_font::fonts();
    let mut style = TextStyle::new(id);
    style.color = Some(c(Swatch::White));
    style.outline = Some(c(Swatch::Black));
    assert!(b.add_text(&face, "AV", (2, 2), &style).is_some());
    let frame = draw_with(&b, &FontPage(test_font::page_bits()));
    // Both 4 × 6 boxes: x 2 to 9, y 2 to 7.
    let glyph = |x: i32, y: i32| (2..10).contains(&x) && (2..8).contains(&y);
    let outline = |x: i32, y: i32| (1..11).contains(&x) && (1..9).contains(&y);
    let expected: Vec<String> = (0..10)
        .map(|y| {
            (0..12)
                .map(|x| match (glyph(x, y), outline(x, y)) {
                    (true, _) => '.',
                    (false, true) => '#',
                    // The grey checker.
                    _ if (x + y) % 2 == 0 => '#',
                    _ => '.',
                })
                .collect()
        })
        .collect();
    assert_eq!(text(&frame, 0, 0, 12, 10), expected);
}

/// A frame of grey cells, a black `X` on a white one and a black one at
/// its top-left, and a black rectangle, under `veil`.
fn veiled(veil: Option<crate::frame::Veil>) -> GlyphBuffer {
    let mut b = buf(50, 15);
    b.fill_rect(
        b.bounds(),
        Cell::new(' ', c(Swatch::Black), c(Swatch::Grey)),
    );
    b.set(0, 0, Cell::new('X', c(Swatch::Black), c(Swatch::White)));
    b.set(1, 0, Cell::new(' ', c(Swatch::Black), c(Swatch::Black)));
    b.add_overlay(Overlay::new(
        Rect::new(9, 3, 5, 4),
        c(Swatch::Black),
        Layer::Over,
    ));
    b.set_veil(veil);
    b
}

/// The frame's veil (ADR-0230) dithers in the Bayer order sprites fade
/// in, in both renderers alike; at alpha 0 it is no veil.
#[test]
fn a_veil_dithers_alike_in_both_renderers() {
    use crate::frame::Veil;
    let (atlas, bits) = test_font();
    let font = Font::new(&atlas, &bits).unwrap();
    let plain = draw(&veiled(None));
    for swatch in [Swatch::Black, Swatch::White, Swatch::Invert] {
        for alpha in [0, 64, 128, 255] {
            let b = veiled(Some(Veil::new(c(swatch), alpha)));
            let fast = draw(&b);
            let mut slow = Box::new([0u8; FRAME_BYTES]);
            reference::render(&b, &font, &(), &test_map(), &mut slow);
            assert_eq!(*fast, *slow, "{swatch:?} at {alpha}");
            assert_eq!(*fast == *plain, alpha == 0, "{swatch:?} at {alpha}");
        }
    }
    let full = draw(&veiled(Some(Veil::new(c(Swatch::Black), 255))));
    assert!(
        full.chunks(ROW_BYTES)
            .all(|row| row[..50].iter().all(|&b| b == 0))
    );
}

/// A frame whose veil changed is drawn again whole.
#[test]
fn a_changed_veil_redraws_the_whole_screen() {
    use crate::frame::Veil;
    let (atlas, bits) = test_font();
    let font = Font::new(&atlas, &bits).unwrap();
    let old = veiled(None);
    let new = veiled(Some(Veil::new(c(Swatch::White), 128)));
    let mut frame = draw(&old);
    render_changed(&old, &new, &font, &(), &test_map(), &mut frame);
    assert_eq!(*frame, *draw(&new));
}

/// The pixels of the frame's top-left under a black and a white veil at
/// alpha 128.
#[test]
fn a_black_and_a_white_veil_at_half() {
    use crate::frame::Veil;
    let pixels = |swatch| {
        let frame = draw(&veiled(Some(Veil::new(c(swatch), 128))));
        text(&frame, 0, 0, 16, 8).join("\n")
    };
    insta::assert_snapshot!(format!(
        "black\n{}\n\nwhite\n{}",
        pixels(Swatch::Black),
        pixels(Swatch::White)
    ));
}

/// A veil is dithered inside the clip only, its first and last bytes in
/// part; an empty clip is left alone, whatever the alpha.
#[test]
fn a_veil_dithers_only_inside_its_clip() {
    let mut frame = Box::new([u8::MAX; FRAME_BYTES]);
    let black = Pen::Paint(Shade::rows([0; 8]));
    let mut target = Target {
        frame: &mut frame,
        clip: Clip {
            x0: 3,
            y0: 1,
            x1: 13,
            y1: 2,
        },
    };
    target.dither(black, u8::MAX);
    assert_eq!(
        text(&frame, 0, 0, 16, 3),
        ["................", "...##########...", "................"]
    );
    let before = frame.clone();
    let mut target = Target {
        frame: &mut frame,
        clip: Clip {
            x0: 0,
            y0: 5,
            x1: WIDTH,
            y1: 2,
        },
    };
    target.dither(black, u8::MAX);
    assert_eq!(frame, before);
}

#[test]
fn a_sprite_that_reads_a_mask_isnt_drawn_and_one_that_makes_one_is() {
    use crate::frame::glyph_buffer::{MaskId, Masking};
    let mask = MaskId::new(0).unwrap();
    let grey = sprite_frame(|s| s.painted(Paint::Solid(c(Swatch::Grey))), false);
    let plain = sprite_frame(|s| s, false);
    let edits: [fn(Sprite) -> Sprite; 2] = [
        |s| s.masked(Masking::Inside(MaskId::new(0).unwrap())),
        |s| s.masked(Masking::Edge(MaskId::new(0).unwrap(), 1)),
    ];
    for edit in edits {
        // The cell's grey, as if no sprite were there.
        let none = sprite_frame(|s| edit(s.painted(Paint::Solid(c(Swatch::Grey)))), false);
        assert_eq!(none, grey);
        assert_ne!(sprite_frame(edit, false), plain);
    }
    assert_eq!(
        sprite_frame(|s| s.masked(Masking::Marks(mask)), false),
        plain
    );
}

/// Added, a sprite draws only its white pixels, and its black ones leave
/// the cell's grey; multiplied, only its black ones. Tinted, it is its
/// image, as one-bit has no colours.
#[test]
fn an_added_sprite_lightens_and_a_multiplied_one_darkens() {
    let grey = ["#.#.#.#.", ".#.#.#.#", "#.#.#.#.", ".#.#.#.#"];
    assert_eq!(sprite_frame(|s| s.blended(Blend::Add), false), {
        // White over the grey at the picture's white pixels (0, 2 of row 0).
        ["..#...#.", "...#...#", grey[2], grey[3]]
    });
    assert_eq!(
        sprite_frame(|s| s.blended(Blend::Multiply), false),
        ["#.###.##", ".###.###", "###.#.#.", "##.#.#.#"]
    );
    // Added black, or multiplied white, leaves the frame as it was.
    let black = |s: Sprite| s.painted(Paint::Solid(c(Swatch::Black)));
    let white = |s: Sprite| s.painted(Paint::Solid(c(Swatch::White)));
    assert_eq!(sprite_frame(|s| black(s).blended(Blend::Add), false), grey);
    assert_eq!(
        sprite_frame(|s| white(s).blended(Blend::Multiply), false),
        grey
    );
    let tint = Paint::Tinted(Rgb::new(200, 60, 30));
    assert_eq!(
        sprite_frame(|s| s.painted(tint), false),
        sprite_frame(|s| s, false)
    );
}

/// A rectangle of `swatch` over a cell of `under`, at `opacity` and
/// `blend`, in both renderers, which agree.
fn rect_frame(under: Swatch, swatch: Swatch, (opacity, blend): (u8, Blend)) -> Vec<String> {
    let mut b = buf(1, 1);
    b.fill_rect(b.bounds(), Cell::new(' ', c(Swatch::Black), c(under)));
    let rect = Overlay::new(Rect::new(0, 0, 8, 4), c(swatch), Layer::Over);
    b.add_overlay(rect.with_opacity(opacity).blended(blend));
    let fast = draw(&b);
    let (def, bits) = test_font();
    let font = Font::new(&def, &bits).unwrap();
    let mut slow = Box::new([0; FRAME_BYTES]);
    reference::render(&b, &font, &(), &test_map(), &mut slow);
    assert_eq!(*fast, *slow);
    text(&fast, 0, 0, 8, 4)
}

/// A rectangle at opacity 128 dithers as a sprite at 128 does; added, it
/// draws only its white pixels, multiplied only its black ones.
#[test]
fn a_rectangles_opacity_dithers_and_its_blend_lightens_or_darkens() {
    let half = rect_frame(Swatch::White, Swatch::Black, (128, Blend::Alpha));
    for (y, row) in (0..).zip(&half) {
        for (x, pixel) in (0..).zip(row.chars()) {
            assert_eq!(pixel == '#', shows(128, x, y), "({x}, {y})");
        }
    }
    let solid = rect_frame(Swatch::White, Swatch::Black, (u8::MAX, Blend::Alpha));
    assert!(solid.iter().all(|row| row == "########"));
    let grey = rect_frame(Swatch::Grey, Swatch::Grey, (0, Blend::Alpha));
    assert_eq!(
        rect_frame(Swatch::Grey, Swatch::Black, (u8::MAX, Blend::Add)),
        grey
    );
    assert_eq!(
        rect_frame(Swatch::Grey, Swatch::White, (u8::MAX, Blend::Multiply)),
        grey
    );
    let white = rect_frame(Swatch::Grey, Swatch::White, (u8::MAX, Blend::Add));
    assert!(white.iter().all(|row| row == "........"));
    let black = rect_frame(Swatch::Grey, Swatch::Black, (u8::MAX, Blend::Multiply));
    assert!(black.iter().all(|row| row == "########"));
    // Added at half: the grey, lightened where it shows.
    let faint = rect_frame(Swatch::Grey, Swatch::White, (128, Blend::Add));
    for (y, (row, under)) in (0..).zip(faint.iter().zip(&grey)) {
        for (x, (pixel, was)) in (0..).zip(row.chars().zip(under.chars())) {
            let want = if shows(128, x, y) { '.' } else { was };
            assert_eq!(pixel, want, "({x}, {y})");
        }
    }
}

/// A frame of white cells with a black block at cell `(1, 1)`, shaken by
/// `(dx, dy)` pixels.
fn shaken(dx: i32, dy: i32) -> GlyphBuffer {
    let mut b = buf(50, 15);
    b.set(1, 1, Cell::new(' ', c(Swatch::Black), c(Swatch::Black)));
    b.set_shake(dx, dy);
    b
}

/// A shaken frame is drawn moved by whole pixels, the edge it leaves bare
/// in the white ground, alike in both renderers, under an invert veil too.
#[test]
fn a_shaken_frame_moves_alike_in_both_renderers() {
    use crate::frame::Veil;
    let (atlas, bits) = test_font();
    let font = Font::new(&atlas, &bits).unwrap();
    // The block at (8, 16) moves to (5, 18); the frame's first two rows
    // are left white.
    let moved = draw(&shaken(-3, 2));
    let (line, block) = ("..........", ".########.");
    assert_eq!(text(&moved, 4, 17, 10, 3), [line, block, block]);
    assert_eq!(text(&moved, 4, 33, 10, 3), [block, line, line]);
    assert_eq!(text(&moved, 0, 0, 50, 2), [".".repeat(50), ".".repeat(50)]);
    for (dx, dy) in [(0, 0), (-3, 2), (5, -7), (400, 0)] {
        for veil in [None, Some(Veil::new(c(Swatch::Invert), 128))] {
            let mut b = shaken(dx, dy);
            b.set_veil(veil);
            let mut slow = Box::new([0u8; FRAME_BYTES]);
            reference::render(&b, &font, &(), &test_map(), &mut slow);
            assert_eq!(*draw(&b), *slow, "{dx},{dy} {veil:?}");
        }
    }
    // A full invert veil flips every pixel of the moved frame.
    let mut b = shaken(-3, 2);
    b.set_veil(Some(Veil::new(c(Swatch::Invert), 255)));
    let flipped = draw(&b);
    let (line, block) = ("##########", "#........#");
    assert_eq!(text(&flipped, 4, 33, 10, 3), [block, line, line]);
}

/// A frame whose shake changed is drawn again whole; one with the same
/// shake only where it changed, moved alike.
#[test]
fn a_changed_shake_redraws_the_whole_screen() {
    let (atlas, bits) = test_font();
    let font = Font::new(&atlas, &bits).unwrap();
    let old = shaken(0, 0);
    let new = shaken(3, -1);
    let mut frame = draw(&old);
    render_changed(&old, &new, &font, &(), &test_map(), &mut frame);
    assert_eq!(*frame, *draw(&new));
    let mut changed = new.clone();
    changed.set(4, 2, Cell::new('X', c(Swatch::Black), c(Swatch::White)));
    render_changed(&new, &changed, &font, &(), &test_map(), &mut frame);
    assert_eq!(*frame, *draw(&changed));
}
