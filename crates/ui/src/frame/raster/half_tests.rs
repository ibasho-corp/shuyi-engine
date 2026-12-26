//! Tests of a backdrop drawn at [`BackdropScale::Half`] (ticket 3287).

use alloc::collections::BTreeMap;
use alloc::rc::Rc;

use proptest::prelude::*;
use shuyi_assets::image::{ImageInfo, ImageTable};

use super::*;
use crate::frame::{Cell, Overlay, Rect};

/// The test card's path in the image table.
const TEST_CARD_PATH: &str = "images/test_card.png";
/// The console background.
const CLEAR: Rgb = Rgb::new(16, 16, 16);
const RED: Rgb = Rgb::new(200, 0, 0);
const BLUE: Rgb = Rgb::new(0, 0, 128);
const GREEN: Rgb = Rgb::new(0, 128, 0);
const WHITE: Rgb = Rgb::new(255, 255, 255);
const GREY: Rgb = Rgb::new(90, 90, 90);

/// An atlas of two 8 × 16 cells: ' ', and 'A', a solid 4 × 4 block in
/// its top-left corner.
fn painter() -> (Painter, ImageTable) {
    let atlas = FontAtlasDef::new(8, 16, BTreeMap::from([(' ', 0), ('A', 1)]), 2);
    let mut rgba = vec![0; 16 * 16 * 4];
    for y in 0..4 {
        for x in 8..12 {
            rgba[(y * 16 + x) * 4..][..4].copy_from_slice(&[255; 4]);
        }
    }
    let atlas_image = Image {
        width: 16,
        height: 16,
        rgba,
    };
    let size = ImageInfo::new(test_card::SIZE, test_card::SIZE);
    let table = ImageTable::new([(TEST_CARD_PATH, size)].into());
    let card = Image {
        width: test_card::SIZE,
        height: test_card::SIZE,
        rgba: test_card::pixels(),
    };
    let images = BTreeMap::from([(table.id(TEST_CARD_PATH).unwrap(), card)]);
    (Painter::new(atlas, atlas_image, images, CLEAR), table)
}

/// A frame of `(w + 2) × (h + 2)` cells whose window of `w × h` cells at
/// (1, 1), all see-through, shows `scene` at `scale` from `origin`.
fn framed(
    scene: &GlyphBuffer,
    (w, h): (u16, u16),
    origin: (f32, f32),
    scale: BackdropScale,
) -> GlyphBuffer {
    let mut buf = GlyphBuffer::new(w + 2, h + 2, Cell::new(' ', CLEAR, CLEAR));
    let window = Rect::new(1, 1, i32::from(w), i32::from(h));
    buf.fill_rect(window, Cell::see_through(' ', CLEAR));
    buf.set_backdrop_scaled(Rc::new(scene.clone()), window, origin, scale);
    buf
}

fn px(Rgb { r, g, b }: Rgb) -> [u8; 4] {
    [r, g, b, 255]
}

#[test]
fn a_scene_twice_the_window_shows_whole_its_corners_at_the_windows() {
    let (painter, _) = painter();
    // 8 × 4 cells behind a window of 4 × 2: its corner cells in four
    // colours, the rest grey.
    let mut scene = GlyphBuffer::new(8, 4, Cell::new(' ', CLEAR, GREY));
    for (x, y, bg) in [(0, 0, RED), (7, 0, BLUE), (0, 3, GREEN), (7, 3, WHITE)] {
        scene.set(x, y, Cell::new(' ', CLEAR, bg));
    }
    let buf = framed(&scene, (4, 2), (0.0, 0.0), BackdropScale::Half);
    // The window is console pixels 8..40 × 16..48.
    let corners = [
        ((8, 16), RED),
        ((39, 16), BLUE),
        ((8, 47), GREEN),
        ((39, 47), WHITE),
    ];
    for scale in [1, 2, 3] {
        let image = painter.render(&buf, scale);
        for ((x, y), colour) in corners {
            for (dx, dy) in [(0, 0), (scale - 1, scale - 1)] {
                let at = (x * scale + dx, y * scale + dy);
                assert_eq!(
                    image.pixel(at.0, at.1),
                    Some(px(colour)),
                    "({x}, {y}) at scale {scale}"
                );
            }
        }
        // A corner cell is half its size: 4 × 8 console pixels.
        assert_eq!(
            image.pixel(11 * scale, 23 * scale),
            Some(px(RED)),
            "scale {scale}"
        );
        assert_eq!(
            image.pixel(12 * scale, 16 * scale),
            Some(px(GREY)),
            "scale {scale}"
        );
        assert_eq!(
            image.pixel(8 * scale, 24 * scale),
            Some(px(GREY)),
            "scale {scale}"
        );
        // Nothing of it outside the window.
        assert_eq!(image.pixel(8 * scale - 1, 16 * scale), Some(px(CLEAR)));
    }
}

#[test]
fn a_sprite_is_half_its_size_at_half_its_position_clipped_to_the_window() {
    let (painter, table) = painter();
    let card = table.id(TEST_CARD_PATH).unwrap();
    let full = Rect::new(0, 0, 16, 16);
    let mut scene = GlyphBuffer::new(8, 4, Cell::new(' ', CLEAR, GREY));
    // At scene pixels (6, 10), and (56, 56), which runs off the window's
    // right and bottom at half size.
    scene.add_sprite(Sprite::new(
        card,
        full,
        Rect::new(6, 10, 16, 16),
        Layer::Under,
    ));
    scene.add_sprite(Sprite::new(
        card,
        full,
        Rect::new(56, 56, 16, 16),
        Layer::Under,
    ));
    let buf = framed(&scene, (4, 2), (0.0, 0.0), BackdropScale::Half);
    let image = painter.render(&buf, 1);
    let pixels = test_card::pixels();
    let card_px = |x: u32, y: u32| {
        let i = ((y * test_card::SIZE + x) * 4) as usize;
        Some([pixels[i], pixels[i + 1], pixels[i + 2], 255])
    };
    // Window pixel (3 + i, 5 + j) is card pixel (2i, 2j).
    let (left, top) = (8, 16);
    for j in 0..8 {
        for i in 0..8 {
            assert_eq!(
                image.pixel(left + 3 + i, top + 5 + j),
                card_px(2 * i, 2 * j),
                "({i}, {j})"
            );
        }
    }
    for (x, y) in [(2, 5), (11, 5), (3, 4), (3, 13)] {
        assert_eq!(image.pixel(left + x, top + y), Some(px(GREY)), "({x}, {y})");
    }
    // The second shows from window pixel (28, 28) to the window's edge.
    assert_eq!(image.pixel(left + 28, top + 28), card_px(0, 0));
    assert_eq!(image.pixel(left + 31, top + 31), card_px(6, 6));
    assert_eq!(image.pixel(left + 32, top + 28), Some(px(CLEAR)));
}

/// A scene of `w × h` cells: each cell's background and glyph from
/// `cells` in turn, and a white rectangle at `rect`.
fn scene_of((w, h): (u16, u16), cells: &[(u8, bool)], rect: Rect) -> GlyphBuffer {
    let colours = [RED, BLUE, GREEN, GREY, CLEAR];
    let mut scene = GlyphBuffer::new(w, h, Cell::new(' ', CLEAR, CLEAR));
    let all = (0..i32::from(h)).flat_map(|y| (0..i32::from(w)).map(move |x| (x, y)));
    for ((x, y), &(bg, glyph)) in all.zip(cells.iter().cycle()) {
        let glyph = if glyph { 'A' } else { ' ' };
        scene.set(
            x,
            y,
            Cell::new(glyph, WHITE, colours[usize::from(bg) % colours.len()]),
        );
    }
    scene.add_overlay(Overlay::new(rect, WHITE, Layer::Over));
    scene
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    /// At half size and scale 1, window pixel (x, y) is what the same
    /// scene at `Times(1)` shows at window pixel (2x, 2y) of a window
    /// twice the size from the same even origin: the clear colour past
    /// the scene's edges included.
    #[test]
    fn half_size_keeps_every_second_pixel_of_the_scene_drawn_1_to_1(
        scene_size in (1_u16..6, 1_u16..4),
        cells in proptest::collection::vec((any::<u8>(), any::<bool>()), 1..12),
        rect in (-4_i32..48, -4_i32..64, 1_i32..20, 1_i32..20),
        window in (1_u16..4, 1_u16..3),
        origin in (-12_i32..24, -12_i32..24),
    ) {
        let (painter, _) = painter();
        let scene = scene_of(scene_size, &cells, Rect::new(rect.0, rect.1, rect.2, rect.3));
        #[allow(clippy::cast_precision_loss)] // small
        let origin = ((origin.0 * 2) as f32, (origin.1 * 2) as f32);
        let half = painter.render(&framed(&scene, window, origin, BackdropScale::Half), 1);
        let twice = (window.0 * 2, window.1 * 2);
        let whole = painter.render(&framed(&scene, twice, origin, BackdropScale::Times(1)), 1);
        let (w, h) = (u32::from(window.0) * 8, u32::from(window.1) * 16);
        for y in 0..h {
            for x in 0..w {
                prop_assert_eq!(
                    half.pixel(8 + x, 16 + y),
                    whole.pixel(8 + 2 * x, 16 + 2 * y),
                    "window pixel ({}, {})", x, y
                );
            }
        }
    }
}
