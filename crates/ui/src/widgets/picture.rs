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
pub(crate) fn paint(buf: &mut GlyphBuffer, picture: Picture, at: (i32, i32), rows: i32, dim: bool) {
    let (cw, ch) = buf.spec().cell_px();
    let part = picture.rect;
    let (width, height) = (px(part.w), px(part.h));
    let spare = rows.saturating_mul(ch).saturating_sub(height);
    let top = at.1.saturating_mul(ch).saturating_add(spare / 2);
    let dest = PxRect::new(at.0.saturating_mul(cw), top, width, height);
    let src = PxRect::new(px(part.x), px(part.y), width, height);
    let mut sprite = Sprite::new(picture.image, src, dest, Layer::Under);
    if dim {
        sprite.opacity = u8::MAX / 2;
    }
    buf.add_sprite(sprite);
}
