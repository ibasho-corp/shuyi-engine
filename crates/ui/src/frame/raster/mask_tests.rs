//! The raster's masks and adding blend (ticket 4127): pixels worked out
//! by hand.

use alloc::collections::BTreeMap;
use alloc::rc::Rc;

use shuyi_assets::image::{ImageInfo, ImageTable};

use super::*;
use crate::frame::glyph_buffer::MaskId;
use crate::frame::{Cell, Rect};

const GROUND: Rgb = Rgb::new(100, 200, 50);
const RED: Rgb = Rgb::new(255, 0, 0);
const DARK: Rgb = Rgb::new(10, 20, 30);
const WHITE: &str = "white.png";
const CLEAR: &str = "clear.png";

/// The table of the two test images, 1 × 1 each: white, and see-through.
fn table() -> ImageTable {
    let one = ImageInfo::new(1, 1);
    ImageTable::new([(WHITE, one), (CLEAR, one)].into())
}

/// A painter of the two test images, and the white one's id. The atlas is
/// one empty 8 × 16 cell.
fn painter() -> (Painter, ImageId) {
    let atlas = FontAtlasDef::new(8, 16, BTreeMap::from([(' ', 0), (FALLBACK_GLYPH, 0)]), 1);
    let blank = Image::filled(8, 16, Rgb::new(0, 0, 0));
    let table = table();
    let white = table.id(WHITE).unwrap();
    let clear = table.id(CLEAR).unwrap();
    let pixel = Image::filled(1, 1, Rgb::new(255, 255, 255));
    let none = Image::filled(1, 1, [0, 0, 0, 0]);
    let images = BTreeMap::from([(white, pixel), (clear, none)]);
    let painter = Painter::new(atlas, blank, images, Rgb::new(0, 0, 0));
    (painter, white)
}

/// 4 × 1 cells (32 × 16 console pixels) of `GROUND`.
fn ground() -> GlyphBuffer {
    GlyphBuffer::new(4, 1, Cell::new(' ', GROUND, GROUND))
}

/// The white pixel stretched over `rect`, in `color`, `Over`.
fn block(white: ImageId, rect: Rect, color: Rgb) -> Sprite {
    Sprite::new(white, Rect::new(0, 0, 1, 1), rect, Layer::Over).painted(Paint::Solid(color))
}

fn mask(n: u8) -> MaskId {
    MaskId::new(n).unwrap()
}

fn at(image: &Image, x: u32, y: u32) -> Rgb {
    let i = ((y * image.width + x) * 4) as usize;
    Rgb::new(image.rgba[i], image.rgba[i + 1], image.rgba[i + 2])
}

/// The pixels of row `y` from `x0` up to `x1` that are `color`.
fn row_of(image: &Image, y: u32, (x0, x1): (u32, u32), color: Rgb) -> Vec<u32> {
    (x0..x1).filter(|&x| at(image, x, y) == color).collect()
}

#[test]
fn an_added_sprite_brightens_what_is_under_it_up_to_full() {
    let (painter, white) = painter();
    let mut buf = ground();
    buf.add_sprite(block(white, Rect::new(0, 0, 4, 4), Rgb::new(200, 100, 0)).blended(Blend::Add));
    let mut faint = block(white, Rect::new(4, 0, 4, 4), Rgb::new(200, 100, 0)).blended(Blend::Add);
    faint.opacity = 0;
    buf.add_sprite(faint);
    let mut half = block(white, Rect::new(8, 0, 4, 4), Rgb::new(100, 40, 0)).blended(Blend::Add);
    half.opacity = 51;
    buf.add_sprite(half);
    let image = painter.render(&buf, 1);
    assert_eq!(at(&image, 1, 1), Rgb::new(255, 255, 50));
    assert_eq!(at(&image, 5, 1), GROUND);
    // 100 + 100 × 51 / 255 = 120, 200 + 40 × 0.2 = 208.
    assert_eq!(at(&image, 9, 1), Rgb::new(120, 208, 50));
}

#[test]
fn a_sprite_inside_a_mask_shows_only_where_the_marking_sprites_were() {
    let (painter, white) = painter();
    let mut buf = ground();
    // Two overlapping blocks make mask 0: x 0..8 on rows 0..8, x 4..12
    // on rows 4..12.
    for rect in [Rect::new(0, 0, 8, 8), Rect::new(4, 4, 8, 8)] {
        buf.add_sprite(block(white, rect, DARK).masked(Masking::Marks(mask(0))));
    }
    buf.add_sprite(block(white, Rect::new(0, 0, 32, 16), RED).masked(Masking::Inside(mask(0))));
    let image = painter.render(&buf, 1);
    assert_eq!(row_of(&image, 2, (0, 32), RED), (0..8).collect::<Vec<_>>());
    assert_eq!(row_of(&image, 6, (0, 32), RED), (0..12).collect::<Vec<_>>());
    assert_eq!(
        row_of(&image, 10, (0, 32), RED),
        (4..12).collect::<Vec<_>>()
    );
    assert_eq!(row_of(&image, 14, (0, 32), RED), Vec::<u32>::new());
}

#[test]
fn a_mask_made_unseen_still_masks_and_another_mask_is_apart() {
    let (painter, white) = painter();
    let mut buf = ground();
    let mut unseen = block(white, Rect::new(0, 0, 4, 4), DARK).masked(Masking::Marks(mask(2)));
    unseen.opacity = 0;
    buf.add_sprite(unseen);
    buf.add_sprite(block(white, Rect::new(0, 0, 32, 16), RED).masked(Masking::Inside(mask(2))));
    // Mask 1 was never marked: nothing is drawn inside it.
    let other = Rect::new(16, 0, 16, 16);
    buf.add_sprite(block(white, other, DARK).masked(Masking::Inside(mask(1))));
    let image = painter.render(&buf, 1);
    assert_eq!(row_of(&image, 1, (0, 32), RED), (0..4).collect::<Vec<_>>());
    assert_eq!(at(&image, 5, 1), GROUND);
    assert_eq!(at(&image, 20, 1), GROUND);
}

#[test]
fn an_edge_is_the_masks_pixels_beside_one_it_lacks() {
    let (painter, white) = painter();
    for scale in [1, 2] {
        let mut buf = ground();
        let square = Rect::new(8, 4, 4, 4);
        buf.add_sprite(block(white, square, DARK).masked(Masking::Marks(mask(0))));
        let edge = Masking::Edge(mask(0), 1);
        buf.add_sprite(block(white, Rect::new(0, 0, 32, 16), RED).masked(edge));
        let image = painter.render(&buf, scale);
        // In console pixels: the square's 12 outer pixels, not its 4 inner.
        let red = |x: u32, y: u32| at(&image, x * scale, y * scale) == RED;
        let outer: Vec<(u32, u32)> = (4..8)
            .flat_map(|y| (8..12).map(move |x| (x, y)))
            .filter(|&(x, y)| red(x, y))
            .collect();
        assert_eq!(outer.len(), 12, "scale {scale}: {outer:?}");
        assert!(!red(9, 5) && !red(10, 6), "scale {scale}");
        assert!(!red(7, 5) && !red(12, 5) && !red(9, 3), "scale {scale}");
    }
}

#[test]
fn the_pictures_side_is_never_an_edge_and_a_width_of_zero_draws_nothing() {
    let (painter, white) = painter();
    let mut buf = ground();
    buf.add_sprite(block(white, Rect::new(0, 4, 4, 4), DARK).masked(Masking::Marks(mask(3))));
    buf.add_sprite(block(white, Rect::new(0, 0, 32, 16), RED).masked(Masking::Edge(mask(3), 1)));
    let none = Masking::Edge(mask(3), 0);
    buf.add_sprite(block(white, Rect::new(0, 0, 32, 16), GROUND).masked(none));
    let image = painter.render(&buf, 1);
    // Row 5: x 0 has the picture's side on its left, which isn't an edge;
    // x 3 has an unmasked pixel on its right.
    assert_eq!(row_of(&image, 5, (0, 32), RED), vec![3]);
    assert_eq!(row_of(&image, 4, (0, 32), RED), (0..4).collect::<Vec<_>>());
}

#[test]
fn a_backdrop_scene_has_masks_of_its_own() {
    let (painter, white) = painter();
    let mut scene = ground();
    scene.add_sprite(block(white, Rect::new(0, 0, 32, 16), DARK).masked(Masking::Marks(mask(0))));
    let mut buf = ground();
    let window = Rect::new(0, 0, 4, 1);
    buf.fill_rect(window, Cell::see_through(' ', GROUND));
    buf.set_backdrop(Rc::new(scene), window, (0.0, 0.0), 1);
    buf.add_sprite(block(white, Rect::new(0, 0, 32, 16), RED).masked(Masking::Inside(mask(0))));
    let image = painter.render(&buf, 1);
    // The scene drew its block, and the console's mask 0 is still empty.
    assert_eq!(at(&image, 5, 5), DARK);
    assert_eq!(row_of(&image, 5, (0, 32), RED), Vec::<u32>::new());
}

#[test]
fn the_pictures_right_and_bottom_sides_are_no_edge_either() {
    let (painter, white) = painter();
    let mut buf = ground();
    // The picture's last two columns, rows 4 to 15 (its bottom row).
    buf.add_sprite(block(white, Rect::new(30, 4, 2, 12), DARK).masked(Masking::Marks(mask(0))));
    buf.add_sprite(block(white, Rect::new(0, 0, 32, 16), RED).masked(Masking::Edge(mask(0), 1)));
    let image = painter.render(&buf, 1);
    // Row 8: x 30 lacks a pixel on its left; x 31 has the side on its right.
    assert_eq!(row_of(&image, 8, (0, 32), RED), vec![30]);
    // Row 15, the bottom: its top neighbours are set, below is the side.
    assert_eq!(row_of(&image, 15, (0, 32), RED), vec![30]);
}

#[test]
fn a_mark_past_the_pictures_side_sets_nothing_on_the_next_row() {
    let (painter, white) = painter();
    let mut buf = ground();
    // Two columns on the picture, two past its right side, on row 4.
    buf.add_sprite(block(white, Rect::new(30, 4, 4, 1), DARK).masked(Masking::Marks(mask(0))));
    buf.add_sprite(block(white, Rect::new(0, 0, 32, 16), RED).masked(Masking::Inside(mask(0))));
    let image = painter.render(&buf, 1);
    assert_eq!(row_of(&image, 4, (0, 32), RED), vec![30, 31]);
    assert_eq!(row_of(&image, 5, (0, 32), RED), Vec::<u32>::new());
}

#[test]
fn a_see_through_texel_marks_nothing() {
    let (painter, white) = painter();
    let clear = table().id(CLEAR).unwrap();
    let mut buf = ground();
    let unseen = Sprite::new(
        clear,
        Rect::new(0, 0, 1, 1),
        Rect::new(0, 0, 8, 8),
        Layer::Over,
    );
    buf.add_sprite(unseen.masked(Masking::Marks(mask(0))));
    buf.add_sprite(block(white, Rect::new(0, 0, 32, 16), RED).masked(Masking::Inside(mask(0))));
    let image = painter.render(&buf, 1);
    assert_eq!(row_of(&image, 2, (0, 32), RED), Vec::<u32>::new());
}
