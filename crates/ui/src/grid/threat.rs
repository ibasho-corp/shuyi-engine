//! The threat arrows, as every grid skin draws them: a
//! slim straight arrow from each enemy that could attack a tile to that
//! tile, and a `!` above each of those enemies. Over units and terrain, so
//! never hidden. Worked out from the skin's tile size, in the art's own
//! pixels.
//!
//! An arrow is a 1-pixel line from the enemy's tile (its middle, or its
//! edge for a skin whose units are letters: [`Start`]) to just short of the
//! middle of the tile it threatens, ending in two barbs, with a 1-pixel
//! dark edge all round. A line at any angle is a row of short
//! rectangles, one per step across it. An enemy outside the view has its
//! arrow cut at the view's edge and no mark.
//!
//! A skin may draw the arrows in another [`Shape`]: as arcs
//! that bow up the screen over what lies between, 2 pixels thick under a
//! filled head, and with a frame on the threatened tile as well.

use crate::prelude::*;
use shuyi_core::Pos;

use super::layout::Grid;
use super::scene::{MapScene, ThreatView};
use crate::frame::color::Rgb;
use crate::frame::glyph_buffer::{GlyphBuffer, Layer, Overlay, PxRect, Rect, SortKey};

/// How far short of the tile's middle an arrow's tip stops, in pixels.
/// *Tunable.*
pub const TIP_SHORT: f32 = 3.0;

/// How long each of an arrowhead's two barbs is, in pixels. *Tunable.*
pub const BARB_LEN: f32 = 4.0;

/// The cosine and sine of the angle between a barb and the arrow's line
/// (about 35°). *Tunable.*
const BARB_TURN: (f32, f32) = (0.82, 0.57);

/// How a threat's arrows are drawn. Kind 6 of ADR-0039:
/// more shapes may come, so a `match` on it has a `_` arm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum Shape {
    /// A 1-pixel straight line ending in two barbs.
    #[default]
    Straight,
    /// A 2-pixel arc bowing up the screen over what lies between, ending
    /// in a filled head (as Fire Emblem: Three Houses draws them).
    Arc,
    /// [`Arc`](Self::Arc)s, and a frame inside the threatened tile.
    ArcAndFrame,
}

/// How far above the middle of its two ends an arc's bend is pulled, as a
/// part of the distance between them. *Tunable.*
pub const ARC_BOW: f32 = 0.4;

/// How far short of the tile's middle an arc stops, in pixels. *Tunable.*
pub const ARC_TIP_SHORT: f32 = 4.0;

/// How long the sides of an arc's head are, in pixels. *Tunable.*
pub const ARC_HEAD_LEN: f32 = 6.0;

/// The cosine and sine of the angle between each side of an arc's head
/// and the arc (about 34°). *Tunable.*
const ARC_HEAD_TURN: (f32, f32) = (0.83, 0.56);

/// How far past the arc's last point its head's tip reaches, in pixels.
const ARC_HEAD_PAST: f32 = 2.0;

/// About how many pixels apart, along the straight line between its ends,
/// the points of an arc are worked out; straight lines join them.
const ARC_STEP: f32 = 2.0;

/// The mark's width, in pixels.
pub const MARK_W: i32 = 3;

/// The height of the mark's bar, of the gap under it and of its dot.
pub const MARK_BAR_H: i32 = 6;
const MARK_GAP_H: i32 = 1;
const MARK_DOT_H: i32 = 2;

/// Pixels between the mark's lowest pixel and the tile's top edge, so that
/// it clears the head of the unit standing there: any lower, and the mark
/// covers the head. *Tunable.*
pub const MARK_ABOVE: i32 = 3;

/// The mark's height, bar to dot.
pub const MARK_H: i32 = MARK_BAR_H + MARK_GAP_H + MARK_DOT_H;

/// Where on its enemy's tile an arrow starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Start {
    /// In the tile's middle, over the unit's picture.
    Middle,
    /// Where the arrow's line leaves the tile, so that it never covers
    /// the unit's letters (as the path line starts at its unit's edge).
    Edge,
}

/// The colours of the arrows and marks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Colors {
    /// The arrow's line and barbs.
    pub arrow: Rgb,
    /// The mark over an enemy.
    pub mark: Rgb,
    /// The dark edge round both.
    pub edge: Rgb,
}

/// The pixels of the straight line from `a` to `b`, both included, as
/// rectangles one pixel thick: one for each run of pixels in a row (or in a
/// column, for a line more upright than flat), from `a`'s end.
fn line(a: (i32, i32), b: (i32, i32)) -> Vec<PxRect> {
    let (dx, dy) = ((b.0 - a.0).abs(), (b.1 - a.1).abs());
    let (sx, sy) = ((b.0 - a.0).signum(), (b.1 - a.1).signum());
    let flat = dx >= dy;
    let (long, short) = if flat { (dx, dy) } else { (dy, dx) };
    // A run from `from` to `to`, which share a row or a column.
    let run = |from: (i32, i32), to: (i32, i32)| {
        let (x, y) = (from.0.min(to.0), from.1.min(to.1));
        Rect::new(x, y, (to.0 - from.0).abs() + 1, (to.1 - from.1).abs() + 1)
    };
    let mut runs = Vec::new();
    let (mut from, mut at) = (a, a);
    let mut err = long / 2;
    for _ in 0..long {
        err -= short;
        let turn = err < 0;
        if turn {
            err += long;
            runs.push(run(from, at));
        }
        at = match (flat, turn) {
            (true, false) => (at.0 + sx, at.1),
            (false, false) => (at.0, at.1 + sy),
            (_, true) => (at.0 + sx, at.1 + sy),
        };
        if turn {
            from = at;
        }
    }
    runs.push(run(from, at));
    runs
}

/// `r` with one more pixel on every side.
const fn grown(r: PxRect) -> PxRect {
    Rect::new(r.x - 1, r.y - 1, r.w + 2, r.h + 2)
}

/// The furthest from pixel 0 an arrow's end may be, each way: far past any
/// console, and near enough that a [`line`] to it is quick to work out.
const FAR: f32 = 32_000.0;

/// The nearest whole pixel to `(x, y)`, no further than [`FAR`] out.
#[allow(clippy::cast_possible_truncation)] // within `FAR`
fn pixel(x: f32, y: f32) -> (i32, i32) {
    let whole = |v: f32| v.round().clamp(-FAR, FAR) as i32;
    (whole(x), whole(y))
}

/// The arrow from tile `from` (its middle or its edge: `start`) to just
/// short of the middle of tile `to`, on `art` (a grid at the art's size):
/// its line, then its two barbs, as [`line`]s. Nothing for an enemy on the
/// tile itself.
fn arrow(from: Pos, to: Pos, art: &Grid, start: Start) -> Vec<PxRect> {
    let middle = |tile: Pos| {
        let (x, y) = art.tile_px(tile);
        (x + art.tile.0 / 2, y + art.tile.1 / 2)
    };
    let (mid, end) = (middle(from), middle(to));
    #[allow(clippy::cast_precision_loss)] // console pixels
    let (dx, dy) = ((end.0 - mid.0) as f32, (end.1 - mid.1) as f32);
    if from == to {
        return Vec::new();
    }
    let len = dx.hypot(dy);
    // One pixel along the arrow.
    let (ux, uy) = (dx / len, dy / len);
    #[allow(clippy::cast_precision_loss)]
    let (tx, ty) = (end.0 as f32 - ux * TIP_SHORT, end.1 as f32 - uy * TIP_SHORT);
    let tip = pixel(tx, ty);
    let (cos, sin) = BARB_TURN;
    // Back along the arrow, turned to each side.
    let barb = |sin: f32| {
        let (bx, by) = (-ux * cos + uy * sin, -uy * cos - ux * sin);
        pixel(tx + bx * BARB_LEN, ty + by * BARB_LEN)
    };
    let first = match start {
        Start::Middle => mid,
        Start::Edge => {
            // The first pixel along the arrow that is off the enemy's tile.
            let (x, y) = art.tile_px(from);
            let tile = Rect::new(x, y, art.tile.0, art.tile.1);
            #[allow(clippy::cast_precision_loss)]
            let along = |k: i32| pixel(mid.0 as f32 + ux * k as f32, mid.1 as f32 + uy * k as f32);
            let reach = art.tile.0.max(art.tile.1);
            let out = (1..=reach).map(along).find(|&(x, y)| !tile.contains(x, y));
            out.unwrap_or(mid)
        }
    };
    let mut rects = line(first, tip);
    rects.extend(line(tip, barb(sin)));
    rects.extend(line(tip, barb(-sin)));
    rects
}

/// The middle pixel of tile `tile` of `art`.
fn tile_middle(tile: Pos, art: &Grid) -> (i32, i32) {
    let (x, y) = art.tile_px(tile);
    (x + art.tile.0 / 2, y + art.tile.1 / 2)
}

/// `r`, one pixel thicker across its run: below a flat one, right of an
/// upright one.
const fn thick(r: PxRect) -> PxRect {
    if r.w >= r.h {
        Rect::new(r.x, r.y, r.w, r.h + 1)
    } else {
        Rect::new(r.x, r.y, r.w + 1, r.h)
    }
}

/// The pixels inside the triangle `a`, `b`, `c` (its edges included), as
/// one rectangle per row.
fn triangle(a: (i32, i32), b: (i32, i32), c: (i32, i32)) -> Vec<PxRect> {
    // Which side of the edge from `p` to `q` the pixel `r` is on.
    let side = |p: (i32, i32), q: (i32, i32), r: (i32, i32)| {
        i64::from(q.0 - p.0) * i64::from(r.1 - p.1) - i64::from(q.1 - p.1) * i64::from(r.0 - p.0)
    };
    let inside = |r: (i32, i32)| {
        let (d1, d2, d3) = (side(a, b, r), side(b, c, r), side(c, a, r));
        let neg = d1 < 0 || d2 < 0 || d3 < 0;
        let pos = d1 > 0 || d2 > 0 || d3 > 0;
        !(neg && pos)
    };
    let (x0, x1) = (a.0.min(b.0).min(c.0), a.0.max(b.0).max(c.0));
    let (y0, y1) = (a.1.min(b.1).min(c.1), a.1.max(b.1).max(c.1));
    let mut rows = Vec::new();
    for y in y0..=y1 {
        let mut xs = (x0..=x1).filter(|&x| inside((x, y)));
        if let Some(first) = xs.next() {
            let last = xs.next_back().unwrap_or(first);
            rows.push(Rect::new(first, y, last - first + 1, 1));
        }
    }
    rows
}

/// The arc from tile `from` (its middle or its edge: `start`) to just
/// short of the middle of tile `to`, on `art`: a 2-pixel curve bowing up
/// the screen by [`ARC_BOW`], then its filled head. Nothing for an enemy
/// on the tile itself.
#[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)] // console pixels
fn arc(from: Pos, to: Pos, art: &Grid, start: Start) -> Vec<PxRect> {
    if from == to {
        return Vec::new();
    }
    let (a, b) = (tile_middle(from, art), tile_middle(to, art));
    let (ax, ay, bx, by) = (a.0 as f32, a.1 as f32, b.0 as f32, b.1 as f32);
    let len = (bx - ax).hypot(by - ay);
    let (cx, cy) = (f32::midpoint(ax, bx), f32::midpoint(ay, by) - ARC_BOW * len);
    // The curve at `t` (0 at the enemy, 1 at the tile), and which way it
    // runs there.
    let at = |t: f32| {
        let u = 1.0 - t;
        (
            u * u * ax + 2.0 * u * t * cx + t * t * bx,
            u * u * ay + 2.0 * u * t * cy + t * t * by,
        )
    };
    let along = |t: f32| {
        let u = 1.0 - t;
        (u * (cx - ax) + t * (bx - cx), u * (cy - ay) + t * (by - cy))
    };
    // A point every [`ARC_STEP`] pixels or so, joined by straight lines.
    let steps = (len / ARC_STEP) as i32 + 1;
    let mut ts: Vec<f32> = (0..=steps).map(|i| i as f32 / steps as f32).collect();
    // Up to the last point that is far enough from the tile's middle.
    let far = |&t: &f32| {
        let (x, y) = at(t);
        (x - bx).hypot(y - by) >= ARC_TIP_SHORT
    };
    let keep = ts.iter().rposition(far).map_or(ts.len(), |last| last + 1);
    ts.truncate(keep);
    if start == Start::Edge {
        // From the first point off the enemy's tile.
        let (x, y) = art.tile_px(from);
        let tile = Rect::new(x, y, art.tile.0, art.tile.1);
        let on = |&t: &f32| {
            let (x, y) = at(t);
            let (x, y) = pixel(x, y);
            tile.contains(x, y)
        };
        let first = ts.iter().position(|t| !on(t)).unwrap_or(0);
        ts.drain(..first);
    }
    let points: Vec<(i32, i32)> = ts
        .iter()
        .map(|&t| at(t))
        .map(|(x, y)| pixel(x, y))
        .collect();
    let mut rects: Vec<PxRect> = points
        .windows(2)
        .flat_map(|w| line(w[0], w[1]))
        .map(thick)
        .collect();
    // The head, pointing the way the curve runs at its last point.
    let end = ts.last().copied().unwrap_or(1.0);
    let ((ex, ey), (dx, dy)) = (at(end), along(end));
    let d = dx.hypot(dy);
    let (ux, uy) = (dx / d, dy / d);
    let (tx, ty) = (ex + ux * ARC_HEAD_PAST, ey + uy * ARC_HEAD_PAST);
    let (cos, sin) = ARC_HEAD_TURN;
    let corner = |sin: f32| {
        let (bx, by) = (-ux * cos + uy * sin, -uy * cos - ux * sin);
        pixel(tx + bx * ARC_HEAD_LEN, ty + by * ARC_HEAD_LEN)
    };
    rects.extend(triangle(pixel(tx, ty), corner(sin), corner(-sin)));
    rects
}

/// The frame inside tile `tile` of `art`: a 1-pixel ring a pixel in from
/// its edge (its dark edge then fills the pixel each side).
fn frame(tile: Pos, art: &Grid) -> [PxRect; 4] {
    let (x, y) = art.tile_px(tile);
    let (w, h) = art.tile;
    [
        Rect::new(x + 1, y + 1, w - 2, 1),
        Rect::new(x + 1, y + h - 2, w - 2, 1),
        Rect::new(x + 1, y + 2, 1, h - 4),
        Rect::new(x + w - 2, y + 2, 1, h - 4),
    ]
}

/// The mark over tile `tile` of `art` (a grid at the art's size, its view's
/// top at pixel 0): its bar and its dot, centred across the tile, the dot's
/// last row [`MARK_ABOVE`] pixels clear of the tile's top; moved down to
/// keep its dark edge inside the view on the view's top rows.
fn mark(tile: Pos, art: &Grid) -> [PxRect; 2] {
    let (x, y) = art.tile_px(tile);
    let x = x + (art.tile.0 - MARK_W) / 2;
    // Its top row; row 0 is the dark edge's on the view's top row.
    let top = (y - MARK_ABOVE - MARK_H).max(1);
    [
        Rect::new(x, top, MARK_W, MARK_BAR_H),
        Rect::new(x, top + MARK_BAR_H + MARK_GAP_H, MARK_W, MARK_DOT_H),
    ]
}

/// The overlays drawing `threat` on `grid`, all `Over` the glyphs: every
/// arrow's dark edge, then the arrows (each from its enemy's tile at
/// `start`); then every mark's dark edge and the marks. Clipped to the
/// tiles of `grid`. On a zoomed grid every pixel is a square of the zoom's.
/// The arrows are [straight](Shape::Straight): [`threat_overlays_shaped`]
/// draws another shape.
pub fn threat_overlays(
    threat: &ThreatView,
    grid: &Grid,
    start: Start,
    colors: Colors,
) -> Vec<Overlay> {
    threat_overlays_shaped(threat, grid, start, Shape::Straight, colors)
}

/// The overlays drawing `threat` on `grid` as [`threat_overlays`] does,
/// its arrows in `shape`: with [`Shape::ArcAndFrame`], the threatened
/// tile's frame (and its dark edge) goes with the arrows.
pub fn threat_overlays_shaped(
    threat: &ThreatView,
    grid: &Grid,
    start: Start,
    shape: Shape,
    colors: Colors,
) -> Vec<Overlay> {
    let view = grid.bounds();
    let art = grid.at_art_size();
    let mut out = Vec::new();
    let mut add = |rect: PxRect, color: Rgb| {
        if let Some(rect) = grid.zoomed(grid.corner, rect).intersect(&view) {
            out.push(Overlay::new(rect, color, Layer::Over).with_sort(SortKey::UI));
        }
    };
    let draw = |enemy: Pos| match shape {
        Shape::Straight => arrow(enemy, threat.tile, &art, start),
        _ => arc(enemy, threat.tile, &art, start),
    };
    let mut arrows: Vec<PxRect> = threat.enemies.iter().flat_map(|&e| draw(e)).collect();
    if shape == Shape::ArcAndFrame && !threat.enemies.is_empty() {
        arrows.extend(frame(threat.tile, &art));
    }
    for &rect in &arrows {
        add(grown(rect), colors.edge);
    }
    for &rect in &arrows {
        add(rect, colors.arrow);
    }
    let shown = threat.enemies.iter().filter(|&&e| art.offset(e).is_some());
    let marks: Vec<[PxRect; 2]> = shown.map(|&enemy| mark(enemy, &art)).collect();
    for [bar, _] in &marks {
        // One dark box behind both.
        let both = Rect::new(bar.x, bar.y, MARK_W, MARK_H);
        add(grown(both), colors.edge);
    }
    for part in marks.iter().flatten() {
        add(*part, colors.mark);
    }
    out
}

/// Paints `scene`'s threat arrows and marks, if it has any, on `grid`, in
/// `colors` ([`Looks::threat`](super::Looks::threat)), each arrow from its
/// enemy's tile at `start`, [straight](Shape::Straight).
pub fn paint<U>(
    scene: &MapScene<U, impl Sized>,
    grid: &Grid,
    start: Start,
    colors: Colors,
    buf: &mut GlyphBuffer,
) {
    paint_shaped(scene, grid, start, Shape::Straight, colors, buf);
}

/// Paints `scene`'s threat arrows and marks as [`paint`] does, its arrows
/// in `shape`.
pub fn paint_shaped<U>(
    scene: &MapScene<U, impl Sized>,
    grid: &Grid,
    start: Start,
    shape: Shape,
    colors: Colors,
    buf: &mut GlyphBuffer,
) {
    let Some(threat) = &scene.threat else {
        return;
    };
    for overlay in threat_overlays_shaped(threat, grid, start, shape, colors) {
        buf.add_overlay(overlay);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const COLORS: Colors = Colors {
        arrow: Rgb::new(255, 0, 0),
        mark: Rgb::new(255, 255, 0),
        edge: Rgb::new(0, 0, 0),
    };

    fn p(x: i32, y: i32) -> Pos {
        Pos::new(x, y)
    }

    /// A 10 × 10 view from tile (0, 0) at pixel (0, 0), 16 px tiles.
    fn grid() -> Grid {
        Grid::top_down(p(0, 0), (16, 16)).with_tiles((10, 10))
    }

    fn threat(tile: Pos, enemies: &[Pos]) -> ThreatView {
        ThreatView {
            tile,
            enemies: enemies.to_vec(),
        }
    }

    /// The overlays of `threat` on `grid` in `color`, as `(x, y, w, h)`.
    fn rects(threat: &ThreatView, grid: &Grid, color: Rgb) -> Vec<(i32, i32, i32, i32)> {
        let overlays = threat_overlays(threat, grid, Start::Middle, COLORS);
        assert!(overlays.iter().all(|o| o.layer == Layer::Over));
        let of = overlays.iter().filter(|o| o.color == color);
        of.map(|o| (o.rect.x, o.rect.y, o.rect.w, o.rect.h))
            .collect()
    }

    /// The tints are a mark of the interface (ADR-0245): a game's unit
    /// keyed in [`SortKey::UNITS`] and added after them is drawn under them.
    #[test]
    fn a_unit_added_after_the_tints_is_drawn_under_them() {
        use crate::frame::glyph_buffer::Cell;
        let tints = threat_overlays(&threat(p(2, 2), &[p(4, 2)]), &grid(), Start::Middle, COLORS);
        assert!(tints.len() >= 2, "{tints:?}");
        assert!(tints.iter().all(|o| o.sort == SortKey::UI));
        let mut buf = GlyphBuffer::new(20, 10, Cell::new(' ', COLORS.mark, COLORS.edge));
        for &tint in &tints {
            buf.add_overlay(tint);
        }
        let unit_color = Rgb::new(1, 2, 3);
        let unit = Overlay::new(Rect::new(32, 32, 16, 16), unit_color, Layer::Over)
            .with_sort(SortKey::UNITS.with_y(47));
        buf.add_overlay(unit);
        buf.seal();
        let drawn = buf.overlays();
        assert_eq!(drawn.first(), Some(&unit));
        assert_eq!(drawn.len(), tints.len() + 1);
    }

    /// Every pixel the rectangles cover.
    fn pixels(rects: &[PxRect]) -> Vec<(i32, i32)> {
        let all = rects.iter().flat_map(|r| {
            (r.y..r.y + r.h).flat_map(move |y| (r.x..r.x + r.w).map(move |x| (x, y)))
        });
        all.collect()
    }

    #[test]
    fn a_line_is_one_rectangle_per_run_of_pixels() {
        // Flat and upright: one run, whichever way it is drawn.
        assert_eq!(line((2, 5), (9, 5)), [Rect::new(2, 5, 8, 1)]);
        assert_eq!(line((9, 5), (2, 5)), [Rect::new(2, 5, 8, 1)]);
        assert_eq!(line((4, 1), (4, 6)), [Rect::new(4, 1, 1, 6)]);
        assert_eq!(line((4, 6), (4, 1)), [Rect::new(4, 1, 1, 6)]);
        assert_eq!(line((3, 3), (3, 3)), [Rect::new(3, 3, 1, 1)]);
        // 9 across, 2 down: three runs, the middle one longest.
        assert_eq!(
            line((0, 0), (9, 2)),
            [
                Rect::new(0, 0, 3, 1),
                Rect::new(3, 1, 4, 1),
                Rect::new(7, 2, 3, 1)
            ]
        );
        // The same line the other way up and backwards.
        assert_eq!(
            line((9, 0), (0, 2)),
            [
                Rect::new(7, 0, 3, 1),
                Rect::new(3, 1, 4, 1),
                Rect::new(0, 2, 3, 1)
            ]
        );
        // More upright than flat: runs down columns.
        assert_eq!(
            line((0, 0), (1, 5)),
            [Rect::new(0, 0, 1, 3), Rect::new(1, 3, 1, 3)]
        );
        assert_eq!(
            line((1, 5), (0, 0)),
            [Rect::new(1, 3, 1, 3), Rect::new(0, 0, 1, 3)]
        );
        // The diagonal: a pixel a run.
        let diagonal = line((0, 0), (3, 3));
        assert_eq!(pixels(&diagonal), [(0, 0), (1, 1), (2, 2), (3, 3)]);
        assert_eq!(diagonal.len(), 4);
    }

    #[test]
    fn a_pixel_is_the_nearest_one_and_never_far_off_the_console() {
        assert_eq!(pixel(2.4, -2.6), (2, -3));
        assert_eq!(pixel(2.5, 7.0), (3, 7));
        assert_eq!(pixel(f32::INFINITY, f32::NEG_INFINITY), (32_000, -32_000));
        assert_eq!(pixel(1e9, -1e9), (32_000, -32_000));
        assert_eq!(pixel(f32::NAN, 31_999.6), (0, 32_000));
    }

    #[test]
    fn a_line_has_one_pixel_per_step_from_end_to_end() {
        for (a, b) in [
            ((0, 0), (40, 13)),
            ((40, 13), (0, 0)),
            ((5, 30), (9, -7)),
            ((-3, 2), (20, 2)),
            ((7, 7), (-9, 23)),
        ] {
            let runs = line(a, b);
            assert!(runs.iter().all(|r| r.w == 1 || r.h == 1), "{a:?} {b:?}");
            let px = pixels(&runs);
            let steps = (b.0 - a.0).abs().max((b.1 - a.1).abs());
            assert_eq!(px.len(), usize::try_from(steps).unwrap() + 1, "{a:?} {b:?}");
            assert!(px.contains(&a) && px.contains(&b), "{a:?} {b:?}");
            // Each run starts a pixel on, across and along, from the last.
            for pair in runs.windows(2) {
                let grown = grown(pair[0]);
                assert!(grown.intersect(&pair[1]).is_some(), "{pair:?}");
                assert_eq!(pair[0].intersect(&pair[1]), None, "{pair:?}");
            }
        }
    }

    #[test]
    fn an_arrow_runs_from_the_enemys_middle_to_just_short_of_the_tiles() {
        // The enemy three tiles east of the tile, on its row: tile (1, 1)
        // spans pixels 16..32, its middle is (24, 24); the enemy's, (72, 24).
        let t = threat(p(1, 1), &[p(4, 1)]);
        let red = rects(&t, &grid(), COLORS.arrow);
        // The line stops 3 px short of the middle; the barbs go back from
        // its tip, down and up: 4 px long, about 35° off the line.
        assert_eq!(red[0], (27, 24, 46, 1));
        assert_eq!(
            &red[1..],
            [(27, 24, 1, 1), (28, 25, 2, 1), (30, 26, 1, 1)]
                .into_iter()
                .chain([(27, 24, 1, 1), (28, 23, 2, 1), (30, 22, 1, 1)])
                .collect::<Vec<_>>()
        );
        // The dark edge: every rectangle a pixel bigger each way, under
        // all the red.
        let all = threat_overlays(&t, &grid(), Start::Middle, COLORS);
        let dark: Vec<_> = all.iter().take_while(|o| o.color == COLORS.edge).collect();
        assert_eq!(dark.len(), red.len());
        assert_eq!(dark[0].rect, Rect::new(26, 23, 48, 3));
        for (edge, line) in dark.iter().zip(&red) {
            let r = edge.rect;
            assert_eq!((r.x + 1, r.y + 1, r.w - 2, r.h - 2), *line);
        }
        let reds = &all[dark.len()..dark.len() + red.len()];
        assert!(reds.iter().all(|o| o.color == COLORS.arrow));
    }

    #[test]
    fn arrows_point_at_the_tile_from_any_side() {
        // The tip, where the line ends and both barbs start: 3 px from the
        // middle of tile (4, 4), (72, 72), towards the enemy.
        let tip = |enemy: Pos| {
            let px = pixels(&arrow(enemy, p(4, 4), &grid(), Start::Middle));
            // From the enemy's middle.
            assert!(px.contains(&(enemy.x * 16 + 8, enemy.y * 16 + 8)));
            let thrice = |q: &&(i32, i32)| px.iter().filter(|r| r == q).count() == 3;
            *px.iter().find(thrice).unwrap()
        };
        assert_eq!(tip(p(7, 4)), (75, 72));
        assert_eq!(tip(p(1, 4)), (69, 72));
        assert_eq!(tip(p(4, 1)), (72, 69));
        assert_eq!(tip(p(4, 8)), (72, 75));
        // Diagonally: 3 px back along the line, to the nearest pixel.
        assert_eq!(tip(p(6, 6)), (74, 74));
        assert_eq!(tip(p(2, 2)), (70, 70));
        assert_eq!(tip(p(6, 2)), (74, 70));
        // An enemy next to the tile still has its arrow.
        assert_eq!(tip(p(5, 4)), (75, 72));
        // One on the tile itself (it can't be) has none.
        for start in [Start::Middle, Start::Edge] {
            let found = arrow(p(4, 4), p(4, 4), &grid(), start);
            assert!(found.is_empty(), "{found:?}");
        }
        let none = threat(p(4, 4), &[p(4, 4)]);
        let found = rects(&none, &grid(), COLORS.arrow);
        assert!(found.is_empty(), "{found:?}");
    }

    #[test]
    fn barbs_are_four_pixels_back_from_the_tip_on_both_sides() {
        let t = threat(p(4, 4), &[p(4, 1)]);
        let red = rects(&t, &grid(), COLORS.arrow);
        // Down the column x 72 from the enemy's middle (y 24) to the tip.
        assert_eq!(red[0], (72, 24, 1, 46));
        // Each barb: from the tip (72, 69) up and out, to x 70 and x 74.
        let barb = |x: i32, end: i32| [(72, 69, 1, 1), (x, 67, 1, 2), (end, 66, 1, 1)];
        assert_eq!(red[1..4], barb(73, 74));
        assert_eq!(red[4..], barb(71, 70));
    }

    #[test]
    fn an_arrow_from_the_edge_starts_on_the_first_pixel_off_the_enemys_tile() {
        // The first run of the arrow from each side of tile (4, 4), which
        // spans pixels 64..80 both ways: the enemy's tile is left clear.
        let first = |enemy: Pos, start| {
            let all = arrow(enemy, p(4, 4), &grid(), start);
            let (x, y) = grid().tile_px(enemy);
            let tile = Rect::new(x, y, 16, 16);
            let clear = pixels(&all).iter().all(|&(x, y)| !tile.contains(x, y));
            assert_eq!(clear, start == Start::Edge, "{enemy:?}");
            all[0]
        };
        // East, on the row: from the middle of the enemy's tile (x 120)...
        assert_eq!(first(p(7, 4), Start::Middle), Rect::new(75, 72, 46, 1));
        // ...or from the pixel left of that tile (x 112..128).
        assert_eq!(first(p(7, 4), Start::Edge), Rect::new(75, 72, 37, 1));
        assert_eq!(first(p(1, 4), Start::Edge), Rect::new(32, 72, 38, 1));
        assert_eq!(first(p(4, 1), Start::Edge), Rect::new(72, 32, 1, 38));
        assert_eq!(first(p(4, 8), Start::Edge), Rect::new(72, 75, 1, 53));
        // Diagonally: out through the tile's corner.
        assert_eq!(first(p(6, 6), Start::Edge), Rect::new(95, 95, 1, 1));
        assert_eq!(first(p(2, 2), Start::Edge), Rect::new(48, 48, 1, 1));
        // Next to the tile, there are 5 px left of the arrow, and its barbs.
        assert_eq!(first(p(5, 4), Start::Edge), Rect::new(75, 72, 5, 1));
        let barbs = arrow(p(5, 4), p(4, 4), &grid(), Start::Edge);
        assert_eq!(barbs.len(), 7);
        // The rest of the arrow is the same from either start.
        let (edge, middle) = (
            arrow(p(7, 4), p(4, 4), &grid(), Start::Edge),
            arrow(p(7, 4), p(4, 4), &grid(), Start::Middle),
        );
        assert_eq!(edge[1..], middle[1..]);
    }

    #[test]
    fn a_mark_sits_above_each_enemy_clear_of_its_head() {
        // Tile (4, 3) spans x 64..80 from y 48: the mark is 3 px wide in
        // its middle; its dot ends 3 px clear of the tile's top.
        let t = threat(p(1, 5), &[p(4, 3), p(6, 5)]);
        let yellow = rects(&t, &grid(), COLORS.mark);
        assert_eq!(
            yellow,
            [
                (70, 36, 3, 6),
                (70, 43, 3, 2),
                (102, 68, 3, 6),
                (102, 75, 3, 2)
            ]
        );
        assert_eq!((MARK_H, 48 - MARK_ABOVE - MARK_H), (9, 36));
        // One dark box behind each, a pixel bigger each way; the boxes
        // before the marks, after every arrow.
        let all = threat_overlays(&t, &grid(), Start::Middle, COLORS);
        let n = all.len();
        let tail: Vec<_> = all[n - 6..].iter().map(|o| (o.rect, o.color)).collect();
        assert_eq!(tail[0], (Rect::new(69, 35, 5, 11), COLORS.edge));
        assert_eq!(tail[1], (Rect::new(101, 67, 5, 11), COLORS.edge));
        assert!(tail[2..].iter().all(|&(_, c)| c == COLORS.mark));
        assert!(all[..n - 6].iter().all(|o| o.color != COLORS.mark));
    }

    #[test]
    fn a_mark_on_the_views_top_row_moves_down_to_stay_inside() {
        let t = threat(p(1, 5), &[p(4, 0)]);
        let yellow = rects(&t, &grid(), COLORS.mark);
        assert_eq!(yellow, [(70, 1, 3, 6), (70, 8, 3, 2)]);
        let dark = rects(&t, &grid(), COLORS.edge);
        assert_eq!(dark[dark.len() - 1], (69, 0, 5, 11));
        // The second row has room for all but one row of it.
        let t = threat(p(1, 5), &[p(4, 1)]);
        let yellow = rects(&t, &grid(), COLORS.mark);
        assert_eq!(yellow, [(70, 4, 3, 6), (70, 11, 3, 2)]);
    }

    #[test]
    fn an_enemy_outside_the_view_has_its_arrow_cut_at_the_edge_and_no_mark() {
        // A 4 × 4 view of 16 px tiles from tile (2, 2), at pixel (8, 4).
        let view = Grid::top_down(p(2, 2), (16, 16))
            .with_corner((8, 4))
            .with_tiles((4, 4));
        // The enemy is on the tile's row, three tiles past the right edge.
        let t = threat(p(3, 3), &[p(8, 3)]);
        let found = rects(&t, &view, COLORS.mark);
        assert!(found.is_empty(), "{found:?}");
        let red = rects(&t, &view, COLORS.arrow);
        // From the tip, 3 px right of the tile's middle (32, 28), to the
        // view's right edge at x 72.
        assert_eq!(red[0], (35, 28, 37, 1));
        let bounds = view.bounds();
        assert_eq!(bounds, Rect::new(8, 4, 64, 64));
        for o in threat_overlays(&t, &view, Start::Middle, COLORS) {
            assert_eq!(o.rect.intersect(&bounds), Some(o.rect), "{o:?}");
        }
        // The same enemy in a view that holds it: the whole arrow, marked.
        let wide = Grid {
            tiles: (8, 4),
            ..view
        };
        assert_eq!(rects(&t, &wide, COLORS.arrow)[0], (35, 28, 78, 1));
        assert_eq!(rects(&t, &wide, COLORS.mark).len(), 2);
        // The tile itself outside the view: what crosses the view is drawn.
        let t = threat(p(0, 3), &[p(4, 3)]);
        let red = rects(&t, &view, COLORS.arrow);
        assert_eq!(red, [(8, 28, 41, 1)]);
        assert_eq!(rects(&t, &view, COLORS.mark).len(), 2);
    }

    #[test]
    fn on_a_zoomed_grid_every_pixel_is_a_square_of_the_zooms() {
        let t = threat(p(1, 3), &[p(4, 1), p(3, 0)]);
        let once = threat_overlays(&t, &grid(), Start::Edge, COLORS);
        let zoomed = Grid {
            corner: (8, 16),
            tile: (32, 32),
            scale: 2,
            ..grid()
        };
        let twice = threat_overlays(&t, &zoomed, Start::Edge, COLORS);
        let doubled: Vec<Overlay> = once
            .iter()
            .map(|o| {
                let r = o.rect;
                let rect = Rect::new(8 + 2 * r.x, 16 + 2 * r.y, 2 * r.w, 2 * r.h);
                Overlay::new(rect, o.color, o.layer).with_sort(o.sort)
            })
            .collect();
        assert_eq!(twice, doubled);
        assert!(!twice.is_empty(), "{twice:?}");
    }

    #[test]
    fn the_geometry_follows_the_tile_size() {
        // 24 × 20 tiles: tile (1, 1) spans 24..48 × 20..40, middle (36, 30).
        let big = Grid {
            tile: (24, 20),
            ..grid()
        };
        let t = threat(p(1, 1), &[p(3, 1)]);
        assert_eq!(rects(&t, &big, COLORS.arrow)[0], (39, 30, 46, 1));
        // The mark in the middle of tile (3, 1): x 72..96.
        assert_eq!(rects(&t, &big, COLORS.mark)[0], (82, 8, 3, 6));
    }

    #[test]
    fn paint_adds_the_scenes_threat_over_everything_and_nothing_without_one() {
        let mut scene = MapScene::<crate::toy::grid::Piece>::new(p(0, 0), (10, 10));
        let blank = || {
            let c = crate::frame::glyph_buffer::Cell::new('.', COLORS.edge, COLORS.edge);
            GlyphBuffer::new(20, 10, c)
        };
        let mut buf = blank();
        paint(&scene, &grid(), Start::Middle, COLORS, &mut buf);
        assert_eq!(buf, blank());
        let t = threat(p(1, 1), &[p(4, 2), p(0, 5)]);
        scene.threat = Some(t.clone());
        paint(&scene, &grid(), Start::Edge, COLORS, &mut buf);
        assert_eq!(
            buf.overlays(),
            threat_overlays(&t, &grid(), Start::Edge, COLORS)
        );
        let found = buf.overlays();
        assert!(!found.is_empty(), "{found:?}");
    }

    /// The colored rectangles of `threat` on `grid` drawn in `shape`.
    fn shaped(threat: &ThreatView, start: Start, shape: Shape) -> Vec<PxRect> {
        let all = threat_overlays_shaped(threat, &grid(), start, shape, COLORS);
        assert!(all.iter().all(|o| o.layer == Layer::Over));
        all.iter()
            .filter(|o| o.color == COLORS.arrow)
            .map(|o| o.rect)
            .collect()
    }

    #[test]
    fn straight_is_the_default_and_what_threat_overlays_draws() {
        assert_eq!(Shape::default(), Shape::Straight);
        let t = threat(p(1, 1), &[p(4, 2), p(0, 5)]);
        for start in [Start::Middle, Start::Edge] {
            assert_eq!(
                threat_overlays_shaped(&t, &grid(), start, Shape::Straight, COLORS),
                threat_overlays(&t, &grid(), start, COLORS)
            );
        }
    }

    #[test]
    fn an_arc_bows_up_from_the_enemy_and_stops_short_of_the_tile_under_its_head() {
        // The enemy three tiles east of tile (4, 4): middles (120, 72) and
        // (72, 72).
        let t = threat(p(4, 4), &[p(7, 4)]);
        let px = pixels(&shaped(&t, Start::Middle, Shape::Arc));
        assert!(px.contains(&(120, 72)), "starts in the enemy's middle");
        // Bowing up: its highest pixel is above both ends by most of
        // 0.4 × 48 / 2 (the curve's peak is half its control point's).
        let top = px.iter().map(|q| q.1).min().unwrap();
        assert!((60..=64).contains(&top), "{top}");
        assert!(px.iter().all(|q| q.1 <= 73), "never below the ends");
        // The head's tip is the nearest it comes to the tile's middle: 2 px
        // past the arc's end, which stops 4 px short.
        let near = |q: &(i32, i32)| (q.0 - 72).pow(2) + (q.1 - 72).pow(2);
        let nearest = px.iter().map(near).min().unwrap();
        assert!((1..=9).contains(&nearest), "{nearest}");
        assert!(!px.contains(&(72, 72)));
        // A filled head: some row of it is wider than the 2-pixel line.
        let rows = shaped(&t, Start::Middle, Shape::Arc);
        assert!(rows.iter().any(|r| r.h == 1 && r.w >= 4), "{rows:?}");
        // The same from the west, mirrored.
        let west = threat(p(4, 4), &[p(1, 4)]);
        let wpx = pixels(&shaped(&west, Start::Middle, Shape::Arc));
        assert!(wpx.contains(&(24, 72)));
        assert_eq!(wpx.iter().map(|q| q.1).min().unwrap(), top);
    }

    #[test]
    fn an_arc_is_two_pixels_thick_and_edged_dark_under_all_the_color() {
        let t = threat(p(1, 1), &[p(6, 3)]);
        let all = threat_overlays_shaped(&t, &grid(), Start::Middle, Shape::Arc, COLORS);
        let dark: Vec<_> = all.iter().take_while(|o| o.color == COLORS.edge).collect();
        let red = shaped(&t, Start::Middle, Shape::Arc);
        assert_eq!(dark.len(), red.len());
        for (edge, line) in dark.iter().zip(&red) {
            assert_eq!(edge.rect, grown(*line));
        }
        // Every run of the line is 2 pixels across (the head's rows 1).
        let line: Vec<_> = red.iter().filter(|r| r.w.min(r.h) != 1).collect();
        assert_ne!(line.len(), 0);
        assert!(line.iter().all(|r| r.w.min(r.h) == 2), "{line:?}");
    }

    #[test]
    fn an_arc_from_a_tiles_edge_leaves_the_enemys_tile_clear() {
        let tile = Rect::new(112, 64, 16, 16); // tile (7, 4)
        let t = threat(p(4, 4), &[p(7, 4)]);
        let px = pixels(&shaped(&t, Start::Edge, Shape::Arc));
        // Inside the tile, at most the line's second pixel row at its rim.
        let inner = Rect::new(113, 65, 14, 14);
        assert!(px.iter().all(|&(x, y)| !inner.contains(x, y)), "{px:?}");
        assert!(px.iter().any(|&(x, y)| !tile.contains(x, y)));
        // Next to the tile, an arc still has its head.
        let next = threat(p(4, 4), &[p(5, 4)]);
        assert_ne!(shaped(&next, Start::Edge, Shape::Arc).len(), 0);
        // None for an enemy on the tile itself.
        let none = threat(p(4, 4), &[p(4, 4)]);
        assert_eq!(shaped(&none, Start::Middle, Shape::Arc), []);
    }

    #[test]
    fn arc_and_frame_adds_a_ring_inside_the_threatened_tile_only() {
        let t = threat(p(1, 1), &[p(4, 2)]);
        let arcs = shaped(&t, Start::Middle, Shape::Arc);
        let framed = shaped(&t, Start::Middle, Shape::ArcAndFrame);
        // Tile (1, 1): 16..32 each way; the ring a pixel inside it.
        let ring = [
            Rect::new(17, 17, 14, 1),
            Rect::new(17, 30, 14, 1),
            Rect::new(17, 18, 1, 12),
            Rect::new(30, 18, 1, 12),
        ];
        assert_eq!(framed.len(), arcs.len() + 4);
        assert_eq!(&framed[arcs.len()..], ring);
        // Its dark edge fills the tile's rim and the pixel inside the ring.
        let all = threat_overlays_shaped(&t, &grid(), Start::Middle, Shape::ArcAndFrame, COLORS);
        let dark: Vec<_> = all.iter().filter(|o| o.color == COLORS.edge).collect();
        assert!(dark.iter().any(|o| o.rect == Rect::new(16, 16, 16, 3)));
        // No enemy, nothing at all.
        let alone = threat(p(1, 1), &[]);
        let found =
            threat_overlays_shaped(&alone, &grid(), Start::Middle, Shape::ArcAndFrame, COLORS);
        assert!(found.is_empty(), "{found:?}");
    }

    #[test]
    fn a_run_is_made_thicker_across_itself() {
        // A flat run grows a row below; an upright one a column right.
        assert_eq!(thick(Rect::new(2, 3, 5, 1)), Rect::new(2, 3, 5, 2));
        assert_eq!(thick(Rect::new(2, 3, 1, 5)), Rect::new(2, 3, 2, 5));
        // A single pixel counts as flat.
        assert_eq!(thick(Rect::new(4, 4, 1, 1)), Rect::new(4, 4, 1, 2));
    }

    #[test]
    fn a_triangle_is_its_rows_with_its_corners() {
        let rows = triangle((0, 0), (4, 4), (0, 4));
        assert_eq!(rows.len(), 5);
        assert_eq!(rows[0], Rect::new(0, 0, 1, 1));
        assert_eq!(rows[4], Rect::new(0, 4, 5, 1));
        // A flat one is a single row; one pixel, one pixel.
        assert_eq!(triangle((0, 2), (5, 2), (3, 2)), [Rect::new(0, 2, 6, 1)]);
        assert_eq!(triangle((1, 1), (1, 1), (1, 1)), [Rect::new(1, 1, 1, 1)]);
    }

    #[test]
    fn paint_shaped_draws_the_shape_it_is_given() {
        let mut scene = MapScene::<crate::toy::grid::Piece>::new(p(0, 0), (10, 10));
        let blank = || {
            let c = crate::frame::glyph_buffer::Cell::new('.', COLORS.edge, COLORS.edge);
            GlyphBuffer::new(20, 10, c)
        };
        let mut buf = blank();
        paint_shaped(&scene, &grid(), Start::Edge, Shape::Arc, COLORS, &mut buf);
        assert_eq!(buf, blank());
        let t = threat(p(1, 1), &[p(4, 2)]);
        scene.threat = Some(t.clone());
        paint_shaped(
            &scene,
            &grid(),
            Start::Edge,
            Shape::ArcAndFrame,
            COLORS,
            &mut buf,
        );
        assert_eq!(
            buf.overlays(),
            threat_overlays_shaped(&t, &grid(), Start::Edge, Shape::ArcAndFrame, COLORS)
        );
    }

    /// `arc` as `(x, y, w, h)`s, to tile (3, 5) of the 16-px [`grid`].
    fn arc_rects(from: Pos, start: Start) -> Vec<(i32, i32, i32, i32)> {
        let found = arc(from, p(3, 5), &grid(), start);
        found.iter().map(|r| (r.x, r.y, r.w, r.h)).collect()
    }

    /// How many rectangles, and the sums of their x, their y and their
    /// areas: a fingerprint that a change to any pixel of an arc moves.
    fn fingerprint(rects: &[(i32, i32, i32, i32)]) -> (usize, i32, i32, i32) {
        let sum = |f: fn(&(i32, i32, i32, i32)) -> i32| rects.iter().map(f).sum::<i32>();
        (rects.len(), sum(|r| r.0), sum(|r| r.1), sum(|r| r.2 * r.3))
    }

    /// Pinned by hand from the first run: a change to where
    /// an arc's pixels are is a change to the look, and should be meant.
    #[test]
    fn arcs_are_where_they_were() {
        // From below and to the right, from the tile's edge: every pixel.
        assert_eq!(
            arc_rects(p(5, 7), Start::Edge),
            [
                (82, 108, 2, 2),
                (81, 107, 1, 2),
                (81, 106, 2, 2),
                (80, 105, 1, 2),
                (80, 105, 1, 2),
                (79, 104, 1, 2),
                (78, 103, 1, 2),
                (78, 102, 2, 2),
                (77, 101, 1, 2),
                (77, 101, 1, 2),
                (76, 100, 1, 2),
                (75, 99, 1, 2),
                (75, 98, 2, 2),
                (74, 97, 1, 2),
                (74, 97, 1, 2),
                (73, 96, 1, 2),
                (73, 96, 1, 2),
                (72, 95, 1, 2),
                (71, 94, 1, 2),
                (71, 94, 1, 2),
                (70, 93, 1, 2),
                (70, 93, 1, 2),
                (69, 92, 1, 2),
                (68, 92, 2, 2),
                (67, 91, 1, 2),
                (67, 91, 1, 2),
                (66, 90, 1, 2),
                (65, 90, 2, 2),
                (64, 89, 1, 2),
                (63, 89, 2, 2),
                (63, 89, 1, 2),
                (62, 88, 1, 2),
                (60, 88, 3, 2),
                (64, 85, 1, 1),
                (62, 86, 2, 1),
                (60, 87, 4, 1),
                (58, 88, 6, 1),
                (60, 89, 4, 1),
                (61, 90, 3, 1),
                (62, 91, 2, 1),
                (63, 92, 1, 1)
            ]
        );
        // Longer ones, from above, below and the side, by fingerprint.
        assert_eq!(
            fingerprint(&arc_rects(p(7, 1), Start::Middle)),
            (94, 7819, 4507, 260)
        );
        assert_eq!(
            fingerprint(&arc_rects(p(7, 1), Start::Edge)),
            (87, 7018, 4339, 226)
        );
        assert_eq!(
            fingerprint(&arc_rects(p(1, 8), Start::Middle)),
            (57, 2208, 5990, 170)
        );
    }

    #[test]
    fn a_triangle_is_every_pixel_inside_it_whichever_way_round() {
        // Inside or on the edges, by the pixel's side of each edge, worked
        // out with floats.
        let inside = |t: [(i32, i32); 3], (x, y): (i32, i32)| {
            let side = |p: (i32, i32), q: (i32, i32)| {
                let (px, py, qx, qy) = (
                    f64::from(p.0),
                    f64::from(p.1),
                    f64::from(q.0),
                    f64::from(q.1),
                );
                (qx - px) * (f64::from(y) - py) - (qy - py) * (f64::from(x) - px)
            };
            let d = [side(t[0], t[1]), side(t[1], t[2]), side(t[2], t[0])];
            d.iter().all(|&v| v >= 0.0) || d.iter().all(|&v| v <= 0.0)
        };
        let shapes = [
            [(5, 0), (9, 7), (0, 6)],
            [(0, 6), (9, 7), (5, 0)],
            [(2, 9), (8, 1), (1, 1)],
            [(1, 1), (8, 1), (2, 9)],
            [(10, 3), (0, 0), (3, 8)],
        ];
        for t in shapes {
            let got = pixels(&triangle(t[0], t[1], t[2]));
            let want: Vec<(i32, i32)> = (-1..=11)
                .flat_map(|y| (-1..=11).map(move |x| (x, y)))
                .filter(|&q| inside(t, q))
                .collect();
            assert_eq!(got, want, "{t:?}");
            // Each row is one rectangle a pixel high.
            assert!(triangle(t[0], t[1], t[2]).iter().all(|r| r.h == 1), "{t:?}");
        }
    }
}
