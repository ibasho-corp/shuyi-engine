use alloc::collections::BTreeMap;
use alloc::rc::Rc;

use proptest::prelude::*;
use shuyi_assets::image::{ImageInfo, ImageTable};
use shuyi_assets::lighting::Light;

use super::*;
use crate::frame::painted::PaintedId;
use crate::frame::{Cell, Overlay, Rect};

/// The test card's path in the image table.
const TEST_CARD_PATH: &str = "images/test_card.png";

/// The console background in these tests.
const CLEAR: Rgb = Rgb::new(16, 16, 16);

/// A 24×16 atlas of three 8×16 cells: ' ', then 'A' (a solid 4×4 block
/// in its top-left corner) and the fallback '?' (its left column), as
/// `frame-png`'s tests have it.
fn tiny_atlas() -> (FontAtlasDef, Image) {
    let def = FontAtlasDef::new(
        8,
        16,
        BTreeMap::from([(' ', 0), ('A', 1), (FALLBACK_GLYPH, 2)]),
        3,
    );
    let mut rgba = vec![0; 24 * 16 * 4];
    let mut set = |x: usize, y: usize| rgba[(y * 24 + x) * 4..][..4].copy_from_slice(&[255; 4]);
    for y in 0..4 {
        for x in 8..12 {
            set(x, y);
        }
    }
    for y in 0..16 {
        set(16, y);
    }
    let image = Image {
        width: 24,
        height: 16,
        rgba,
    };
    (def, image)
}

/// A painter with the tiny atlas and the test card, if `with_card`, and
/// the table that names the card.
fn painter(with_card: bool) -> (Painter, ImageTable) {
    let (atlas, atlas_image) = tiny_atlas();
    let size = ImageInfo::new(test_card::SIZE, test_card::SIZE);
    let table = ImageTable::new([(TEST_CARD_PATH, size)].into());
    let card = Image {
        width: test_card::SIZE,
        height: test_card::SIZE,
        rgba: test_card::pixels(),
    };
    let id = table.id(TEST_CARD_PATH).unwrap();
    let images = if with_card {
        BTreeMap::from([(id, card)])
    } else {
        BTreeMap::new()
    };
    (Painter::new(atlas, atlas_image, images, CLEAR), table)
}

/// 2 × 1 cells: the test card over both, `Under`, and a red `Over`
/// rectangle at `(x, 0)`, 2 × 2.
fn card_frame(table: &ImageTable, x: i32) -> GlyphBuffer {
    let mut buf = GlyphBuffer::new(2, 1, Cell::new(' ', CLEAR, CLEAR));
    let card = table.id(TEST_CARD_PATH).unwrap();
    let full = Rect::new(0, 0, 16, 16);
    buf.add_sprite(Sprite::new(card, full, full, Layer::Under));
    let red = Overlay::new(Rect::new(x, 0, 2, 2), Rgb::new(255, 0, 0), Layer::Over);
    buf.add_overlay(red);
    buf
}

#[test]
fn a_rectangle_over_the_test_card_at_scale_2() {
    let (painter, table) = painter(true);
    let image = painter.render(&card_frame(&table, 0), 2);
    assert_eq!((image.width, image.height), (32, 32));
    let [red, green, blue, yellow] = test_card::QUADRANTS;
    for ((x, y), want) in [
        // The rectangle, over the card's border.
        ((0, 0), [255, 0, 0, 255]),
        ((3, 3), [255, 0, 0, 255]),
        // The border beside it, and each quadrant, each console pixel 2 × 2.
        ((4, 0), test_card::BORDER),
        ((4, 4), red),
        ((15, 15), red),
        ((16, 2), green),
        ((2, 16), blue),
        ((29, 29), yellow),
        ((31, 31), test_card::BORDER),
    ] {
        assert_eq!(image.pixel(x, y), Some(want), "({x}, {y})");
    }
}

#[test]
fn a_missing_glyph_and_a_missing_image_draw_in_the_missing_colour() {
    let (painter, table) = painter(false);
    let mut buf = card_frame(&table, 20);
    buf.set(1, 0, Cell::new('Z', Rgb::new(1, 2, 3), CLEAR));
    let image = painter.render(&buf, 1);
    let Rgb { r, g, b } = MISSING_COLOR;
    // The card isn't there, so its rectangle is; the fallback glyph's
    // column (cell 1's left) is in it too.
    assert_eq!(image.pixel(5, 5), Some([r, g, b, 255]));
    assert_eq!(image.pixel(8, 7), Some([r, g, b, 255]));
}

/// 3×2 cells: an 'A' on a blue cell, a white one on a green cell below
/// right, a glyph the atlas lacks, a green
/// `Under` line through the 'A', a red `Over` dot on it, a white `Over`
/// square, and the test card, flipped, half-opaque and clipped to its
/// middle-top 8×8, over the bottom row.
fn hand_checked_frame(table: &ImageTable) -> GlyphBuffer {
    let mut buf = GlyphBuffer::new(3, 2, Cell::new(' ', CLEAR, CLEAR));
    buf.set(
        0,
        0,
        Cell::new('A', Rgb::new(200, 100, 50), Rgb::new(0, 0, 128)),
    );
    buf.set(1, 0, Cell::new('Z', Rgb::new(1, 2, 3), CLEAR));
    buf.set(
        2,
        1,
        Cell::new('A', Rgb::new(255, 255, 255), Rgb::new(0, 128, 0)),
    );
    let under = Overlay::new(Rect::new(0, 2, 8, 1), Rgb::new(0, 255, 0), Layer::Under);
    buf.add_overlay(under);
    buf.add_overlay(Overlay::new(
        Rect::new(3, 3, 1, 1),
        Rgb::new(255, 0, 0),
        Layer::Over,
    ));
    buf.add_overlay(Overlay::new(
        Rect::new(20, 0, 2, 2),
        Rgb::new(255, 255, 255),
        Layer::Over,
    ));
    let card = table.id(TEST_CARD_PATH).unwrap();
    let dest = Rect::new(0, 16, 16, 16);
    let mut sprite = Sprite::new(card, Rect::new(0, 0, 16, 16), dest, Layer::Over);
    sprite.clip = Rect::new(4, 16, 8, 8);
    sprite.flip_x = true;
    sprite.opacity = 128;
    buf.add_sprite(sprite);
    buf
}

/// Pixels of the hand-checked frame at scale 1, worked out by hand.
const EXPECTED: [((u32, u32), [u8; 3]); 17] = [
    // The 'A': its block in fg, the rest of the cell its bg.
    ((0, 0), [200, 100, 50]),
    ((2, 1), [200, 100, 50]),
    ((5, 5), [0, 0, 128]),
    ((16, 16), [255, 255, 255]),
    ((21, 20), [0, 128, 0]),
    // The `Under` line shows only beside the glyph.
    ((0, 2), [200, 100, 50]),
    ((5, 2), [0, 255, 0]),
    // The `Over` dot covers the glyph.
    ((3, 3), [255, 0, 0]),
    ((20, 1), [255, 255, 255]),
    // The missing 'Z' draws the fallback glyph in magenta.
    ((8, 7), [255, 0, 255]),
    ((9, 7), [16, 16, 16]),
    // The sprite, flipped: its left shows the card's right (green), its
    // right the card's left (red); 128/255 over the clear colour.
    ((4, 17), [34, 93, 42]),
    ((11, 17), [110, 34, 34]),
    ((6, 16), [136, 136, 136]),
    // Clipped: nothing beside or below the clip.
    ((3, 17), [16, 16, 16]),
    ((12, 17), [16, 16, 16]),
    ((6, 24), [16, 16, 16]),
];

#[test]
fn matches_a_hand_checked_frame() {
    let (painter, table) = painter(true);
    let buf = hand_checked_frame(&table);
    for scale in [1, 2] {
        let image = painter.render(&buf, scale);
        assert_eq!((image.width, image.height), (24 * scale, 32 * scale));
        for ((x, y), [r, g, b]) in EXPECTED {
            // Every pixel of the console pixel's square.
            for (dx, dy) in [(0, 0), (scale - 1, scale - 1)] {
                let at = (x * scale + dx, y * scale + dy);
                assert_eq!(
                    image.pixel(at.0, at.1),
                    Some([r, g, b, 255]),
                    "({x}, {y}) at scale {scale}"
                );
            }
        }
    }
}

#[test]
fn an_unflipped_solid_sprite_shows_the_card_as_is() {
    let (painter, table) = painter(true);
    let mut buf = GlyphBuffer::new(2, 1, Cell::new(' ', CLEAR, CLEAR));
    let card = table.id(TEST_CARD_PATH).unwrap();
    let full = Rect::new(0, 0, 16, 16);
    buf.add_sprite(Sprite::new(card, full, full, Layer::Under));
    let image = painter.render(&buf, 1);
    for y in 0..16 {
        for x in 0..16 {
            let want = test_card::pixels()[((y * 16 + x) * 4) as usize..][..4].to_vec();
            assert_eq!(image.pixel(x, y).unwrap().to_vec(), want, "({x}, {y})");
        }
    }
}

#[test]
fn a_painted_sprite_is_one_colour_or_dimmed_where_the_image_is_solid() {
    let (painter, table) = painter(true);
    let card = table.id(TEST_CARD_PATH).unwrap();
    let full = Rect::new(0, 0, 16, 16);
    let render = |paint, opacity| {
        let mut buf = GlyphBuffer::new(2, 1, Cell::new(' ', CLEAR, CLEAR));
        let mut sprite = Sprite::new(card, full, full, Layer::Over).painted(paint);
        sprite.opacity = opacity;
        buf.add_sprite(sprite);
        painter.render(&buf, 1)
    };
    // The card: a white border, then a red quadrant from (1, 1).
    let [red, ..] = test_card::QUADRANTS;
    let red = Rgb::new(red[0], red[1], red[2]);
    let white = Rgb::new(255, 255, 255);
    let rgba = |c: Rgb| Some([c.r, c.g, c.b, 255]);
    // One colour everywhere, whatever the image's.
    let blue = Rgb::new(10, 20, 200);
    let solid = render(Paint::Solid(blue), 255);
    assert_eq!(solid.pixel(0, 0), rgba(blue));
    assert_eq!(solid.pixel(1, 1), rgba(blue));
    assert_eq!(solid.pixel(14, 14), rgba(blue));
    // Half see-through: half way from the clear colour (16) to it.
    let half = render(Paint::Solid(blue), 128);
    assert_eq!(half.pixel(1, 1), Some([13, 18, 108, 255]));
    // Dimmed: each pixel grey and darker, by its own colour.
    let dimmed = render(Paint::Dimmed, 255);
    assert_eq!(dimmed.pixel(0, 0), rgba(white.dimmed()));
    assert_eq!(dimmed.pixel(1, 1), rgba(red.dimmed()));
    assert_ne!(red.dimmed(), red);
    // Shaded: each pixel as it is in the light (game ADR-0058).
    let dusk = Light::new(0.35, [0.62, 0.56, 0.46]);
    let shaded = render(Paint::Shaded(dusk), 255);
    assert_eq!(shaded.pixel(0, 0), Some([158, 143, 117, 255]));
    assert_eq!(shaded.pixel(1, 1), rgba(Paint::Shaded(dusk).apply(red)));
    assert_ne!(Paint::Shaded(dusk).apply(red), red);
    // The image's own colours, as before.
    let plain = render(Paint::Image, 255);
    assert_eq!(plain.pixel(1, 1), rgba(red));
}

/// A darkened sprite (game ADR-0075) is its colours times its brightness, after
/// its paint, and as solid as before: nothing under it shows through.
#[test]
fn a_darkened_sprite_is_darker_not_see_through() {
    let (painter, table) = painter(true);
    let card = table.id(TEST_CARD_PATH).unwrap();
    let full = Rect::new(0, 0, 16, 16);
    let render = |paint, brightness| {
        let mut buf = GlyphBuffer::new(2, 1, Cell::new(' ', CLEAR, CLEAR));
        let mut sprite = Sprite::new(card, full, full, Layer::Over).painted(paint);
        sprite.brightness = brightness;
        buf.add_sprite(sprite);
        painter.render(&buf, 1)
    };
    let [red, ..] = test_card::QUADRANTS;
    let red = Rgb::new(red[0], red[1], red[2]);
    let rgba = |c: Rgb| Some([c.r, c.g, c.b, 255]);
    let dark = render(Paint::Image, 102);
    assert_eq!(dark.pixel(1, 1), rgba(red.scale(0.4)));
    assert_eq!(dark.pixel(0, 0), rgba(Rgb::new(102, 102, 102)));
    let blue = Rgb::new(10, 20, 200);
    let solid = render(Paint::Solid(blue), 102);
    assert_eq!(solid.pixel(1, 1), rgba(blue.scale(0.4)));
    // Black where it shows; full brightness as it is.
    assert_eq!(render(Paint::Image, 0).pixel(1, 1), rgba(Rgb::new(0, 0, 0)));
    assert_eq!(render(Paint::Image, 255).pixel(1, 1), rgba(red));
}

const RED: Rgb = Rgb::new(200, 0, 0);
const BLUE: Rgb = Rgb::new(0, 0, 128);
const GREEN: Rgb = Rgb::new(0, 128, 0);
const WHITE: Rgb = Rgb::new(255, 255, 255);

/// A 6×3-cell console over a 2×1-cell scene (a red 'A' on blue, then a
/// green cell with a white `Over` dot at scene pixel (9, 1)). The scene
/// shows at 2× from scene pixel `origin` through the window of cells
/// (1, 1) to (4, 2): console pixels 8..40 × 16..48. In the window, cell
/// (2, 1) holds a white 'A' with no background and cell (4, 2) is solid,
/// in the clear colour.
fn backdrop_frame(origin: (f32, f32)) -> GlyphBuffer {
    let mut scene = GlyphBuffer::new(2, 1, Cell::new(' ', CLEAR, GREEN));
    scene.set(0, 0, Cell::new('A', RED, BLUE));
    scene.add_overlay(Overlay::new(Rect::new(9, 1, 1, 1), WHITE, Layer::Over));
    let mut buf = GlyphBuffer::new(6, 3, Cell::new(' ', CLEAR, CLEAR));
    let window = Rect::new(1, 1, 4, 2);
    buf.fill_rect(window, Cell::see_through(' ', CLEAR));
    buf.set_backdrop(Rc::new(scene), window, origin, 2);
    buf.print_fg(2, 1, "A", WHITE);
    buf.set(4, 2, Cell::new(' ', CLEAR, CLEAR));
    buf
}

/// Pixels of [`backdrop_frame`] from origin (2, 1) at scale 1, worked out
/// by hand: scene pixel (sx, sy) is the 2×2 square at
/// (8 + (sx − 2) × 2, 16 + (sy − 1) × 2).
const BACKDROP_EXPECTED: [((u32, u32), Rgb); 16] = [
    // The scene's 'A' block (scene x and y under 4), then its cell's bg.
    ((8, 16), RED),
    ((11, 16), RED),
    ((12, 16), BLUE),
    ((10, 45), BLUE),
    // The console's own 'A' over the scene, and the scene beside it.
    ((16, 16), WHITE),
    ((19, 19), WHITE),
    ((20, 16), GREEN),
    // The scene's dot, scaled with it.
    ((22, 16), WHITE),
    ((23, 17), WHITE),
    ((22, 18), GREEN),
    // Clipped to the window: nothing left of or above it.
    ((7, 16), CLEAR),
    ((8, 15), CLEAR),
    // Past the scene's right and bottom edges: the clear colour.
    ((35, 16), GREEN),
    ((36, 16), CLEAR),
    ((10, 46), CLEAR),
    // The solid cell hides the scene, though it is in the clear colour.
    ((33, 33), CLEAR),
];

#[test]
fn a_backdrop_is_scaled_shifted_and_clipped_behind_the_see_through_cells() {
    let (painter, _) = painter(false);
    let buf = backdrop_frame((2.0, 1.0));
    for scale in [1, 2, 3] {
        let image = painter.render(&buf, scale);
        assert_eq!((image.width, image.height), (48 * scale, 48 * scale));
        for ((x, y), Rgb { r, g, b }) in BACKDROP_EXPECTED {
            for (dx, dy) in [(0, 0), (scale - 1, scale - 1)] {
                let at = (x * scale + dx, y * scale + dy);
                assert_eq!(
                    image.pixel(at.0, at.1),
                    Some([r, g, b, 255]),
                    "({x}, {y}) at scale {scale}"
                );
            }
        }
        // Beside the solid cell the scene still shows.
        let Rgb { r, g, b } = GREEN;
        assert_eq!(image.pixel(31 * scale, 33 * scale), Some([r, g, b, 255]));
    }
}

#[test]
fn half_a_scene_pixel_pans_by_one_window_pixel() {
    let (painter, _) = painter(false);
    let at = |origin, x| painter.render(&backdrop_frame(origin), 1).pixel(x, 16);
    let px = |Rgb { r, g, b }: Rgb| Some([r, g, b, 255]);
    // From (2, 1) the block ends before window pixel 12; from (2.5, 1),
    // one pixel sooner; from (3, 1), two.
    assert_eq!((at((2.0, 1.0), 10), at((2.0, 1.0), 11)), (px(RED), px(RED)));
    assert_eq!(
        (at((2.5, 1.0), 10), at((2.5, 1.0), 11)),
        (px(RED), px(BLUE))
    );
    assert_eq!((at((3.0, 1.0), 9), at((3.0, 1.0), 10)), (px(RED), px(BLUE)));
    // At 2 × 2 a quarter of a scene pixel is a window pixel.
    let at2 = |origin, x| painter.render(&backdrop_frame(origin), 2).pixel(x, 32);
    assert_eq!(
        (at2((2.0, 1.0), 23), at2((2.0, 1.0), 24)),
        (px(RED), px(BLUE))
    );
    assert_eq!(
        (at2((2.25, 1.0), 22), at2((2.25, 1.0), 23)),
        (px(RED), px(BLUE))
    );
    // A window that starts before the scene shows the clear colour first.
    assert_eq!(at((-1.0, 1.0), 9), px(CLEAR));
    assert_eq!(at((-1.0, 1.0), 10), px(RED));
}

#[test]
fn a_one_bit_frame_becomes_a_black_and_white_picture() {
    let mut frame = Box::new([0u8; onebit::FRAME_BYTES]);
    frame[0] = 0b0100_0000;
    let picture = one_bit_picture(&frame, 2);
    assert_eq!((picture.width, picture.height), (800, 480));
    assert_eq!(picture.pixel(0, 0), Some([0, 0, 0, 255]));
    assert_eq!(picture.pixel(2, 1), Some([255; 4]));
    assert_eq!(picture.pixel(3, 1), Some([255; 4]));
    assert_eq!(picture.pixel(4, 0), Some([0, 0, 0, 255]));
    assert_eq!(picture.pixel(2, 2), Some([0, 0, 0, 255]));
}

#[test]
fn a_filled_picture_is_one_colour_and_pixels_off_it_are_none() {
    let image = Image::filled(3, 2, Rgb::new(1, 2, 3));
    assert_eq!(image.rgba.len(), 3 * 2 * 4);
    for (x, y) in [(0, 0), (2, 1), (1, 0)] {
        assert_eq!(image.pixel(x, y), Some([1, 2, 3, 255]));
    }
    assert_eq!(image.pixel(3, 0), None);
    assert_eq!(image.pixel(0, 2), None);
    assert_eq!(Image::filled(0, 0, CLEAR).rgba, Vec::<u8>::new());
}

#[test]
fn empty_pictures_and_pixels_off_the_picture_are_harmless() {
    for (width, height) in [(0, 0), (0, 3), (3, 0)] {
        let empty = Image {
            width,
            height,
            rgba: Vec::new(),
        };
        assert_eq!(texel(&empty, 1, 1), [0; 4]);
    }
    let mut image = Image {
        width: 2,
        height: 2,
        rgba: vec![7; 16],
    };
    for (x, y) in [(-1, 0), (0, -1), (2, 0), (0, 2)] {
        blend(&mut image, x, y, WHITE, u8::MAX);
    }
    assert_eq!(image.rgba, vec![7; 16]);
    // Texels clamp to the picture's edge.
    blend(&mut image, 1, 1, WHITE, u8::MAX);
    assert_eq!(texel(&image, 5, 5), [255, 255, 255, 255]);
    assert_eq!(texel(&image, -5, -5), [7; 4]);
    assert_eq!(image.pixel(2, 0), None);
}

#[test]
fn the_image_formats_picture_is_a_painter_image() {
    // Built by its own path, as a `Formats` registry decodes it.
    let mut decoded = shuyi_assets::image::Image::filled(2, 1, [10, 20, 30, 255]);
    decoded.rgba[4..8].copy_from_slice(&[40, 50, 60, 255]);
    let table = ImageTable::new([("decoded.png", decoded.info())].into());
    let id = table.id("decoded.png").unwrap();
    let (atlas, atlas_image) = tiny_atlas();
    let painter = Painter::new(atlas, atlas_image, BTreeMap::from([(id, decoded)]), CLEAR);
    let frame = frame_with(|buf| {
        buf.add_sprite(Sprite::new(
            id,
            Rect::new(0, 0, 2, 1),
            Rect::new(0, 0, 2, 1),
            Layer::Under,
        ));
    });
    let picture: shuyi_assets::image::Image = painter.render(&frame, 1);
    assert_eq!(picture.pixel(0, 0), Some([10, 20, 30, 255]));
    assert_eq!(picture.pixel(1, 0), Some([40, 50, 60, 255]));
}

/// A 3 × 2 picture of a few colours, with alpha 255.
fn picture() -> Image {
    let mut image = Image::filled(3, 2, Rgb::new(100, 150, 200));
    image.rgba[4..8].copy_from_slice(&[0, 255, 10, 255]);
    image
}

/// `image` with channel `c` of pixel `(x, y)` moved up by `by`.
fn nudged(image: &Image, (x, y): (u32, u32), c: usize, by: u8) -> Image {
    let mut out = image.clone();
    out.rgba[(y * image.width + x) as usize * 4 + c] += by;
    out
}

#[test]
fn a_picture_compared_with_itself_passes() {
    let image = picture();
    let same = compare(&image, &image, Tolerance::default());
    assert!(same.same_size);
    assert_eq!((same.over, same.worst, same.first), (0, 0, None));
    assert!(same.passes());
    // The diff is the reference, darker by half.
    assert_eq!(same.diff.pixel(0, 0), Some([50, 75, 100, 255]));
    assert_eq!(same.diff.pixel(1, 0), Some([0, 127, 5, 255]));
}

#[test]
fn one_pixel_past_the_channel_tolerance_is_over() {
    let reference = picture();
    let tolerance = Tolerance::default();
    let window = nudged(&reference, (2, 1), 1, tolerance.channel + 1);
    let found = compare(&window, &reference, tolerance);
    assert_eq!(
        (found.over, found.worst, found.first),
        (1, tolerance.channel + 1, Some((2, 1)))
    );
    let Rgb { r, g, b } = MISSING_COLOR;
    assert_eq!(found.diff.pixel(2, 1), Some([r, g, b, 255]));
    assert_eq!(found.diff.pixel(1, 1), Some([50, 75, 100, 255]));
    assert!(!found.passes());
    assert!(
        compare(
            &window,
            &reference,
            Tolerance::new(tolerance.channel).with_pixels(1)
        )
        .passes()
    );
}

#[test]
fn exactly_the_channel_tolerance_and_alpha_alone_are_not_over() {
    let reference = picture();
    let tolerance = Tolerance::new(4);
    let window = nudged(&reference, (0, 0), 2, 4);
    let found = compare(&window, &reference, tolerance);
    assert_eq!((found.over, found.worst), (0, 4));
    assert!(found.passes());
    let mut window = reference.clone();
    window.rgba[3] = 0;
    let found = compare(&window, &reference, tolerance);
    assert_eq!((found.over, found.worst), (0, 0));
    assert!(found.passes());
}

#[test]
fn pictures_of_different_sizes_never_pass() {
    let reference = picture();
    let wider = Image::filled(4, 2, Rgb::new(100, 150, 200));
    let found = compare(
        &wider,
        &reference,
        Tolerance::new(255).with_pixels(u32::MAX),
    );
    assert!(!found.same_size);
    assert!(!found.passes());
    // The shared area is compared: only pixel (1, 0) differs.
    assert_eq!((found.diff.width, found.diff.height), (3, 2));
    assert_eq!(
        compare(&wider, &reference, Tolerance::default()).first,
        Some((1, 0))
    );
    assert!(
        !compare(
            &Image::filled(0, 0, CLEAR),
            &reference,
            Tolerance::default()
        )
        .passes()
    );
}

#[test]
fn a_tolerance_defaults_and_reads_from_ron() {
    assert_eq!(Tolerance::default(), Tolerance::new(2));
    let read: Tolerance = ron::from_str("(channel: 4)").unwrap();
    assert_eq!(read, Tolerance::new(4));
    let read: Tolerance = ron::from_str("(pixels: 3)").unwrap();
    assert_eq!(read, Tolerance::new(2).with_pixels(3));
    assert!(ron::from_str::<Tolerance>("(channel: 4, colour: 1)").is_err());
}

/// Two pictures of the same size, `w` × `h`.
fn two_pictures() -> impl Strategy<Value = (Image, Image)> {
    (1_u32..5, 1_u32..5).prop_flat_map(|(w, h)| {
        let len = (w * h * 4) as usize;
        let pixels = proptest::collection::vec(any::<u8>(), len);
        (pixels.clone(), pixels).prop_map(move |(a, b)| {
            let image = |rgba| Image {
                width: w,
                height: h,
                rgba,
            };
            (image(a), image(b))
        })
    })
}

proptest! {
    #[test]
    fn a_comparison_is_the_same_both_ways(
        (a, b) in two_pictures(),
        channel in any::<u8>(),
    ) {
        let tolerance = Tolerance::new(channel);
        let (there, back) = (compare(&a, &b, tolerance), compare(&b, &a, tolerance));
        prop_assert_eq!(
            (there.over, there.worst, there.first),
            (back.over, back.worst, back.first)
        );
    }

    #[test]
    fn rendering_twice_gives_the_same_picture(scale in 1_u32..4, x in -2_i32..18) {
        let (painter, table) = painter(true);
        let buf = card_frame(&table, x);
        prop_assert_eq!(painter.render(&buf, scale), painter.render(&buf, scale));
    }
}

/// `len` bytes of noise from `seed` (xorshift), cheap to make by the
/// hundred thousand.
fn noise(len: usize, seed: u64) -> Vec<u8> {
    let mut state = seed | 1;
    (0..len)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state.to_le_bytes()[3]
        })
        .collect()
}

/// A frame of 50 × 15 cells (400 × 240 pixels) on the clear colour, with
/// `item` in it.
fn frame_with(item: impl FnOnce(&mut GlyphBuffer)) -> GlyphBuffer {
    let mut buf = GlyphBuffer::new(50, 15, Cell::new(' ', CLEAR, CLEAR));
    item(&mut buf);
    buf
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    /// ADR-0078 §7: a painted picture is drawn as a sprite of the same
    /// pixels, alpha and all, at any size up to the screen's and any
    /// place and scale.
    #[test]
    fn a_painted_picture_draws_as_a_sprite_of_its_pixels(
        (w, h) in (1_u16..=400, 1_u16..=240),
        seed in any::<u64>(),
        (x, y, dw, dh) in (-40_i32..400, -40_i32..240, 1_i32..800, 1_i32..480),
        layer in prop_oneof![Just(Layer::Under), Just(Layer::Over)],
        brightness in prop_oneof![Just(u8::MAX), any::<u8>()],
    ) {
        let id = PaintedId::new("noise");
        let mut picture = Painted::rgba(w, h);
        picture.pixels_mut().copy_from_slice(&noise(usize::from(w) * usize::from(h) * 4, seed));
        let image = of_painted(&picture);
        prop_assert_eq!(&image.rgba, picture.pixels());
        let table = ImageTable::new([("noise.png", ImageInfo::new(w.into(), h.into()))].into());
        let image_id = table.id("noise.png").unwrap();
        let (atlas, atlas_image) = tiny_atlas();
        let painter = Painter::new(atlas, atlas_image, BTreeMap::from([(image_id, image)]), CLEAR);
        let (src, dest) = (Rect::new(0, 0, w.into(), h.into()), Rect::new(x, y, dw, dh));
        let painted = frame_with(|buf| {
            buf.pictures_mut().insert(id, picture);
            let mut item = PaintedSprite::new(id, src, dest, layer);
            item.brightness = brightness;
            buf.add_painted(item);
        });
        let sprite = frame_with(|buf| {
            let mut item = Sprite::new(image_id, src, dest, layer);
            item.brightness = brightness;
            buf.add_sprite(item);
        });
        prop_assert!(painter.render(&painted, 1) == painter.render(&sprite, 1));
    }
}

#[test]
fn every_kind_of_painted_picture_draws_its_rgba() {
    let (painter, _) = painter(false);
    let id = PaintedId::new("pixel");
    let one = Rect::new(0, 0, 1, 1);
    let draw = |picture: Painted| {
        let mut buf = GlyphBuffer::new(1, 1, Cell::new(' ', CLEAR, CLEAR));
        buf.pictures_mut().insert(id, picture);
        buf.add_painted(PaintedSprite::new(
            id,
            one,
            Rect::new(0, 0, 8, 16),
            Layer::Over,
        ));
        painter.render(&buf, 1).pixel(3, 3)
    };
    let mut indexed = Painted::indexed(1, 1, &[Rgb::new(0, 0, 0), Rgb::new(10, 200, 30)]);
    indexed.pixels_mut()[0] = 1;
    assert_eq!(draw(indexed), Some([10, 200, 30, 255]));
    let mut white = Painted::one_bit(1, 1);
    white.pixels_mut()[0] = 0x80;
    assert_eq!(draw(white), Some([255, 255, 255, 255]));
    // Left out by its mask: the clear colour shows.
    let mut hidden = Painted::one_bit(1, 1).with_mask();
    hidden.mask_mut().unwrap()[0] = 0;
    assert_eq!(draw(hidden), Some([16, 16, 16, 255]));
    // A picture the frame's table lacks is the missing colour.
    let mut buf = GlyphBuffer::new(1, 1, Cell::new(' ', CLEAR, CLEAR));
    buf.add_painted(PaintedSprite::new(id, one, one, Layer::Over));
    let Rgb { r, g, b } = MISSING_COLOR;
    assert_eq!(painter.render(&buf, 2).pixel(0, 0), Some([r, g, b, 255]));
}

#[test]
fn a_gizmo_is_its_runs_of_whole_console_pixels() {
    use crate::frame::gizmo::{GizmoItem, GizmoRole, GizmoShape};
    let (painter, _) = painter(false);
    let mut buf = GlyphBuffer::new(2, 1, Cell::new(' ', CLEAR, CLEAR));
    let green = Rgb::new(0, 255, 0);
    let line = GizmoShape::Line {
        from: (3, 2),
        to: (6, 2),
    };
    buf.add_gizmo(GizmoItem::new("t", GizmoRole::Note, line, green));
    let image = painter.render(&buf, 2);
    // Console pixels 3 to 6 of row 2, each 2 × 2; none past them.
    for x in 0..16 {
        let want = if (6..14).contains(&x) {
            [0, 255, 0, 255]
        } else {
            [16, 16, 16, 255]
        };
        assert_eq!(image.pixel(x, 4), Some(want), "x {x}");
        assert_eq!(image.pixel(x, 5), Some(want), "x {x}");
    }
    assert_eq!(image.pixel(8, 3), Some([16, 16, 16, 255]));
    assert_eq!(image.pixel(8, 6), Some([16, 16, 16, 255]));
}

#[test]
fn a_glyph_style_moves_the_glyph_and_bold_strikes_it_twice() {
    // The fallback glyph is its cell's left column: moved 2 px right and
    // 1 down, struck again 1 px right, each pixel 2 × 2.
    let (fg, bg) = (Rgb::new(250, 200, 60), Rgb::new(10, 20, 30));
    let mut buf = GlyphBuffer::new(2, 1, Cell::new(' ', fg, bg));
    buf.set(0, 0, Cell::new(FALLBACK_GLYPH, fg, bg));
    buf.set_glyph_style(0, 0, crate::frame::GlyphStyle::new(2, 1, true));
    let image = painter(false).0.render(&buf, 2);
    let lit = |x: u32, y: u32| image.pixel(x, y) == Some([fg.r, fg.g, fg.b, 255]);
    assert!(!lit(3, 10) && lit(4, 10) && lit(7, 10) && !lit(8, 10));
    assert!(!lit(5, 1) && lit(5, 2) && lit(5, 31));
    buf.set_glyph_style(0, 0, crate::frame::GlyphStyle::PLAIN);
    let plain = painter(false).0.render(&buf, 2);
    let lit = |x: u32, y: u32| plain.pixel(x, y) == Some([fg.r, fg.g, fg.b, 255]);
    assert!(lit(0, 0) && lit(1, 10) && !lit(2, 10));
}

/// `image` as text, a character a pixel: `.` the clear colour, `r` red,
/// `b` blue, `?` anything else.
fn as_text(image: &Image) -> String {
    let mut out = String::new();
    for y in 0..image.height {
        for x in 0..image.width {
            out.push(match image.pixel(x, y) {
                Some([16, 16, 16, 255]) => '.',
                Some([255, 0, 0, 255]) => 'r',
                Some([0, 0, 255, 255]) => 'b',
                _ => '?',
            });
        }
        out.push('\n');
    }
    out
}

#[test]
fn a_sprite_inserted_into_an_atlas_is_drawn_on_the_next_frame() {
    use crate::frame::atlas;
    use shuyi_assets::atlas::AtlasBuilder;
    let (painter, _) = painter(false);
    let mut builder = AtlasBuilder::new("sprites", 16).with_padding(1);
    builder
        .add("red", &Image::filled(4, 4, Rgb::new(255, 0, 0)))
        .unwrap();
    let mut sprites = builder.build().unwrap();
    // The game's buffer outlives its frames, and its pictures with it.
    let mut buf = GlyphBuffer::new(2, 1, Cell::new(' ', CLEAR, CLEAR));
    atlas::show(&sprites, buf.pictures_mut());
    let at = |x| Rect::new(x, 2, 4, 4);
    let red = atlas::sprite(&sprites, "red", at(2), Layer::Over).unwrap();
    let page = red.picture;
    buf.add_painted(red);
    let first = painter.render(&buf, 1);
    // The next frame, a sprite added while the game runs.
    let shown = buf.pictures().get(page).unwrap().revision();
    let blue = Image::filled(4, 4, Rgb::new(0, 0, 255));
    let placed = atlas::insert(&mut sprites, buf.pictures_mut(), "blue", &blue).unwrap();
    // Its own pixels alone are written, not the page's.
    let side = |v: u32| i32::try_from(v).unwrap();
    let r = placed.rect;
    let written = buf.pictures().get(page).unwrap().written_since(shown);
    let own = Rect::new(side(r.x), side(r.y), side(r.w), side(r.h));
    assert_eq!(written, Some(own));
    buf.add_painted(atlas::sprite(&sprites, "blue", at(10), Layer::Over).unwrap());
    let next = painter.render(&buf, 1);
    insta::assert_snapshot!(format!(
        "first frame:\n{}next frame:\n{}",
        as_text(&first),
        as_text(&next)
    ));
}

/// A 100 × 100 picture with 34-pixel borders whose every column and row
/// of a border shows: the corners alternate two colours by column, the
/// edges two others across their thickness, the middle a fifth.
fn striped_frame() -> Image {
    const CORNER: [[u8; 4]; 2] = [[200, 0, 0, 255], [0, 0, 200, 255]];
    const EDGE: [[u8; 4]; 2] = [[0, 200, 0, 255], [200, 200, 0, 255]];
    const MIDDLE: [u8; 4] = [90, 90, 90, 255];
    let border = |v: usize| !(34..66).contains(&v);
    let mut rgba = Vec::with_capacity(100 * 100 * 4);
    for y in 0..100 {
        for x in 0..100 {
            let pixel = match (border(x), border(y)) {
                (true, true) => CORNER[x % 2],
                (false, true) => EDGE[y % 2],
                (true, false) => EDGE[x % 2],
                (false, false) => MIDDLE,
            };
            rgba.extend_from_slice(&pixel);
        }
    }
    Image {
        width: 100,
        height: 100,
        rgba,
    }
}

/// `pixels` as runs: each colour and how many pixels in a row have it.
fn runs(pixels: impl Iterator<Item = [u8; 4]>) -> Vec<([u8; 4], u32)> {
    let mut out: Vec<([u8; 4], u32)> = Vec::new();
    for p in pixels {
        match out.last_mut() {
            Some((c, n)) if *c == p => *n += 1,
            _ => out.push((p, 1)),
        }
    }
    out
}

/// The pixel of `image` at `(x, y)`.
fn pixel(image: &Image, x: u32, y: u32) -> [u8; 4] {
    let at = usize::try_from((y * image.width + x) * 4).unwrap();
    image.rgba[at..at + 4].try_into().unwrap()
}

#[test]
fn a_one_and_a_half_frame_draws_each_picture_pixel_the_same_whole_width() {
    let (atlas, atlas_image) = tiny_atlas();
    let table = ImageTable::new([("images/frame.png", ImageInfo::new(100, 100))].into());
    let id = table.id("images/frame.png").unwrap();
    let painter = Painter::new(
        atlas,
        atlas_image,
        BTreeMap::from([(id, striped_frame())]),
        CLEAR,
    );
    let picture = shuyi_assets::image::Picture {
        image: id,
        rect: shuyi_assets::image::ImageRect {
            x: 0,
            y: 0,
            w: 100,
            h: 100,
        },
    };
    let slice =
        crate::frame::slice::NineSlice::new(picture, crate::frame::slice::Borders::uniform(34))
            .with_half_step(true);
    // 40 × 10 cells of 8 × 16: 320 × 160 console pixels.
    let mut buf = GlyphBuffer::new(40, 10, Cell::new(' ', CLEAR, CLEAR));
    buf.nine_slice(&slice, buf.pixel_bounds(), Layer::Over);
    for (scale, n) in [(1, 1), (2, 3), (3, 4), (4, 6)] {
        let image = painter.render(&buf, scale);
        let (w, h) = (image.width, image.height);
        assert_eq!((w, h), (320 * scale, 160 * scale));
        // Along the top row: 34 corner columns of `n` pixels each, the top
        // edge, 34 more.
        let top = runs((0..w).map(|x| pixel(&image, x, 0)));
        assert_eq!(top.len(), 69, "scale {scale}: {top:?}");
        assert!(
            top[..34].iter().chain(&top[35..]).all(|&(_, len)| len == n),
            "scale {scale}: {top:?}"
        );
        assert_eq!(top[34].1, w - 68 * n);
        // Down the middle: 34 rows of the top edge, the middle, 34 rows of
        // the bottom edge, each `n` tall.
        let down = runs((0..h).map(|y| pixel(&image, w / 2, y)));
        assert_eq!(down.len(), 69, "scale {scale}: {down:?}");
        assert!(
            down[..34]
                .iter()
                .chain(&down[35..])
                .all(|&(_, len)| len == n)
        );
        assert_eq!(down[34].1, h - 68 * n);
    }
    // A 34-pixel border at 1.5x: 34, 102, 136 and 204 screen pixels.
    assert_eq!([1, 3, 4, 6].map(|n| 34 * n), [34, 102, 136, 204]);
}

/// The frame's veil (ADR-0230) is blended over every pixel at
/// `alpha / 255`, last; at alpha 0 it is no veil.
#[test]
fn a_veil_blends_over_every_pixel() {
    use crate::frame::Veil;
    let (black, white) = (Rgb::new(0, 0, 0), Rgb::new(255, 255, 255));
    let (painter, _) = painter(false);
    let mut buf = GlyphBuffer::new(2, 1, Cell::new(' ', white, white));
    let pixel = |buf: &GlyphBuffer| painter.render(buf, 1).rgba[..3].to_vec();
    assert_eq!(pixel(&buf), [255, 255, 255]);
    buf.set_veil(Some(Veil::new(black, 0)));
    assert_eq!(painter.render(&buf, 1), {
        let mut plain = buf.clone();
        plain.set_veil(None);
        painter.render(&plain, 1)
    });
    buf.set_veil(Some(Veil::new(black, 51)));
    assert_eq!(pixel(&buf), [204, 204, 204]);
    buf.set_veil(Some(Veil::new(black, 255)));
    let all = painter.render(&buf, 1);
    assert!(all.rgba.chunks(4).all(|p| p == [0, 0, 0, 255]));
}

#[test]
fn a_panel_framed_with_the_test_card_shows_its_corners_at_the_panels() {
    use crate::frame::BoxStyle;
    use crate::frame::draw::{PanelFrame, PanelLook};
    use crate::frame::slice::{Borders, NineSlice};
    use shuyi_assets::image::{ImageRect, Picture};
    let (painter, table) = painter(true);
    let picture = Picture {
        image: table.id(TEST_CARD_PATH).unwrap(),
        rect: ImageRect {
            x: 0,
            y: 0,
            w: test_card::SIZE,
            h: test_card::SIZE,
        },
    };
    // 4-pixel borders at zoom 2: 8 by 8 corners on 8 by 16 cells.
    let slice = NineSlice::new(picture, Borders::uniform(4)).with_zoom(2);
    let bg = Rgb::new(0, 0, 90);
    let look = PanelLook::new(BoxStyle::Single, Rgb::new(255, 255, 255), bg)
        .with_frame(Some(PanelFrame::new(slice)));
    let mut buf = GlyphBuffer::new(6, 4, Cell::new(' ', CLEAR, CLEAR));
    buf.panel(buf.bounds(), &look, None);
    let image = painter.render(&buf, 1);
    assert_eq!((image.width, image.height), (48, 64));
    let [red, green, blue, yellow] = test_card::QUADRANTS;
    let inside = [0, 0, 90, 255];
    for ((x, y), want) in [
        // Each corner: the card's white rim on the panel's corner pixel,
        // and its quadrant's colour a card pixel (two console pixels) in.
        ((0, 0), test_card::BORDER),
        ((2, 2), red),
        ((47, 0), test_card::BORDER),
        ((45, 2), green),
        ((0, 63), test_card::BORDER),
        ((2, 61), blue),
        ((47, 63), test_card::BORDER),
        ((45, 61), yellow),
        // The inside is the panel's background.
        ((24, 32), inside),
    ] {
        assert_eq!(image.pixel(x, y), Some(want), "({x}, {y})");
    }
}

/// A shaken frame is painted moved by whole console pixels times the
/// scale: the picture keeps its size, what moves past an edge is cut off,
/// the edge left bare is the clear colour, and the veil isn't moved.
#[test]
fn a_shaken_frame_moves_its_pixels_and_keeps_its_size() {
    use crate::frame::Veil;
    let (red, white) = (Rgb::new(255, 0, 0), Rgb::new(255, 255, 255));
    let (painter, _) = painter(false);
    let mut buf = GlyphBuffer::new(2, 1, Cell::new(' ', white, white));
    buf.set(0, 0, Cell::new(' ', red, red));
    let still = painter.render(&buf, 2);
    buf.set_shake(1, 1);
    let moved = painter.render(&buf, 2);
    let (w, h) = (still.width, still.height);
    assert_eq!((moved.width, moved.height), (w, h));
    let Rgb { r, g, b } = CLEAR;
    for y in 0..h {
        for x in 0..w {
            let want = if x < 2 || y < 2 {
                [r, g, b, 255]
            } else {
                pixel(&still, x - 2, y - 2)
            };
            assert_eq!(pixel(&moved, x, y), want, "{x},{y}");
        }
    }
    assert_eq!(pixel(&moved, 2, 2), [255, 0, 0, 255]);
    // The veil covers the whole picture, the bare edge too.
    buf.set_veil(Some(Veil::new(Rgb::new(0, 0, 0), 255)));
    let veiled = painter.render(&buf, 2);
    assert!(veiled.rgba.chunks(4).all(|p| p == [0, 0, 0, 255]));
}

/// A shake moves a backdrop's window and its scene with the cells over
/// it: the shaken picture is the still one moved, the bare edge clear.
#[test]
fn a_shake_moves_the_backdrop_with_the_cells() {
    let (painter, _) = painter(false);
    let mut buf = backdrop_frame((2.0, 1.0));
    for scale in [1, 2] {
        let still = painter.render(&buf, scale);
        buf.set_shake(3, 2);
        let moved = painter.render(&buf, scale);
        buf.set_shake(0, 0);
        let (dx, dy) = (3 * scale, 2 * scale);
        let Rgb { r, g, b } = CLEAR;
        for y in 0..still.height {
            for x in 0..still.width {
                let want = if x < dx || y < dy {
                    [r, g, b, 255]
                } else {
                    pixel(&still, x - dx, y - dy)
                };
                assert_eq!(pixel(&moved, x, y), want, "scale {scale}: {x},{y}");
            }
        }
    }
}
