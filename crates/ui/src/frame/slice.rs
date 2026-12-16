//! A [`NineSlice`] as sprites: [`nine_slice_sprites`] lays
//! its corners, edges and middle over a rectangle of console pixels, and
//! [`GlyphBuffer::nine_slice`] adds them to a buffer. A picture repeated
//! over an area is [`tiled_sprites`] and [`GlyphBuffer::tiled`]: a tiled
//! backdrop, from an origin that may scroll. They are plain
//! [`Sprite`]s, so every backend draws them as it draws any other: a cut
//! corner or a cut last tile is a whole-size `dest` with a smaller
//! `clip`, never a squeezed picture.
//!
//! A slice drawn half a step bigger than its zoom
//! ([`NineSlice::half_step`], 1.5x) can't be laid out in console pixels: a
//! 34-pixel border at 1.5x is 136 screen pixels at a window scale of 3,
//! 45 and a third console pixels. Its sprites each carry their part of
//! the slice ([`SliceBand`]), and a backend lays that part out in screen
//! pixels where it knows the scale ([`Sprite::on_screen`]).

use crate::prelude::*;

pub use shuyi_assets::nine_slice::{Borders, CenterFill, EdgeFill, NineSlice, half_step_zoom};

use shuyi_assets::image::{ImageRect, Picture};

use crate::frame::glyph_buffer::{GlyphBuffer, Layer, PxRect, Rect, Sprite};

/// A rectangle from `i64` sides, or `None` if one doesn't fit in `i32`.
fn rect64(x: i64, y: i64, w: i64, h: i64) -> Option<PxRect> {
    let fit = |v: i64| i32::try_from(v).ok();
    Some(Rect::new(fit(x)?, fit(y)?, fit(w)?, fit(h)?))
}

/// One part of a nine-slice drawn half a step bigger than its zoom
/// ([`NineSlice::half_step`]), carried by each of its sprites
/// ([`Sprite::band`]) so a backend lays it out in screen pixels
/// ([`Sprite::on_screen`]). The sprite's `src` is the part's picture; its
/// `dest` and `clip` are the console pixels it may cover at any scale, so
/// what cuts a sprite (a panel over it, the buffer's edge) cuts it too.
///
/// Kind 3 of ADR-0039: [`nine_slice_sprites`] makes them.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash)]
#[non_exhaustive]
pub struct SliceBand {
    /// The whole slice's place, in console pixels: its corners are
    /// anchored at this rectangle's corners.
    pub frame: PxRect,
    /// The slice's borders, [`fitted`](Borders::fitted) to its picture.
    pub borders: Borders,
    /// The slice's whole zoom ([`NineSlice::scale`]): each picture pixel
    /// is [`half_step_zoom`]`(zoom, scale)` screen pixels.
    pub zoom: u32,
    /// Which column (0 the left corners, 1 the middle, 2 the right) and
    /// which row (0 the top, 1 the middle, 2 the bottom) of the slice.
    pub part: (u8, u8),
    /// Whether the part is repeated ([`EdgeFill::Tile`],
    /// [`CenterFill::Tile`]) rather than stretched.
    pub tiled: bool,
}

/// How many of a `len`-long side two corners of `low` and `high` keep:
/// both whole when they fit; otherwise the low one keeps
/// `min(low, max(len - high, (len + 1) / 2))` and the high one the rest,
/// each cut on its inner side.
fn kept(len: i64, low: i64, high: i64) -> (i64, i64) {
    if len >= low + high {
        (low, high)
    } else {
        let l = low.min((len - high).max((len + 1) / 2)).max(0);
        (l, len - l)
    }
}

/// The sprites that fill `area` with `src`: one stretched over it, or,
/// with `tile` (a tile's size in console pixels), copies from its
/// top-left, the last row and column cut. Every clip is also cut to
/// `within`; a sprite that shows nothing is left out.
fn fill(
    out: &mut Vec<Sprite>,
    base: Sprite,
    area: (i64, i64, i64, i64),
    tile: Option<(i64, i64)>,
    within: PxRect,
) {
    let (x, y, w, h) = area;
    let Some(area_px) = rect64(x, y, w, h) else {
        return;
    };
    let Some(seen) = area_px.intersect(&within) else {
        return;
    };
    // A tile is a part of the picture that isn't empty, times the zoom: never
    // 0 wide or tall.
    let Some((tw, th)) = tile else {
        out.push(Sprite {
            dest: area_px,
            clip: seen,
            ..base
        });
        return;
    };
    // Only the tiles that touch what `within` shows of the area.
    let first = |from: i64, to: i64, step: i64| (to - from).max(0) / step;
    let (c0, r0) = (
        first(x, i64::from(seen.x), tw),
        first(y, i64::from(seen.y), th),
    );
    let (sx1, sy1) = (
        i64::from(seen.x) + i64::from(seen.w),
        i64::from(seen.y) + i64::from(seen.h),
    );
    let (Ok(down), Ok(across)) = (usize::try_from(th), usize::try_from(tw)) else {
        return;
    };
    let skipped = |n: i64| usize::try_from(n).unwrap_or(usize::MAX);
    // From the area's corner, skipping the tiles before what `within` shows.
    for ty in (y..sy1).step_by(down).skip(skipped(r0)) {
        for tx in (x..sx1).step_by(across).skip(skipped(c0)) {
            let clip = rect64(tx, ty, tw, th).and_then(|d| d.intersect(&seen).map(|c| (d, c)));
            if let Some((dest, clip)) = clip {
                out.push(Sprite { dest, clip, ..base });
            }
        }
    }
}

/// The sprites of `slice` laid over the console pixels `dest`, in
/// `layer`, each clip cut to `within`; a part wholly outside it is not
/// made, so a tiled middle over a huge `dest` makes only the tiles
/// `within` shows. None for an empty `dest` or `within`.
///
/// A slice drawn half a step bigger ([`NineSlice::half_step`]) is one
/// sprite a part, each with its [`SliceBand`], laid out by the backend
/// at its scale ([`Sprite::on_screen`]) by the same rule in screen
/// pixels, each picture pixel [`half_step_zoom`]`(z, scale)` of them: at a
/// window scale of 2, a 1.5x frame's 34-pixel border is 102 screen pixels
/// (51 console pixels). The corners and the edges' thickness are whole
/// picture pixels times that; the edges' length and the middle take what
/// the corners leave, so the frame meets `dest`'s edge exactly; corners
/// too big for `dest` are cut on their inner side, as below. Its sprites'
/// own `dest` and `clip` cover what the part may take at any scale.
///
/// The rule, in console pixels with `z` the slice's
/// [`scale`](NineSlice::scale) and its borders [`fitted`](Borders::fitted)
/// to its picture:
///
/// - each corner is its borders times `z` (the top-left is `left × z` by
///   `top × z`), anchored at its corner of `dest`;
/// - when `dest` is narrower than the left and right corners together,
///   they are cut on their inner side: the left keeps
///   `min(left × z, max(dest.w − right × z, (dest.w + 1) / 2))` columns
///   and the right the rest; the top and bottom likewise, the top taking
///   the odd row. A corner keeps its full `dest`: only its `clip` shrinks;
/// - the edges fill what lies between the corners, as thick as their
///   border times `z`: one stretched sprite ([`EdgeFill::Stretch`]) or
///   copies from the corner's inner side ([`EdgeFill::Tile`]);
/// - the middle fills what is left: stretched, tiled from its top-left,
///   or not at all ([`CenterFill::Empty`]);
/// - a part whose picture is 0 wide or tall is not drawn.
///
/// ```
/// use shuyi_assets::image::{ImageInfo, ImageRect, ImageTable, Picture};
/// use shuyi_ui::frame::slice::{nine_slice_sprites, Borders, NineSlice};
/// use shuyi_ui::frame::{Layer, Rect};
/// let table = ImageTable::new([("frame.png", ImageInfo::new(9, 9))].into());
/// let rect = ImageRect { x: 0, y: 0, w: 9, h: 9 };
/// let picture = Picture { image: table.id("frame.png").unwrap(), rect };
/// let slice = NineSlice::new(picture, Borders::uniform(3));
/// let area = Rect::new(0, 0, 40, 20);
/// let parts = nine_slice_sprites(&slice, area, area, Layer::Under);
/// assert_eq!(parts.len(), 9); // four corners, four edges, the middle
/// assert_eq!(parts[0].dest, Rect::new(0, 0, 3, 3)); // the top-left corner
/// ```
pub fn nine_slice_sprites(
    slice: &NineSlice,
    dest: PxRect,
    within: PxRect,
    layer: Layer,
) -> Vec<Sprite> {
    let mut out = Vec::new();
    let pic = PxRect::from(slice.picture.rect);
    let fit = slice
        .borders
        .fitted(slice.picture.rect.w, slice.picture.rect.h);
    if slice.half_step {
        half_step_sprites(slice, (pic, fit), dest, (within, layer), &mut out);
        return out;
    }
    let zoom = i64::from(slice.scale());
    let across = Axis {
        src: (pic.x.into(), pic.w.into()),
        borders: (fit.left.into(), fit.right.into()),
        dest: (dest.x.into(), dest.w.into()),
    };
    let down = Axis {
        src: (pic.y.into(), pic.h.into()),
        borders: (fit.top.into(), fit.bottom.into()),
        dest: (dest.y.into(), dest.h.into()),
    };
    let (columns, rows) = (across.bands(zoom), down.bands(zoom));
    for (j, row) in rows.iter().enumerate() {
        for (i, column) in columns.iter().enumerate() {
            let tile = (column.src.1 * zoom, row.src.1 * zoom);
            let tile = match usize::from(i == 1) + usize::from(j == 1) {
                0 => None,
                1 => matches!(slice.edges, EdgeFill::Tile).then_some(tile),
                _ => match slice.center {
                    CenterFill::Stretch => None,
                    CenterFill::Tile => Some(tile),
                    _ => continue,
                },
            };
            let src = rect64(column.src.0, row.src.0, column.src.1, row.src.1);
            let keep = rect64(column.keep.0, row.keep.0, column.keep.1, row.keep.1)
                .and_then(|keep| keep.intersect(&within));
            let (Some(src), Some(keep)) = (src.filter(|s| !s.is_empty()), keep) else {
                continue;
            };
            let base = Sprite::new(slice.picture.image, src, Rect::new(0, 0, 0, 0), layer);
            let area = (column.dest.0, row.dest.0, column.dest.1, row.dest.1);
            fill(&mut out, base, area, tile, keep);
        }
    }
    out
}

/// A start and a length along one side, in pixels.
type Span = (i64, i64);

/// One side's three parts of a half-step slice: each part's picture
/// (start, length) and the console pixels it may cover (start, length;
/// nothing when the length isn't above 0), from `src` and `borders`
/// (picture pixels) over `dest`, at the whole zoom `z`.
fn thirds(
    (from, len): (i64, i64),
    (low, high): (i64, i64),
    (at, room): (i64, i64),
    z: i64,
) -> [(Span, Span); 3] {
    // A corner is at most `(z + 1/2) x border`, rounded up.
    let most = |border: i64| room.min(((2 * z + 1) * border + 1) / 2);
    let (low_px, high_px) = (most(low), most(high));
    // The middle is widest at `z`; with no room past both corners its
    // length isn't above 0, and it covers nothing.
    let middle = (at + z * low, room - z * (low + high));
    [
        ((from, low), (at, low_px)),
        ((from + low, len - low - high), middle),
        ((from + len - high, high), (at + room - high_px, high_px)),
    ]
}

/// The sprites of a half-step `slice` ([`NineSlice::half_step`]) over
/// `dest`: one a part, each covering what its part may take at any scale
/// (from its whole zoom `z` to `z` and a half console pixels a picture
/// pixel), with its [`SliceBand`].
fn half_step_sprites(
    slice: &NineSlice,
    (pic, fit): (PxRect, Borders),
    dest: PxRect,
    (within, layer): (PxRect, Layer),
    out: &mut Vec<Sprite>,
) {
    let z = i64::from(slice.scale());
    let columns = thirds(
        (pic.x.into(), pic.w.into()),
        (fit.left.into(), fit.right.into()),
        (dest.x.into(), dest.w.into()),
        z,
    );
    let rows = thirds(
        (pic.y.into(), pic.h.into()),
        (fit.top.into(), fit.bottom.into()),
        (dest.y.into(), dest.h.into()),
        z,
    );
    for (j, (row_src, row_cover)) in (0u8..).zip(rows) {
        for (i, (column_src, column_cover)) in (0u8..).zip(columns) {
            let tiled = match u8::from(i == 1) + u8::from(j == 1) {
                0 => false,
                1 => matches!(slice.edges, EdgeFill::Tile),
                _ => match slice.center {
                    CenterFill::Stretch => false,
                    CenterFill::Tile => true,
                    _ => continue,
                },
            };
            let src = rect64(column_src.0, row_src.0, column_src.1, row_src.1);
            let cover = rect64(column_cover.0, row_cover.0, column_cover.1, row_cover.1);
            let (Some(src), Some(cover)) = (src.filter(|s| !s.is_empty()), cover) else {
                continue;
            };
            let Some(clip) = cover.intersect(&within) else {
                continue;
            };
            let band = SliceBand {
                frame: dest,
                borders: fit,
                zoom: slice.scale(),
                part: (i, j),
                tiled,
            };
            out.push(Sprite {
                clip,
                band: Some(band),
                ..Sprite::new(slice.picture.image, src, cover, layer)
            });
        }
    }
}

/// Where the three parts of a side `room` long from `at` lie, its low
/// corner `low` and its high one `high` long (all in the same pixels):
/// each part's place (start, length) and the part of that shown, the
/// corners cut on their inner side when they don't fit ([`kept`]).
fn places(at: i64, room: i64, low: i64, high: i64) -> [((i64, i64), (i64, i64)); 3] {
    let (low_kept, high_kept) = kept(room, low, high);
    let middle = (at + low_kept, room - low_kept - high_kept);
    [
        ((at, low), (at, low_kept)),
        (middle, middle),
        ((at + room - high, high), (at + room - high_kept, high_kept)),
    ]
}

impl Sprite {
    /// This sprite in screen pixels at a window `scale` (each console
    /// pixel `scale` screen pixels, from the buffer's top-left corner):
    /// its `dest`, `clip` and `base` times `scale`; or, for a part of a
    /// half-step nine-slice ([`band`](Self::band)), the part laid out at
    /// that scale, each of its picture pixels [`half_step_zoom`] screen
    /// pixels, as [`nine_slice_sprites`] says: one stretched sprite, or
    /// tiles. What it gives back carries no band, and shows only what this
    /// sprite's `clip` does. Every backend draws a sprite with a band
    /// through this.
    ///
    /// ```
    /// use shuyi_assets::image::{ImageInfo, ImageRect, ImageTable, Picture};
    /// use shuyi_ui::frame::slice::{nine_slice_sprites, Borders, NineSlice};
    /// use shuyi_ui::frame::{Layer, Rect};
    /// let table = ImageTable::new([("frame.png", ImageInfo::new(100, 100))].into());
    /// let rect = ImageRect { x: 0, y: 0, w: 100, h: 100 };
    /// let picture = Picture { image: table.id("frame.png").unwrap(), rect };
    /// let slice = NineSlice::new(picture, Borders::uniform(34)).with_half_step(true);
    /// let area = Rect::new(0, 0, 200, 200);
    /// let corner = nine_slice_sprites(&slice, area, area, Layer::Under)[0];
    /// // At a window scale of 2 the 34-pixel corner is 102 screen pixels.
    /// assert_eq!(corner.on_screen(2)[0].clip, Rect::new(0, 0, 102, 102));
    /// ```
    pub fn on_screen(&self, scale: u32) -> Vec<Sprite> {
        let s = i64::from(scale.max(1));
        let up = |r: PxRect| {
            rect64(
                i64::from(r.x) * s,
                i64::from(r.y) * s,
                i64::from(r.w) * s,
                i64::from(r.h) * s,
            )
        };
        let Some(band) = self.band else {
            let (Some(dest), Some(clip)) = (up(self.dest), up(self.clip)) else {
                return Vec::new();
            };
            let base = self.base.and_then(up);
            return vec![Sprite {
                dest,
                clip,
                base,
                ..*self
            }];
        };
        let (Some(frame), Some(shown)) = (up(band.frame), up(self.clip)) else {
            return Vec::new();
        };
        let n = i64::from(half_step_zoom(band.zoom, scale.max(1)));
        let b = band.borders;
        let columns = places(
            frame.x.into(),
            frame.w.into(),
            i64::from(b.left) * n,
            i64::from(b.right) * n,
        );
        let rows = places(
            frame.y.into(),
            frame.h.into(),
            i64::from(b.top) * n,
            i64::from(b.bottom) * n,
        );
        let (Some(&(column, column_keep)), Some(&(row, row_keep))) = (
            columns.get(usize::from(band.part.0)),
            rows.get(usize::from(band.part.1)),
        ) else {
            return Vec::new();
        };
        let keep = rect64(column_keep.0, row_keep.0, column_keep.1, row_keep.1)
            .and_then(|keep| keep.intersect(&shown));
        let Some(keep) = keep else {
            return Vec::new();
        };
        let tile = band
            .tiled
            .then(|| (i64::from(self.src.w) * n, i64::from(self.src.h) * n));
        let base = Sprite {
            band: None,
            base: None,
            ..*self
        };
        let mut out = Vec::new();
        fill(
            &mut out,
            base,
            (column.0, row.0, column.1, row.1),
            tile,
            keep,
        );
        out
    }
}

/// One side of a nine-slice: its picture's start and length, its two
/// borders (low and high, in picture pixels), and its `dest`'s start and
/// length, in console pixels.
struct Axis {
    src: (i64, i64),
    borders: (i64, i64),
    dest: (i64, i64),
}

/// A third of an [`Axis`]: the part of the picture (start, length), where
/// it is laid (start, length) and the part of that shown.
struct Band {
    src: (i64, i64),
    dest: (i64, i64),
    keep: (i64, i64),
}

impl Axis {
    /// The low corner, the middle and the high corner, at `zoom`.
    fn bands(&self, zoom: i64) -> [Band; 3] {
        let (from, len) = self.src;
        let (low, high) = self.borders;
        let (at, room) = self.dest;
        let [low_at, middle, high_at] = places(at, room, low * zoom, high * zoom);
        [
            Band {
                src: (from, low),
                dest: low_at.0,
                keep: low_at.1,
            },
            Band {
                src: (from + low, len - low - high),
                dest: middle.0,
                keep: middle.1,
            },
            Band {
                src: (from + len - high, high),
                dest: high_at.0,
                keep: high_at.1,
            },
        ]
    }
}

/// `rect` of an image as a sprite's `src`: [`PxRect::from`] it (the
/// conversion a screen uses with no grid kit). The grid kit's
/// `grid::sprite::src_rect` is this one.
pub fn src_rect(rect: ImageRect) -> PxRect {
    PxRect::from(rect)
}

/// The sprites that repeat `picture` over the console pixels `area`, in
/// `layer`: one a tile that touches `area`. A tile is the picture times
/// `zoom` (0 counts as 1), and the tiles are laid from `origin`, which
/// may lie outside `area`: a backdrop that scrolls moves its origin. Each
/// sprite's `dest` is a whole tile and its `clip` the tile's part inside
/// `area`, so a tile at the edge is cut, never squeezed. None for an
/// empty picture or `area`, and none for a tile whose `dest` doesn't fit
/// in `i32`.
///
/// They are plain [`Sprite`]s: a caller may set their `paint`,
/// `opacity` or `brightness` before adding them.
///
/// ```
/// use shuyi_assets::image::{ImageInfo, ImageRect, ImageTable, Picture};
/// use shuyi_ui::frame::slice::tiled_sprites;
/// use shuyi_ui::frame::{Layer, Rect};
/// let table = ImageTable::new([("brick.png", ImageInfo::new(8, 8))].into());
/// let rect = ImageRect { x: 0, y: 0, w: 8, h: 8 };
/// let picture = Picture { image: table.id("brick.png").unwrap(), rect };
/// // 20 by 8 pixels from an origin 4 pixels to the left: three tiles
/// // across, the first and the last cut.
/// let tiles = tiled_sprites(picture, Rect::new(0, 0, 20, 8), (-4, 0), 1, Layer::Under);
/// assert_eq!(tiles.len(), 3);
/// assert_eq!(tiles[0].dest, Rect::new(-4, 0, 8, 8));
/// assert_eq!(tiles[0].clip, Rect::new(0, 0, 4, 8));
/// assert_eq!(tiles[2].clip, Rect::new(12, 0, 8, 8));
/// ```
pub fn tiled_sprites(
    picture: Picture,
    area: PxRect,
    origin: (i32, i32),
    zoom: u8,
    layer: Layer,
) -> Vec<Sprite> {
    let mut out = Vec::new();
    let src = src_rect(picture.rect);
    if src.is_empty() || area.is_empty() {
        return out;
    }
    let z = i64::from(zoom.max(1));
    let (tw, th) = (i64::from(src.w) * z, i64::from(src.h) * z);
    // The first tile's corner on the origin's grid, at or before the area's.
    let start = |at: i32, from: i32, step: i64| {
        let (at, from) = (i64::from(at), i64::from(from));
        from + (at - from).div_euclid(step) * step
    };
    let (x, y) = (start(area.x, origin.0, tw), start(area.y, origin.1, th));
    let (right, bottom) = (
        i64::from(area.x) + i64::from(area.w),
        i64::from(area.y) + i64::from(area.h),
    );
    let base = Sprite::new(picture.image, src, Rect::new(0, 0, 0, 0), layer);
    fill(
        &mut out,
        base,
        (x, y, right - x, bottom - y),
        Some((tw, th)),
        area,
    );
    out
}

impl GlyphBuffer {
    /// Adds the sprites of `slice` laid over the console pixels `dest`, in
    /// `layer` ([`nine_slice_sprites`], cut to the buffer).
    pub fn nine_slice(&mut self, slice: &NineSlice, dest: PxRect, layer: Layer) {
        for sprite in nine_slice_sprites(slice, dest, self.pixel_bounds(), layer) {
            self.add_sprite(sprite);
        }
    }

    /// Adds the sprites that repeat `picture` over the console pixels
    /// `area` from `origin`, each tile `zoom` times the picture, in
    /// `layer` ([`tiled_sprites`], over the part of `area` the buffer
    /// shows): a tiled backdrop, however big, adds only the tiles seen.
    pub fn tiled(
        &mut self,
        picture: Picture,
        area: PxRect,
        origin: (i32, i32),
        zoom: u8,
        layer: Layer,
    ) {
        let Some(seen) = area.intersect(&self.pixel_bounds()) else {
            return;
        };
        for sprite in tiled_sprites(picture, seen, origin, zoom, layer) {
            self.add_sprite(sprite);
        }
    }
}

#[cfg(test)]
mod tests;
