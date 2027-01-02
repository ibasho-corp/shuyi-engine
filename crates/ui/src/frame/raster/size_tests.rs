//! A sprite drawn small is drawn from a smaller size of its picture
//! (ticket 3851).

use alloc::collections::BTreeMap;

use shuyi_assets::image::sizes::{downscale, made_info};
use shuyi_assets::image::{ImageId, ImageInfo, ImageRect, ImageTable, Picture};

use super::*;
use crate::frame::slice::{Borders, CenterFill, NineSlice, nine_slice_sprites};
use crate::frame::{Cell, Rect};

const CLEAR: Rgb = Rgb::new(1, 2, 3);

/// A painter with one picture of `w` × `h` pixels, all different and
/// opaque, that lists sizes 16 and 32.
fn painter(w: u32, h: u32) -> (Painter, ImageId, Image) {
    let mut picture = Image::filled(w, h, [0, 0, 0, 255]);
    for y in 0..h {
        for x in 0..w {
            let byte = |v: u32| u8::try_from(v % 256).unwrap();
            picture.set_pixel(x, y, [byte(x * 5), byte(y * 7), byte(x * y), 255]);
        }
    }
    let table =
        ImageTable::new([("gem.png", ImageInfo::new(w, h))].into()).with_sizes("gem.png", [32, 16]);
    let id = table.id("gem.png").unwrap();
    let atlas = FontAtlasDef::new(8, 16, BTreeMap::from([(' ', 0)]), 1);
    let images = BTreeMap::from([(id, picture.clone())]);
    let blank = Image::filled(8, 16, [0; 4]);
    let painter = Painter::new(atlas, blank, images, CLEAR).with_sizes(&table);
    (painter, id, picture)
}

/// What a sprite of `src` of `id` drawn `w` × `h` at the top left shows,
/// at `scale`.
fn drawn(painter: &Painter, id: ImageId, src: PxRect, (w, h): (u32, u32), scale: u32) -> Vec<u8> {
    let mut buf = GlyphBuffer::new(16, 8, Cell::new(' ', CLEAR, CLEAR));
    let side = |v| i32::try_from(v).unwrap();
    let dest = Rect::new(0, 0, side(w), side(h));
    buf.add_sprite(Sprite::new(id, src, dest, Layer::Under));
    let out = painter.render(&buf, scale);
    let mut rgba = Vec::new();
    for y in 0..h * scale {
        for x in 0..w * scale {
            rgba.extend(out.pixel(x, y).unwrap());
        }
    }
    rgba
}

/// `picture` with a longer side of `side`.
fn made(picture: &Image, side: u32) -> Image {
    let ImageInfo { width, height, .. } = made_info(picture.info(), side);
    let rgba = downscale(
        picture.width,
        picture.height,
        &picture.rgba,
        (width, height),
    );
    Image {
        width,
        height,
        rgba,
    }
}

#[test]
fn a_picture_drawn_small_shows_the_size_that_fits() {
    let (painter, id, picture) = painter(64, 64);
    let whole = Rect::new(0, 0, 64, 64);
    let at = |side| drawn(&painter, id, whole, (side, side), 1);
    assert_eq!(at(32), made(&picture, 32).rgba);
    assert_eq!(at(16), made(&picture, 16).rgba);
    assert_eq!(at(64), picture.rgba, "at its own size, the source");
    // At 20 it is the 32-pixel size, drawn nearest-neighbour.
    let nearest = |from: &Image, side: u32| {
        let mut rgba = Vec::new();
        for y in 0..side {
            for x in 0..side {
                // The middle of the pixel drawn, as the raster samples.
                let of = |v| (2 * v + 1) * from.width / (2 * side);
                rgba.extend(from.pixel(of(x), of(y)).unwrap());
            }
        }
        rgba
    };
    assert_eq!(at(20), nearest(&made(&picture, 32), 20));
    // A window's scale changes no pick: each pixel twice as big.
    let twice = drawn(&painter, id, whole, (32, 32), 2);
    let once = at(32);
    assert_eq!(twice[..8], [&once[..4], &once[..4]].concat());
    assert_eq!(twice.len(), 4 * once.len());
}

#[test]
fn a_picture_that_is_not_square_keeps_its_shape() {
    let (painter, id, picture) = painter(64, 32);
    let got = drawn(&painter, id, Rect::new(0, 0, 64, 32), (32, 16), 1);
    assert_eq!(got, made(&picture, 32).rgba);
}

#[test]
fn a_part_of_a_picture_is_drawn_from_the_picture() {
    let (painter, id, picture) = painter(64, 64);
    let part = Rect::new(0, 0, 32, 32);
    let got = drawn(&painter, id, part, (32, 32), 1);
    assert_eq!(got.get(..128), picture.rgba.get(..128));
    let sprite = Sprite::new(id, part, Rect::new(0, 0, 8, 8), Layer::Under);
    assert_eq!(sprite.at_size(picture.info(), &[16]), None);
}

#[test]
fn a_half_step_slice_of_a_whole_picture_is_drawn_from_the_picture() {
    let (painter, id, picture) = painter(64, 64);
    // No borders: the middle is the whole picture, tiled.
    let rect = ImageRect {
        x: 0,
        y: 0,
        w: 64,
        h: 64,
    };
    let slice = NineSlice::new(Picture { image: id, rect }, Borders::uniform(0))
        .with_center(CenterFill::Tile)
        .with_half_step(true);
    // Narrower than the picture, so a size would be picked for it.
    let area = Rect::new(0, 0, 20, 20);
    let parts = nine_slice_sprites(&slice, area, area, Layer::Under);
    assert_eq!(parts.len(), 1);
    assert_eq!(parts[0].src, Rect::new(0, 0, 64, 64));
    assert!(parts[0].band.is_some());
    assert_eq!(parts[0].at_size(picture.info(), &[32]), None);
    let mut buf = GlyphBuffer::new(16, 8, Cell::new(' ', CLEAR, CLEAR));
    buf.add_sprite(parts[0]);
    let out = painter.render(&buf, 1);
    assert_eq!(out.pixel(5, 3), picture.pixel(5, 3));
}
