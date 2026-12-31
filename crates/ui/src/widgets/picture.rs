//! A [`Picture`] on the cell grid: how many cells it takes and its sprite.

use shuyi_assets::image::Picture;

use crate::frame::glyph_buffer::{GlyphBuffer, Layer, PxRect, Sprite};

/// A side of a picture in pixels.
fn px(side: u32) -> i32 {
    i32::try_from(side).unwrap_or(i32::MAX)
}

/// The whole cells (columns, rows) `picture` takes on cells of `cell`
/// pixels, both rounded up.
pub(crate) fn cells(picture: Picture, (cw, ch): (i32, i32)) -> (i32, i32) {
    let up = |side: u32, cell: i32| px(side).saturating_add(cell - 1) / cell.max(1);
    (up(picture.rect.w, cw), up(picture.rect.h, ch))
}

/// Draws `picture` at its own size from the cell `(x, y)`, centred in
/// `rows` rows, under the glyphs; half see-through if `dim`.
pub(crate) fn paint(
    buf: &mut GlyphBuffer,
    picture: Picture,
    (x, y): (i32, i32),
    rows: i32,
    dim: bool,
) {
    let (cw, ch) = buf.spec().cell_px();
    let r = picture.rect;
    let (w, h) = (px(r.w), px(r.h));
    let top = y
        .saturating_mul(ch)
        .saturating_add(rows.saturating_mul(ch).saturating_sub(h) / 2);
    let dest = PxRect::new(x.saturating_mul(cw), top, w, h);
    let src = PxRect::new(px(r.x), px(r.y), w, h);
    let mut sprite = Sprite::new(picture.image, src, dest, Layer::Under);
    if dim {
        sprite.opacity = u8::MAX / 2;
    }
    buf.add_sprite(sprite);
}
