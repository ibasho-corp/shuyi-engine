//! The raster's tints and blends: the test card tinted, added and
//! multiplied over a known ground, and rectangles at half opacity, alone,
//! added and multiplied, each pixel worked out by hand from
//! [`blend`](crate::frame::blend)'s rules.

use alloc::collections::BTreeMap;

use shuyi_assets::image::{ImageInfo, ImageTable};

use super::*;
use crate::frame::{Cell, Overlay, Rect};

/// The cells' colour, under everything.
const GROUND: Rgb = Rgb::new(100, 200, 50);

/// A painter of the test card, and the card's id. The atlas is one empty
/// 8 × 16 cell.
fn painter() -> (Painter, ImageId) {
    let atlas = FontAtlasDef::new(8, 16, BTreeMap::from([(' ', 0), (FALLBACK_GLYPH, 0)]), 1);
    let blank = Image::filled(8, 16, Rgb::new(0, 0, 0));
    let size = ImageInfo::new(test_card::SIZE, test_card::SIZE);
    let table = ImageTable::new([("card.png", size)].into());
    let card = table.id("card.png").unwrap();
    let pixels = Image {
        width: test_card::SIZE,
        height: test_card::SIZE,
        rgba: test_card::pixels(),
    };
    let images = BTreeMap::from([(card, pixels)]);
    let painter = Painter::new(atlas, blank, images, Rgb::new(0, 0, 0));
    (painter, card)
}

fn at(image: &Image, x: u32, y: u32) -> Rgb {
    let [red, green, blue, _] = image.pixel(x, y).unwrap();
    Rgb::new(red, green, blue)
}

/// The test frame, 8 × 2 cells of `GROUND` (64 × 32 console pixels),
/// drawn at scale 1:
///
/// - row 0 (y 0 to 16): the card tinted orange (x 0), added (x 16),
///   multiplied (x 32), and tinted orange at brightness 102 (x 48);
/// - row 1 (y 16 to 32): white rectangles at opacity 128 laid over (x 0)
///   and added (x 16), black multiplied at 128 (x 32), and the card tinted
///   orange at opacity 128 (x 48).
fn test_frame(card: ImageId) -> GlyphBuffer {
    let mut buf = GlyphBuffer::new(8, 2, Cell::new(' ', GROUND, GROUND));
    let full = Rect::new(0, 0, 16, 16);
    let orange = Paint::Tinted(Rgb::new(255, 128, 0));
    let sprite = |x: i32, y: i32| Sprite::new(card, full, Rect::new(x, y, 16, 16), Layer::Over);
    buf.add_sprite(sprite(0, 0).painted(orange));
    buf.add_sprite(sprite(16, 0).blended(Blend::Add));
    buf.add_sprite(sprite(32, 0).blended(Blend::Multiply));
    let mut dark = sprite(48, 0).painted(orange);
    dark.brightness = 102;
    buf.add_sprite(dark);
    let rect = |x: i32, color| Overlay::new(Rect::new(x, 16, 16, 16), color, Layer::Over);
    let (white, black) = (Rgb::new(255, 255, 255), Rgb::new(0, 0, 0));
    buf.add_overlay(rect(0, white).with_opacity(128));
    buf.add_overlay(rect(16, white).with_opacity(128).blended(Blend::Add));
    buf.add_overlay(rect(32, black).with_opacity(128).blended(Blend::Multiply));
    let mut faint = sprite(48, 16).painted(orange);
    faint.opacity = 128;
    buf.add_sprite(faint);
    buf
}

#[test]
fn tints_and_blends_draw_as_worked_out_by_hand() {
    let (painter, card) = painter();
    let image = painter.render(&test_frame(card), 1);
    assert_eq!((image.width, image.height), (64, 32));
    // Each sprite's white border at (x, 0) and its red quadrant at
    // (x + 1, 1), the card's (204, 51, 51).
    let border_and_red = |x: u32, y: u32| (at(&image, x, y), at(&image, x + 1, y + 1));
    // Tinted: white becomes the tint; red's green is 51 · 128 / 255 = 25.6.
    assert_eq!(
        border_and_red(0, 0),
        (Rgb::new(255, 128, 0), Rgb::new(204, 26, 0))
    );
    // Added: white over anything is white; red adds to the ground, the
    // green and red up to full.
    assert_eq!(
        border_and_red(16, 0),
        (Rgb::new(255, 255, 255), Rgb::new(255, 251, 101))
    );
    // Multiplied: white leaves the ground; red times the ground is
    // 100 · 204 / 255 = 80, 200 · 51 / 255 = 40, 50 · 51 / 255 = 10.
    assert_eq!(border_and_red(32, 0), (GROUND, Rgb::new(80, 40, 10)));
    // Tinted at brightness 102: 255 · 102 / 255 and 128 · 102 / 255.
    assert_eq!(at(&image, 48, 0), Rgb::new(102, 51, 0));
    // White at 128 over the ground: (255 · 128 + d · 127) / 255.
    assert_eq!(at(&image, 5, 20), Rgb::new(178, 228, 153));
    // Added at 128: the ground plus 128, up to full.
    assert_eq!(at(&image, 21, 20), Rgb::new(228, 255, 178));
    // Black multiplied at 128: the ground at 255 − 128 · 255 / 255, half.
    assert_eq!(at(&image, 37, 20), Rgb::new(50, 100, 25));
    // The tinted border at opacity 128: orange half over the ground.
    assert_eq!(at(&image, 48, 16), Rgb::new(178, 164, 25));
}

#[test]
fn a_rectangle_at_no_opacity_or_multiplied_white_or_added_black_changes_nothing() {
    let (painter, _) = painter();
    let ground = GlyphBuffer::new(2, 1, Cell::new(' ', GROUND, GROUND));
    let before = painter.render(&ground, 1);
    let r = Rect::new(0, 0, 16, 16);
    for overlay in [
        Overlay::new(r, Rgb::new(9, 9, 9), Layer::Under).with_opacity(0),
        Overlay::new(r, Rgb::new(255, 255, 255), Layer::Over).blended(Blend::Multiply),
        Overlay::new(r, Rgb::new(0, 0, 0), Layer::Over).blended(Blend::Add),
    ] {
        let mut buf = ground.clone();
        buf.add_overlay(overlay);
        assert_eq!(painter.render(&buf, 1), before, "{overlay:?}");
    }
}
