//! The render card's sorted sprites (ADR-0196) as `frame-png` paints
//! them: twenty sprites added in a scrambled order, keyed by their feet,
//! the lower on screen in front. Review a change with `cargo insta
//! review`; the `.png` beside the `.snap` is the picture. CI's `render`
//! job holds the window to the same raster over the whole card.

use shuyi_cli::prelude::encode_png;
use shuyi_ui::frame::raster::card;

/// The card's band of sorted sprites, in console pixels: x 0 to 160, y 72
/// to 100.
const BAND: (u32, u32, u32, u32) = (0, 72, 160, 28);
/// Each console pixel this many pixels of the picture.
const SCALE: u32 = 4;

#[test]
fn sprites_keyed_by_their_feet_draw_the_lower_in_front() {
    let card = card::build();
    let whole = card.painter().render(&card.buffer, SCALE);
    let (x0, y0, w, h) = BAND;
    let (x0, y0, w, h) = (x0 * SCALE, y0 * SCALE, w * SCALE, h * SCALE);
    let row = |y: u32| {
        let start = usize::try_from((y * whole.width + x0) * 4).unwrap();
        let len = usize::try_from(w * 4).unwrap();
        &whole.rgba[start..start + len]
    };
    let band: Vec<u8> = (y0..y0 + h).flat_map(|y| row(y).iter().copied()).collect();
    let png = encode_png(w, h, &band).unwrap_or_else(|e| panic!("{e}"));
    insta::assert_binary_snapshot!("draw_order.png", png);
}
