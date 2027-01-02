//! The ground a sprite skin paints from its terrain tiles:
//! each tile's own picture, then the look's layers over them
//! (pictures between tiles by the [corner rule](crate::grid::corners),
//! and pictures on tiles), then the pictures the map places by hand on
//! chosen tiles (a lamp, a signpost: standing on their tile, and as tall
//! as their art, so they may reach up over the tiles above), then what
//! tints a tile. The pictures are
//! shaded by the light the scene's map is in, or inside a tile with a
//! light of its own ([`TileView::light`]) by that one; the tints
//! are not.
//!
//! A tile off the map gets no picture, and no part of one: a picture
//! between tiles is drawn only inside the tiles of the map it covers,
//! and not inside those of a terrain its layer skips. It is drawn at its
//! own size (times the zoom), placed by its point and its layer's offset,
//! so it may cover more than the four tiles round its point.
//!
//! Every picture goes through the skin's [`TileMotion`] first, at its
//! tile's place on the map and the scene's clock: a picture with a clip
//! shows the clip's frame then, and the tint over a tile has the shape of
//! the frame shown.

use crate::prelude::*;
use alloc::collections::BTreeSet;
use shuyi_assets::image::{ImageId, ImageRect, Picture};
use shuyi_assets::tileset::{CornerLayer, Layer, Look, TerrainTiles, TileLayer};
use shuyi_core::{Pos, TerrainId};

use super::{side, tile_sprite};
use crate::frame::color::{EngineColor, Rgb, to_channel};
use crate::frame::glyph_buffer::{
    GlyphBuffer, Layer as Depth, Overlay, Paint, PxRect, Rect, Sprite,
};
use crate::grid::corners::{Shown, mix_of};
use crate::grid::glyph::OVERLAY_BLEND;
use crate::grid::layout::Grid;
use crate::grid::motion::TileMotion;
use crate::grid::ranges::RangeShow;

/// How far a range's outline and a raised tile's lit edges go from its
/// color toward white over the pictures, brighter than on the glyph
/// skin's dark ground. *Tunable.*
pub(super) const LIT: f32 = 0.55;
use crate::grid::scene::{MapScene, RangeName, TileView, Tints};
use crate::grid::skin::Looks;

/// Paints `scene`'s ground in `grid` from `terrain`'s tiles, in the look
/// the scene's map asks for (the tiles' own if they lack that one) and in
/// its light (as the pictures are, if `looks` has no such light) or each
/// tile's own, its pictures moving as `motion` says.
pub(super) fn paint<U>(
    looks: &Looks,
    terrain: &TerrainTiles,
    motion: &TileMotion,
    scene: &MapScene<U>,
    grid: &Grid,
    show: RangeShow,
    buf: &mut GlyphBuffer,
) {
    let paint = looks.light(&scene.look.light).unwrap_or(Paint::Image);
    let ground = Ground {
        paint,
        own_lights: own_lights(looks, scene, paint),
        scene,
        grid,
        image: terrain.image,
        look: terrain.look(&scene.look.tiles),
        shown: Shown::of(scene),
        tints: scene.tints(),
        motion,
    };
    ground.paint_tiles(buf);
    for layer in &ground.look.layers {
        match layer {
            Layer::Corners(layer) => ground.paint_corners(layer, buf),
            Layer::Tiles(layer) => ground.paint_singles(layer, buf),
            _ => {}
        }
    }
    ground.paint_props(buf);
    ground.paint_tints(looks, show, buf);
}

/// One scene's ground being painted.
struct Ground<'a, U> {
    scene: &'a MapScene<U>,
    grid: &'a Grid,
    /// The image every picture is in.
    image: ImageId,
    look: &'a Look,
    /// The terrain each tile is drawn as.
    shown: Shown,
    /// How the pictures are coloured: by the map's light.
    paint: Paint,
    /// How they are inside each tile of [`MapScene::tiles`], when a tile has
    /// a light of its own; empty when none has.
    own_lights: Vec<Paint>,
    /// The ranges on each tile.
    tints: Tints,
    /// The pictures that move, on the scene's clock.
    motion: &'a TileMotion,
}

impl<U> Ground<'_, U> {
    /// The pixels of the tile `dx` right of and `dy` below the view's
    /// first, if it is drawn and on the map.
    fn tile(&self, dx: i32, dy: i32) -> Option<PxRect> {
        let (across, down) = self.grid.tiles;
        let drawn = (0..across).contains(&dx) && (0..down).contains(&dy);
        let on_map = self.scene.tile_at(dx, dy)?.terrain.is_some();
        (drawn && on_map).then(|| self.grid.rect_at(dx, dy))
    }

    /// Every drawn tile that is on the map: where it is in the view, and
    /// its pixels.
    fn tiles(&self) -> impl Iterator<Item = (i32, i32, PxRect)> + '_ {
        let (across, down) = self.grid.tiles;
        let places = (0..down).flat_map(move |dy| (0..across).map(move |dx| (dx, dy)));
        places.filter_map(|(dx, dy)| Some((dx, dy, self.tile(dx, dy)?)))
    }

    /// How a picture is coloured inside the tile `dx` right of and `dy`
    /// below the view's first: by its own light, or else the map's.
    fn paint_at(&self, dx: i32, dy: i32) -> Paint {
        let index = self.scene.index(dx, dy);
        let own = index.and_then(|i| self.own_lights.get(i));
        own.copied().unwrap_or(self.paint)
    }

    /// Adds `picture`, drawn on all the pixels `rect` of the tile `dx` right
    /// of and `dy` below the view's first, in that tile's light.
    fn add_on_tile(
        &self,
        picture: Picture,
        (dx, dy, rect): (i32, i32, PxRect),
        buf: &mut GlyphBuffer,
    ) {
        buf.add_sprite(tile_sprite(picture, rect).painted(self.paint_at(dx, dy)));
    }

    /// Adds `sprite`, which may cover several tiles, cut to those it is
    /// drawn in ([`parts`](Self::parts)) and each part in its tile's light;
    /// whole, when it is drawn in all of them and they are in one light.
    fn add_cut(&self, sprite: Sprite, skip: &BTreeSet<TerrainId>, buf: &mut GlyphBuffer) {
        let (parts, whole) = self.parts(sprite.dest, skip);
        let first = parts.first().map(|&(_, paint)| paint);
        match first.filter(|&one| whole && parts.iter().all(|&(_, paint)| paint == one)) {
            Some(paint) => buf.add_sprite(sprite.painted(paint)),
            None => {
                for (clip, paint) in parts {
                    buf.add_sprite(Sprite { clip, ..sprite }.painted(paint));
                }
            }
        }
    }

    /// `rect` of the tileset's image.
    const fn picture(&self, rect: ImageRect) -> Picture {
        Picture {
            image: self.image,
            rect,
        }
    }

    /// What `still` shows on the map tile `at`, at the scene's clock.
    fn moving(&self, still: ImageRect, at: Pos) -> ImageRect {
        self.motion.picture(still, at, self.scene.clock_ms)
    }

    /// What `still` shows on the tile `dx` right of and `dy` below the
    /// view's first, at the scene's clock.
    fn moving_at(&self, still: ImageRect, dx: i32, dy: i32) -> ImageRect {
        let origin = self.scene.origin;
        let at = Pos::new(origin.x.saturating_add(dx), origin.y.saturating_add(dy));
        self.moving(still, at)
    }

    /// The own picture of the terrain shown on the tile `dx` right of and
    /// `dy` below the view's first, if the look has one, as it shows now.
    fn own(&self, dx: i32, dy: i32) -> Option<Picture> {
        let id = self.shown.at(dx, dy)?;
        let &still = self.look.tiles.get(&id)?;
        Some(self.picture(self.moving_at(still, dx, dy)))
    }

    /// Each tile's own picture.
    fn paint_tiles(&self, buf: &mut GlyphBuffer) {
        for (dx, dy, rect) in self.tiles() {
            if let Some(picture) = self.own(dx, dy) {
                self.add_on_tile(picture, (dx, dy, rect), buf);
            }
        }
    }

    /// The pictures of `layer`: one by each point where four tiles meet,
    /// for the mix of those four being in the layer, at its own size,
    /// its top-left half a tile up and left of the point and moved by the
    /// layer's offset; drawn inside the tiles it covers that are drawn,
    /// on the map and not skipped. Its pictures are in its own image, if
    /// it has one, else in the tileset's.
    fn paint_corners(&self, layer: &CornerLayer, buf: &mut GlyphBuffer) {
        let (w, h) = self.grid.tile;
        let (left, top) = self.grid.corner;
        let (across, down) = self.grid.tiles;
        let zoom = self.grid.zoom();
        let (ox, oy) = layer.offset;
        let image = layer.image.unwrap_or(self.image);
        for (i, j) in (0..=down).flat_map(|j| (0..=across).map(move |i| (i, j))) {
            let mix = mix_of(self.shown.corners(i, j), &layer.of);
            let Some(still) = layer.tiles.get(usize::from(mix)).copied().flatten() else {
                continue;
            };
            // It moves as the tile right of and below its point.
            let rect = self.moving_at(still, i, j);
            let dest = Rect::new(
                (left + i * w - w / 2).saturating_add(ox.saturating_mul(zoom)),
                (top + j * h - h / 2).saturating_add(oy.saturating_mul(zoom)),
                side(rect.w).saturating_mul(zoom),
                side(rect.h).saturating_mul(zoom),
            );
            let sprite = tile_sprite(Picture { image, rect }, dest);
            self.add_cut(sprite, &layer.skip, buf);
        }
    }

    /// The pixels of `dest` inside each tile it covers that is drawn, on
    /// the map and not of a terrain in `skip`, a row of tiles at a time
    /// from the top-left, each with how it is coloured there; and whether
    /// those are all the tiles it covers.
    fn parts(&self, dest: PxRect, skip: &BTreeSet<TerrainId>) -> (Vec<(PxRect, Paint)>, bool) {
        // Never 0: the skin fits its view by dividing by it.
        let (w, h) = self.grid.tile;
        let (left, top) = self.grid.corner;
        // The tiles from the one of the first pixel of `from..from + len`
        // to the one of its last, of tiles `side` long from `start`. A
        // tile outside the view isn't drawn, so the picture is cut there.
        let span = |from: i32, len: i32, start: i32, side: i32| {
            let tile = |px: i32| px.saturating_sub(start).div_euclid(side);
            tile(from)..=tile(from.saturating_add(len - 1))
        };
        let (across, down) = (span(dest.x, dest.w, left, w), span(dest.y, dest.h, top, h));
        let mut whole = true;
        let mut parts = Vec::new();
        for (dx, dy) in down.flat_map(|dy| across.clone().map(move |dx| (dx, dy))) {
            let skipped = self.shown.at(dx, dy).is_some_and(|id| skip.contains(&id));
            let part = self.tile(dx, dy).filter(|_| !skipped);
            match part.and_then(|tile| tile.intersect(&dest)) {
                Some(part) => parts.push((part, self.paint_at(dx, dy))),
                None => whole = false,
            }
        }
        // A picture of no pixels covers no tile: nothing to draw.
        let whole = whole && !parts.is_empty();
        (parts, whole)
    }

    /// The picture of `layer` on each of its tiles: the one for the mix
    /// of the tile's four neighbours being terrain the layer looks for.
    fn paint_singles(&self, layer: &TileLayer, buf: &mut GlyphBuffer) {
        for (dx, dy, rect) in self.tiles() {
            if self
                .shown
                .at(dx, dy)
                .is_some_and(|id| layer.of.contains(&id))
            {
                let sides = mix_of(self.shown.sides(dx, dy), &layer.beside);
                let still = layer.picture(sides);
                let picture = self.picture(self.moving_at(still, dx, dy));
                self.add_on_tile(picture, (dx, dy, rect), buf);
            }
        }
    }

    /// The pictures the map places on its tiles
    /// ([`MapLook::props`](shuyi_assets::grid_map::MapLook::props)), each
    /// as the look says its name is drawn ([`Look::props`]; a name it
    /// lacks draws nothing): at its own size times the zoom, standing on
    /// its tile (its bottom on the tile's bottom, centred across), so it
    /// may reach up over the tiles above. Drawn row by row from the top,
    /// so a lower one is over what reaches down to it; where its picture
    /// meets the view, even from a tile outside it, and only inside drawn
    /// tiles of the map.
    fn paint_props(&self, buf: &mut GlyphBuffer) {
        let mut props: Vec<_> = self.scene.look.props.iter().collect();
        props.sort_by_key(|&(&(x, y), _)| (y, x));
        for (&(x, y), name) in props {
            let Some(&still) = self.look.props.get(name) else {
                continue;
            };
            let rect = self.moving(still, Pos::new(x, y));
            let Some(dest) = self.prop_rect(x, y, rect) else {
                continue;
            };
            let sprite = tile_sprite(self.picture(rect), dest);
            self.add_cut(sprite, &BTreeSet::new(), buf);
        }
    }

    /// The pixels a picture of `rect` placed on the map tile `(x, y)` is
    /// drawn on: its own size times the zoom, its bottom on the tile's
    /// bottom and centred across it (half a pixel left when it can't be
    /// exactly); `None` if it doesn't meet the view.
    fn prop_rect(&self, x: i32, y: i32, rect: ImageRect) -> Option<PxRect> {
        let wide = |v: i32| i64::from(v);
        let (w, h) = (wide(self.grid.tile.0), wide(self.grid.tile.1));
        let (left, top) = (wide(self.grid.corner.0), wide(self.grid.corner.1));
        let zoom = wide(self.grid.zoom());
        let dx = wide(x) - wide(self.scene.origin.x);
        let dy = wide(y) - wide(self.scene.origin.y);
        let (across, down) = (i64::from(rect.w) * zoom, i64::from(rect.h) * zoom);
        let narrow = |v: i64| i32::try_from(v).ok();
        let dest = Rect::new(
            narrow(left + dx * w + (w - across).div_euclid(2))?,
            narrow(top + (dy + 1) * h - down)?,
            narrow(across)?,
            narrow(down)?,
        );
        dest.intersect(&self.grid.bounds()).map(|_| dest)
    }

    /// What tints each tile, over its pictures, as `show` says:
    /// the tints as strong as it says, then its outline and relief
    /// in lines a pixel thick at the art's size (so 2 at twice the zoom,
    /// as the game's renders that picked it were drawn).
    fn paint_tints(&self, looks: &Looks, show: RangeShow, buf: &mut GlyphBuffer) {
        let black = looks.dark();
        let clip = self.grid.bounds();
        let line = self.grid.zoom();
        let (across, down) = self.grid.tiles;
        for (dx, dy) in (0..down).flat_map(|dy| (0..across).map(move |dx| (dx, dy))) {
            let Some(tile) = self.scene.tile_at(dx, dy) else {
                continue;
            };
            let own = self.tile(dx, dy).and_then(|_| self.own(dx, dy));
            let rect = self.grid.rect_at(dx, dy);
            let strength = show.strength(self.scene, (dx, dy));
            let tints = tints(looks, tile, self.tints.at(dx, dy), strength);
            paint_tinted(buf, rect, own, &tints, black);
            if tile.becomes.is_none() {
                let color = |kind| looks.range(kind);
                let at = (dx, dy);
                for o in show.overlays(self.scene, &self.tints, at, rect, line, LIT, color, clip) {
                    buf.add_overlay(o);
                }
            }
        }
    }
}

/// How a picture is coloured inside each tile of `scene`, by the tile's own
/// light or else as `map` says; empty when no tile has a light of its own.
fn own_lights<U>(looks: &Looks, scene: &MapScene<U>, map: Paint) -> Vec<Paint> {
    if scene.tiles.iter().all(|tile| tile.light.is_none()) {
        return Vec::new();
    }
    let paint = |tile| looks.own_light(tile).unwrap_or(map);
    scene.tiles.iter().map(paint).collect()
}

/// What tints `tile`, in `ranges`, in order, as colors and strengths: its
/// flashes (towards its terrain's glyph color, as on the glyph skin), then
/// its ranges. A tile that would change is drawn as what it would become,
/// so nothing tints it. (The cursor never tints a picture.)
fn tints(looks: &Looks, tile: &TileView, ranges: &[RangeName], strength: f32) -> Vec<(Rgb, f32)> {
    let mut out = Vec::new();
    if tile.becomes.is_none() {
        let fg = tile
            .terrain
            .filter(|_| !tile.flashes.is_empty())
            .and_then(|id| looks.terrains.glyphs(id))
            .map(|t| looks.named(t.fg, EngineColor::Text));
        if let Some(fg) = fg {
            out.extend(tile.flashes.iter().map(|&s| (fg, OVERLAY_BLEND * s)));
        }
        for &kind in ranges {
            out.push((looks.range(kind), strength));
        }
    }
    out
}

/// Tinting a picture by each of `tints` in turn (as `Rgb::lerp` towards
/// the colour by the strength, the glyph skin's `blend_bg`) leaves
/// `kept × picture + added`: returns `kept` and `added`.
fn blend(tints: &[(Rgb, f32)]) -> (f32, [f32; 3]) {
    let mut kept = 1.0;
    let mut added = [0.0; 3];
    for &(color, t) in tints {
        let t = if t.is_nan() { 0.0 } else { t.clamp(0.0, 1.0) };
        kept *= 1.0 - t;
        for (a, c) in added.iter_mut().zip([color.r, color.g, color.b]) {
            *a = *a * (1.0 - t) + f32::from(c) * t;
        }
    }
    (kept, added)
}

/// Tints the tile on the pixels `rect` by `tints`. A tile with a picture
/// of its `own` gets that picture's shape over it, in the one colour the
/// tints add up to and as strong as they are together, so whatever is
/// painted there reads as tinted; a tile with none (off the map) is the
/// tints over `base`.
fn paint_tinted(
    buf: &mut GlyphBuffer,
    rect: PxRect,
    own: Option<Picture>,
    tints: &[(Rgb, f32)],
    base: Rgb,
) {
    let (kept, added) = blend(tints);
    let rgb = |[r, g, b]: [f32; 3]| Rgb::new(to_channel(r), to_channel(g), to_channel(b));
    match own {
        Some(picture) if kept < 1.0 => {
            let color = rgb(added.map(|a| a / (1.0 - kept)));
            let mut wash = tile_sprite(picture, rect).painted(Paint::Solid(color));
            wash.opacity = to_channel(255.0 * (1.0 - kept));
            buf.add_sprite(wash);
        }
        None if !tints.is_empty() => {
            let base = [base.r, base.g, base.b];
            let mut color = added;
            for (c, b) in color.iter_mut().zip(base) {
                *c += kept * f32::from(b);
            }
            buf.add_overlay(Overlay::new(rect, rgb(color), Depth::Under));
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use shuyi_core::{Pos, TerrainId};

    use super::*;
    use crate::frame::color::LOOKUPS;
    use crate::frame::glyph_buffer::Item;
    use crate::grid::layout::px_rect;
    use crate::grid::motion::TilePhase;
    use crate::grid::skin::GridSkin;
    use crate::grid::sprite::SpriteSkin;
    use crate::grid::sprite::src_rect;
    use crate::grid::sprite::tests::{blank, p, plains, rect_at, sprite_at};
    use crate::grid::testing::{any_area, any_scene};
    use crate::toy::grid::{
        BRIDGE, Cards, GRASS, Kit, Piece, WATER, layered, mix_rect, sprite, tiles, with_indoor,
    };
    use shuyi_assets::anim::{AnimationClip, ClipFrame};
    use shuyi_assets::tileset::MIXES;

    /// 9 × 5 cells: 72 × 80 px, so 3 × 3 tiles of 24 px with 4 px to
    /// spare above and below. The first tile's corner is (0, 4).
    const AREA: Rect = Rect::new(0, 0, 9, 5);

    const MOVE: RangeName = RangeName("move");
    const DANGER: RangeName = RangeName("danger");
    const ATTACK: RangeName = RangeName("attack");
    const HEAL: RangeName = RangeName("heal");

    /// The skin of the toy's tiles with layers: a shore between the water
    /// (and the bridge) and the rest, a picture for every mix; then a
    /// bridge that has another picture with water to its left and right.
    fn shore(kit: &Kit) -> SpriteSkin {
        sprite(Some(layered(kit.tiles_image())))
    }

    /// A 3 × 3 view of `rows` (`.` grass, `~` water, `=` bridge, a space
    /// off the map), with the same terrain running on round it.
    fn view(rows: [&str; 3]) -> MapScene<Piece> {
        let mut scene = MapScene::new(p(0, 0), (3, 3));
        scene.set_terrain(|pos| {
            let row = rows.get(usize::try_from(pos.y.clamp(0, 2)).ok()?)?;
            match row.chars().nth(usize::try_from(pos.x.clamp(0, 2)).ok()?)? {
                '.' => Some(GRASS),
                '~' => Some(WATER),
                '=' => Some(BRIDGE),
                _ => None,
            }
        });
        scene
    }

    fn painted(kit: &Kit, skin: &SpriteSkin, scene: &MapScene<Piece>) -> GlyphBuffer {
        let mut buf = blank();
        let cards = Cards { card: kit.card() };
        skin.paint(&kit.looks(), scene, AREA, &cards, &mut buf);
        buf
    }

    /// The sprites of `buf` from the `from`th on: each one's source
    /// rectangle and the pixels it is drawn in.
    fn drawn(buf: &GlyphBuffer, from: usize) -> Vec<(PxRect, PxRect)> {
        let sprites = buf.sprites();
        sprites[from..].iter().map(|s| (s.src, s.clip)).collect()
    }

    /// The own tile of `id` in the toy's tiles.
    fn own(kit: &Kit, id: TerrainId) -> PxRect {
        src_rect(tiles(kit.tiles_image()).look.tiles[&id])
    }

    #[test]
    fn a_layer_draws_a_picture_round_each_point_where_its_tiles_meet_others() {
        let kit = Kit::new();
        let s = shore(&kit);
        let lake = view(["...", ".~.", "..."]);
        let buf = painted(&kit, &s, &lake);
        // Each tile's own picture first: nine, the water in the middle.
        let sprites = buf.sprites();
        for (i, sprite) in sprites[..9].iter().enumerate() {
            let id = if i == 4 { WATER } else { GRASS };
            let (dx, dy) = (i32::try_from(i % 3).unwrap(), i32::try_from(i / 3).unwrap());
            let tile = Rect::new(24 * dx, 4 + 24 * dy, 24, 24);
            assert_eq!(
                (sprite.src, sprite.dest, sprite.clip),
                (own(&kit, id), tile, tile)
            );
            assert_eq!(sprite.layer, Depth::Under);
        }
        // Then the shore: a picture centred on each corner of the water
        // tile, for the corner of it that is water.
        let cell = |x, y| Rect::new(x, y, 24, 24);
        assert_eq!(
            drawn(&buf, 9),
            [
                (src_rect(mix_rect(0b0001)), cell(12, 16)),
                (src_rect(mix_rect(0b0010)), cell(36, 16)),
                (src_rect(mix_rect(0b0100)), cell(12, 40)),
                (src_rect(mix_rect(0b1000)), cell(36, 40)),
            ]
        );
        for sprite in &sprites[9..] {
            assert_eq!((sprite.dest, sprite.layer), (sprite.clip, Depth::Under));
            assert_eq!((sprite.opacity, sprite.paint), (255, Paint::Image));
            assert_eq!(sprite.image, kit.tiles_image());
        }
        assert_eq!(buf.items().len(), 13);
        // No layer, no pictures between tiles.
        let plain = sprite(Some(tiles(kit.tiles_image())));
        assert_eq!(painted(&kit, &plain, &lake).items().len(), 9);
    }

    #[test]
    fn a_layer_with_an_image_of_its_own_draws_its_pictures_from_it() {
        let kit = Kit::new();
        let lake = view(["...", ".~.", "..."]);
        let mut terrain = layered(kit.tiles_image());
        let plain = sprite(Some(terrain.clone()));
        let shared = painted(&kit, &plain, &lake);
        for layer in &mut terrain.look.layers {
            if let Layer::Corners(corners) = layer {
                corners.image = Some(kit.card());
            }
        }
        let sheet = sprite(Some(terrain));
        let own = painted(&kit, &sheet, &lake);
        let sprites = own.sprites();
        let (tiles, shore) = sprites.split_at(9);
        assert!(tiles.iter().all(|s| s.image == kit.tiles_image()));
        assert!(shore.iter().all(|s| s.image == kit.card()));
        // The same pictures in the same places: only the image differs.
        assert_eq!(drawn(&own, 0), drawn(&shared, 0));
        assert_eq!(own.items().len(), shared.items().len());
    }

    #[test]
    fn a_picture_between_tiles_is_drawn_only_inside_the_tiles_of_the_map() {
        let kit = Kit::new();
        let s = shore(&kit);
        // Water down the left column, running on past the view.
        let river = view(["~..", "~..", "~.."]);
        let buf = painted(&kit, &s, &river);
        let full = src_rect(mix_rect(0b1111));
        let bank = src_rect(mix_rect(0b1010));
        let r = Rect::new;
        assert_eq!(
            drawn(&buf, 9),
            [
                // Above the first row: only the halves inside the view.
                (full, r(0, 4, 12, 12)),
                (bank, r(12, 4, 12, 12)),
                (bank, r(24, 4, 12, 12)),
                // Between rows: the left edge cuts the water's in half;
                // the bank's is whole.
                (full, r(0, 16, 12, 12)),
                (full, r(0, 28, 12, 12)),
                (bank, r(12, 16, 24, 24)),
                (full, r(0, 40, 12, 12)),
                (full, r(0, 52, 12, 12)),
                (bank, r(12, 40, 24, 24)),
                // Below the last row.
                (full, r(0, 64, 12, 12)),
                (bank, r(12, 64, 12, 12)),
                (bank, r(24, 64, 12, 12)),
            ]
        );
        // A part keeps its picture's place: the whole picture's pixels.
        let top = buf.sprites()[10];
        assert_eq!(top.dest, r(12, -8, 24, 24));
        // A tile off the map has no picture and no part of one: of a map
        // of one tile, only the quarters inside it.
        let mut gap = MapScene::<Piece>::new(p(0, 0), (3, 3));
        gap.tiles[0].terrain = Some(WATER);
        let buf = painted(&kit, &s, &gap);
        assert_eq!(buf.sprites().len(), 1 + 4);
        assert_eq!(drawn(&buf, 0)[0].1, r(0, 4, 24, 24));
        for (src, clip) in drawn(&buf, 1) {
            assert_eq!(src, full);
            assert_eq!(clip.intersect(&r(0, 4, 24, 24)), Some(clip));
            assert_eq!((clip.w, clip.h), (12, 12));
        }
        // A view wider than the area: the tiles that don't fit get none.
        let mut wide = MapScene::<Piece>::new(p(0, 0), (5, 1));
        wide.set_terrain(|_| Some(WATER));
        let buf = painted(&kit, &s, &wide);
        // Three tiles; above and below each, a half of the picture on
        // each of its upper and lower corners.
        assert_eq!(buf.sprites().len(), 3 + 2 * 6);
        let px = px_rect(AREA);
        for sprite in buf.sprites() {
            assert_eq!(sprite.clip.intersect(&px), Some(sprite.clip));
        }
    }

    #[test]
    fn an_odd_tile_is_cut_where_its_pictures_meet() {
        let kit = Kit::new();
        let mut terrain = layered(kit.tiles_image());
        terrain.tile_px = (9, 13);
        // Pictures a tile big, as a tileset of such tiles has them.
        for layer in &mut terrain.look.layers {
            if let Layer::Corners(corners) = layer {
                for rect in corners.tiles.iter_mut().flatten() {
                    (rect.w, rect.h) = (9, 13);
                }
            }
        }
        let s = sprite(Some(terrain));
        let mut scene = MapScene::<Piece>::new(p(0, 0), (2, 2));
        scene.set_terrain(|pos| Some(if pos.x <= 0 { WATER } else { GRASS }));
        let mut buf = blank();
        // 3 × 2 cells: 24 × 32 px, so 2 × 2 tiles of 9 × 13 px from (3, 3).
        s.paint(
            &kit.looks(),
            &scene,
            Rect::new(0, 0, 3, 2),
            &crate::grid::NoUnits,
            &mut buf,
        );
        let r = Rect::new;
        let clips: Vec<PxRect> = drawn(&buf, 4).into_iter().map(|(_, clip)| clip).collect();
        // Each picture starts 4 px left of and 6 px above its point.
        assert_eq!(
            clips,
            [
                r(3, 3, 5, 7),
                r(8, 3, 4, 7),
                r(12, 3, 5, 7),
                r(3, 10, 5, 6),
                r(3, 16, 5, 7),
                r(8, 10, 9, 13),
                r(3, 23, 5, 6),
                r(8, 23, 4, 6),
                r(12, 23, 5, 6),
            ]
        );
        assert_eq!(buf.sprites()[9].dest, r(8, 10, 9, 13));
    }

    /// The toy's tiles with the one layer `layer` over them.
    fn with_corners(kit: &Kit, layer: CornerLayer) -> SpriteSkin {
        let mut terrain = tiles(kit.tiles_image());
        terrain.look.layers = vec![Layer::Corners(layer)];
        sprite(Some(terrain))
    }

    /// The clips of the sprites of `buf` from the `from`th on.
    fn clips(buf: &GlyphBuffer, from: usize) -> Vec<PxRect> {
        drawn(buf, from).into_iter().map(|(_, clip)| clip).collect()
    }

    #[test]
    fn a_picture_between_tiles_may_be_taller_than_a_tile_and_sit_off_its_point() {
        let kit = Kit::new();
        // A face 24 × 36 px under the water's lower edge, moved 12 px down
        // so its top is on its point: it hangs over the tile below the
        // point and half of the one below that.
        let face = ImageRect {
            x: 0,
            y: 96,
            w: 24,
            h: 36,
        };
        let mut pictures = [None; MIXES];
        pictures[0b1100] = Some(face);
        let mut layer = CornerLayer::new(BTreeSet::from([WATER]), pictures);
        layer.offset = (0, 12);
        let s = with_corners(&kit, layer.clone());
        let src = src_rect(face);
        let r = Rect::new;
        let buf = painted(&kit, &s, &view(["~~~", "...", "..."]));
        assert_eq!(
            drawn(&buf, 9),
            [
                // At the view's edges, the halves inside it, on two rows.
                (src, r(0, 28, 12, 24)),
                (src, r(0, 52, 12, 12)),
                // Inside it, whole: one sprite each.
                (src, r(12, 28, 24, 36)),
                (src, r(36, 28, 24, 36)),
                (src, r(60, 28, 12, 24)),
                (src, r(60, 52, 12, 12)),
            ]
        );
        for sprite in &buf.sprites()[11..13] {
            assert_eq!(sprite.dest, sprite.clip);
        }
        // A part keeps its picture's place.
        assert_eq!(buf.sprites()[9].dest, r(-12, 28, 24, 36));
        // Where the map ends under the tile below the point, so does the
        // face.
        let buf = painted(&kit, &s, &view(["~~~", "...", "   "]));
        assert_eq!(
            clips(&buf, 6),
            [
                r(0, 28, 12, 24),
                r(12, 28, 12, 24),
                r(24, 28, 12, 24),
                r(36, 28, 12, 24),
                r(48, 28, 12, 24),
                r(60, 28, 12, 24),
            ]
        );
        // At twice the zoom, a picture and offset of half the pixels land
        // on the same ones.
        let mut half = layer;
        half.tiles[0b1100] = Some(ImageRect {
            w: 12,
            h: 18,
            ..face
        });
        half.offset = (0, 6);
        let mut terrain = tiles(kit.tiles_image());
        terrain.tile_px = (12, 12);
        terrain.look.layers = vec![Layer::Corners(half)];
        let zoomed = sprite(Some(terrain)).zoomed(2);
        let lake = view(["~~~", "...", "..."]);
        assert_eq!(
            clips(&painted(&kit, &zoomed, &lake), 9),
            clips(&painted(&kit, &s, &lake), 9)
        );
        // A picture of no pixels is drawn nowhere, even with an edge on
        // a tile's.
        for offset in [(0, 0), (12, 12)] {
            for empty in [ImageRect { w: 0, ..face }, ImageRect { h: 0, ..face }] {
                let mut none = CornerLayer::new(BTreeSet::from([WATER]), [None; MIXES]);
                none.tiles[0b1100] = Some(empty);
                none.offset = offset;
                let buf = painted(&kit, &with_corners(&kit, none), &lake);
                assert_eq!(buf.sprites().len(), 9, "{empty:?} at {offset:?}");
            }
        }
    }

    #[test]
    fn a_picture_on_whole_tiles_is_drawn_whole() {
        let kit = Kit::new();
        // Two tiles wide, moved half a tile right and down: from the
        // water's down-right point it covers exactly the water's tile and
        // the one to its right, and ends where they end.
        let wide = ImageRect {
            x: 0,
            y: 96,
            w: 48,
            h: 24,
        };
        let mut pictures = [None; MIXES];
        pictures[0b0001] = Some(wide);
        let mut layer = CornerLayer::new(BTreeSet::from([WATER]), pictures);
        layer.offset = (12, 12);
        let buf = painted(
            &kit,
            &with_corners(&kit, layer),
            &view(["...", ".~.", "..."]),
        );
        let whole = Rect::new(24, 28, 48, 24);
        assert_eq!(drawn(&buf, 9), [(src_rect(wide), whole)]);
        assert_eq!(buf.sprites()[9].dest, whole);
    }

    #[test]
    fn a_tile_of_a_skipped_terrain_gets_no_part_of_a_picture_between_tiles() {
        let kit = Kit::new();
        let mut pictures = [None; MIXES];
        for m in 1..16u8 {
            pictures[usize::from(m)] = Some(mix_rect(m));
        }
        let mut layer = CornerLayer::new(BTreeSet::from([WATER]), pictures);
        layer.skip = BTreeSet::from([BRIDGE]);
        let s = with_corners(&kit, layer);
        let m = |mix| src_rect(mix_rect(mix));
        let r = Rect::new;
        // A pond with a bridge to its right: the pictures round the pond
        // stop at the bridge, and its other neighbours get theirs.
        let pond = view(["...", ".~=", "..."]);
        let buf = painted(&kit, &s, &pond);
        assert_eq!(
            drawn(&buf, 9),
            [
                (m(0b0001), r(12, 16, 24, 24)),
                (m(0b0010), r(36, 16, 12, 12)),
                (m(0b0010), r(48, 16, 12, 12)),
                (m(0b0010), r(36, 28, 12, 12)),
                (m(0b0100), r(12, 40, 24, 24)),
                (m(0b1000), r(36, 40, 12, 12)),
                (m(0b1000), r(36, 52, 12, 12)),
                (m(0b1000), r(48, 52, 12, 12)),
            ]
        );
        let bridge = r(48, 28, 24, 24);
        for clip in clips(&buf, 9) {
            assert_eq!(clip.intersect(&bridge), None, "{clip:?}");
        }
        // The terrain a tile is shown as is the one skipped: grass that
        // would become a bridge is painted as the bridge.
        let mut scene = view(["...", ".~.", "..."]);
        scene.tiles[5].becomes = Some(BRIDGE);
        assert_eq!(painted(&kit, &s, &scene), buf);
        // Skipping nothing, the same layer covers the bridge too.
        let all = CornerLayer::new(BTreeSet::from([WATER]), pictures);
        let buf = painted(&kit, &with_corners(&kit, all), &pond);
        assert_eq!(clips(&buf, 9).len(), 4);
    }

    #[test]
    fn a_tile_layers_picture_goes_by_the_neighbours_it_looks_for() {
        let kit = Kit::new();
        let s = shore(&kit);
        let plain = src_rect(mix_rect(15));
        let across = src_rect(mix_rect(0));
        let tile = |dx, dy| Rect::new(24 * dx, 4 + 24 * dy, 24, 24);
        // Water left and right of the bridge: its other picture.
        let buf = painted(&kit, &s, &view(["...", "~=~", "..."]));
        let last = *buf.sprites().last().unwrap();
        assert_eq!(
            (last.src, last.dest, last.clip),
            (across, tile(1, 1), tile(1, 1))
        );
        // Water above and below: its plain one.
        let buf = painted(&kit, &s, &view([".~.", ".=.", ".~."]));
        assert_eq!(buf.sprites().last().unwrap().src, plain);
        // At the view's edge the neighbour is the tile outside it: here
        // the bridge's own terrain, which isn't water.
        let buf = painted(&kit, &s, &view(["...", "=~.", "..."]));
        let last = *buf.sprites().last().unwrap();
        assert_eq!((last.src, last.dest), (plain, tile(0, 1)));
        // One picture for each bridge, after the shore's.
        let buf = painted(&kit, &s, &view(["=.=", "...", ".=."]));
        let bridges: Vec<PxRect> = buf.sprites().iter().rev().take(3).map(|s| s.dest).collect();
        assert_eq!(bridges, [tile(1, 2), tile(2, 0), tile(0, 0)]);
        // A tile off the map gets nothing, whatever it would become.
        let mut scene = view(["...", "~.~", "..."]);
        scene.tiles[4].terrain = None;
        scene.tiles[4].becomes = Some(BRIDGE);
        for (src, clip) in drawn(&painted(&kit, &s, &scene), 0) {
            assert_eq!(clip.intersect(&tile(1, 1)), None, "{src:?} at {clip:?}");
            assert!(src != across && src != plain);
        }
    }

    /// A lamp 16 × 32 px: two of the toy's tiles tall, narrower than one.
    const LAMP: ImageRect = ImageRect {
        x: 96,
        y: 96,
        w: 16,
        h: 32,
    };

    /// `terrain` with the picture `lamp` for the name "lamp".
    fn with_lamp(mut terrain: TerrainTiles, lamp: ImageRect) -> SpriteSkin {
        terrain.look.props.insert("lamp".to_owned(), lamp);
        sprite(Some(terrain))
    }

    /// `scene` with what is named `name` placed on each of `tiles`.
    fn placed(mut scene: MapScene<Piece>, name: &str, tiles: &[(i32, i32)]) -> MapScene<Piece> {
        for &tile in tiles {
            scene.look.props.insert(tile, name.to_owned());
        }
        scene
    }

    #[test]
    fn a_placed_picture_stands_on_its_tile_after_every_layer() {
        let kit = Kit::new();
        let s = with_lamp(layered(kit.tiles_image()), LAMP);
        let lake = view(["...", ".~.", "..."]);
        let unlit = painted(&kit, &s, &lake);
        // On tile (2, 1), at (48, 28): centred across it, its bottom on
        // the tile's, so its top half on the tile above. One sprite: both
        // tiles are drawn and on the map.
        let mut scene = placed(lake.clone(), "lamp", &[(2, 1)]);
        scene.tint([p(1, 1)], MOVE);
        let buf = painted(&kit, &s, &scene);
        let at = unlit.sprites().len();
        let lamp = sprite_at(&buf, at);
        let stands = Rect::new(52, 20, 16, 32);
        assert_eq!(
            (lamp.src, lamp.dest, lamp.clip),
            (src_rect(LAMP), stands, stands)
        );
        assert_eq!((lamp.layer, lamp.paint), (Depth::Under, Paint::Image));
        // After the tiles and every layer, the same as without it; then
        // the range's wash over the water.
        assert_eq!(buf.sprites()[..at], *unlit.sprites());
        let wash = sprite_at(&buf, at + 1);
        assert_eq!(
            (wash.src, wash.paint),
            (own(&kit, WATER), Paint::Solid(kit.looks().range(MOVE)))
        );
        assert_eq!(buf.sprites().len(), at + 2);
        // In the map's light, as the ground is.
        let mut dusk = scene;
        dusk.look.light = "dusk".to_owned();
        let shade = kit.lights.get("dusk").unwrap();
        assert_eq!(
            sprite_at(&painted(&kit, &s, &dusk), at).paint,
            Paint::Shaded(shade)
        );
        // A name the look lacks draws nothing; and nothing is placed by a
        // look with no such name.
        assert_eq!(
            painted(&kit, &s, &placed(lake.clone(), "well", &[(2, 1)])),
            unlit
        );
        let bare = sprite(Some(layered(kit.tiles_image())));
        assert_eq!(
            painted(&kit, &bare, &placed(lake.clone(), "lamp", &[(2, 1)])),
            painted(&kit, &bare, &lake)
        );
        // Two, row by row from the top, so a lower one is drawn over what
        // reaches down to it: (2, 0) first, cut at the view's top, then
        // (0, 2) whole.
        let two = painted(&kit, &s, &placed(lake, "lamp", &[(0, 2), (2, 0)]));
        assert_eq!(
            clips(&two, at),
            [Rect::new(52, 4, 16, 24), Rect::new(4, 44, 16, 32)]
        );
    }

    #[test]
    fn a_placed_picture_is_drawn_where_it_meets_the_view_and_the_map() {
        let kit = Kit::new();
        let s = with_lamp(tiles(kit.tiles_image()), LAMP);
        let field = view(["...", "...", "..."]);
        let r = Rect::new;
        // The clips of the lamps on `tiles` of `scene`: after its own tiles.
        let lamps = |tiles: &[(i32, i32)], scene: &MapScene<Piece>| {
            let ground = painted(&kit, &s, scene).sprites().len();
            clips(
                &painted(&kit, &s, &placed(scene.clone(), "lamp", tiles)),
                ground,
            )
        };
        // Its tile just below the view: its top shows, on the last row.
        assert_eq!(lamps(&[(1, 3)], &field), [r(28, 68, 16, 8)]);
        // Further down, or above the view, or past its sides: nothing.
        for far in [
            (1, 4),
            (1, -1),
            (-1, 1),
            (3, 1),
            (i32::MAX, i32::MAX),
            (i32::MIN, 0),
        ] {
            assert_eq!(lamps(&[far], &field), [], "{far:?}");
        }
        // From the view's top row it is cut at the view's top.
        assert_eq!(lamps(&[(0, 0)], &field), [r(4, 4, 16, 24)]);
        // Over a tile off the map, none of it.
        assert_eq!(lamps(&[(1, 1)], &field), [r(28, 20, 16, 32)]);
        assert_eq!(
            lamps(&[(1, 1)], &view(["   ", "...", "..."])),
            [r(28, 28, 16, 24)]
        );
        // Off the map itself, only what reaches over the tile above.
        assert_eq!(
            lamps(&[(1, 1)], &view(["...", "   ", "..."])),
            [r(28, 20, 16, 8)]
        );
        // The view's origin moves it: map tile (5, 6) is the view's (1, 1).
        let mut moved = field.clone();
        moved.origin = p(4, 5);
        assert_eq!(lamps(&[(5, 6)], &moved), [r(28, 20, 16, 32)]);
        // Wider than a tile, centred across it: from the tile left of the
        // view, the part inside it.
        let wide = ImageRect {
            w: 48,
            h: 24,
            ..LAMP
        };
        let s = with_lamp(tiles(kit.tiles_image()), wide);
        let buf = painted(&kit, &s, &placed(field.clone(), "lamp", &[(-1, 1)]));
        assert_eq!(clips(&buf, 9), [r(0, 28, 12, 24)]);
        assert_eq!(buf.sprites()[9].dest, r(-36, 28, 48, 24));
        // An odd difference: half a pixel left.
        let odd = ImageRect { w: 15, ..LAMP };
        let s = with_lamp(tiles(kit.tiles_image()), odd);
        let buf = painted(&kit, &s, &placed(field.clone(), "lamp", &[(1, 1)]));
        assert_eq!(buf.sprites()[9].dest, r(28, 20, 15, 32));
        // A picture of no pixels: nowhere.
        for empty in [ImageRect { w: 0, ..LAMP }, ImageRect { h: 0, ..LAMP }] {
            let s = with_lamp(tiles(kit.tiles_image()), empty);
            let buf = painted(&kit, &s, &placed(field.clone(), "lamp", &[(1, 1)]));
            assert_eq!(buf.sprites().len(), 9, "{empty:?}");
        }
    }

    #[test]
    fn a_placed_picture_is_its_own_size_times_the_zoom() {
        let kit = Kit::new();
        let field = view(["...", "...", "..."]);
        let scene = placed(field, "lamp", &[(2, 1)]);
        // At twice the zoom, tiles and a picture of half the pixels land on
        // the same ones.
        let mut terrain = tiles(kit.tiles_image());
        terrain.tile_px = (12, 12);
        let half = ImageRect {
            w: 8,
            h: 16,
            ..LAMP
        };
        let zoomed = with_lamp(terrain, half).zoomed(2);
        let whole = with_lamp(tiles(kit.tiles_image()), LAMP);
        let at = |skin: &SpriteSkin| {
            let buf = painted(&kit, skin, &scene);
            let lamp = sprite_at(&buf, 9);
            (lamp.dest, lamp.clip)
        };
        assert_eq!(at(&zoomed), at(&whole));
        assert_eq!(
            at(&whole),
            (Rect::new(52, 20, 16, 32), Rect::new(52, 20, 16, 32))
        );
        // The same picture at twice the zoom is twice its size: 32 × 64 on
        // tiles of 24, so it reaches over the tiles beside it and above
        // the view, which cut it.
        let mut terrain = tiles(kit.tiles_image());
        terrain.tile_px = (12, 12);
        let big = with_lamp(terrain, LAMP).zoomed(2);
        let buf = painted(&kit, &big, &scene);
        let lamp = sprite_at(&buf, 9);
        assert_eq!(lamp.dest, Rect::new(44, -12, 32, 64));
        let r = Rect::new;
        assert_eq!(
            clips(&buf, 9),
            [
                r(44, 4, 4, 24),
                r(48, 4, 24, 24),
                r(44, 28, 4, 24),
                r(48, 28, 24, 24)
            ]
        );
    }

    #[test]
    fn a_map_is_painted_in_the_look_it_names_if_the_tiles_have_it() {
        let kit = Kit::new();
        let s = sprite(Some(with_indoor(layered(kit.tiles_image()))));
        let mut lake = view(["...", ".~.", "..."]);
        let outdoor = painted(&kit, &s, &lake);
        assert_eq!(outdoor, painted(&kit, &shore(&kit), &lake));
        lake.look.tiles = "indoor".to_owned();
        let buf = painted(&kit, &s, &lake);
        assert_eq!(buf.sprites().len(), 9);
        assert!(buf.sprites().iter().all(|s| s.src.y == 72));
        // A look the tiles lack: their own.
        lake.look.tiles = "cave".to_owned();
        assert_eq!(painted(&kit, &s, &lake), outdoor);
    }

    #[test]
    fn a_maps_light_shades_its_ground_and_nothing_painted_over_it() {
        let kit = Kit::new();
        let s = shore(&kit);
        let dusk = kit.lights.get("dusk").unwrap();
        // A lake and a bridge (a picture on a tile), a range on the
        // first tile and another on the lake, and a piece.
        let mut scene = view(["...", ".~=", "..."]);
        scene.tint([p(0, 0)], MOVE);
        scene.tint([p(1, 1)], ATTACK);
        scene.units.push(Piece::new(4, 'f', p(2, 0)));
        let noon = painted(&kit, &s, &scene);
        assert!(
            noon.sprites()
                .iter()
                .all(|s| s.paint != Paint::Shaded(dusk))
        );
        scene.look.light = "dusk".to_owned();
        let lit = painted(&kit, &s, &scene);
        // The same items in the same places: only the paint differs, and
        // only on the ground's pictures (the tiles' image, in its own
        // colors).
        assert_eq!(noon.items().len(), lit.items().len());
        let (mut ground, mut washes, mut others) = (0, 0, 0);
        for (before, after) in noon.sprites().iter().zip(lit.sprites()) {
            let terrain = before.image == kit.tiles_image();
            match before.paint {
                Paint::Image if terrain && before.layer == Depth::Under => {
                    assert_eq!(after, before.painted(Paint::Shaded(dusk)));
                    ground += 1;
                }
                Paint::Solid(_) if terrain => {
                    assert_eq!(after, *before);
                    washes += 1;
                }
                _ => {
                    assert_eq!(after, *before);
                    others += 1;
                }
            }
        }
        // Nine tiles, the pictures between them, the bridge's own; the
        // ranges' washes; the piece's card.
        assert!(ground > 9 + 1, "{ground}");
        assert_eq!(washes, 2);
        assert_eq!(others, 1);
        let rects = |buf: &GlyphBuffer| -> Vec<Overlay> {
            let items = buf.items().iter();
            items
                .filter_map(|item| match item {
                    Item::Rect(r) => Some(*r),
                    _ => None,
                })
                .collect()
        };
        assert_eq!(rects(&noon), rects(&lit));
        // Noon by name, and a light the game doesn't have: as before.
        scene.look.light = "noon".to_owned();
        assert_eq!(painted(&kit, &s, &scene), noon);
        scene.look.light = "midnight".to_owned();
        assert_eq!(painted(&kit, &s, &scene), noon);
        // Dusk's shade is on the very first tile.
        scene.look.light = "dusk".to_owned();
        let first = sprite_at(&painted(&kit, &s, &scene), 0);
        assert_eq!(first.paint, Paint::Shaded(dusk));
    }

    #[test]
    fn a_tile_that_would_change_is_painted_as_what_it_would_become() {
        let kit = Kit::new();
        let s = shore(&kit);
        let mut scene = view(["...", "...", "..."]);
        scene.tiles[4].becomes = Some(WATER);
        // As the lake it would be: its neighbours' pictures join it.
        let lake = view(["...", ".~.", "..."]);
        assert_eq!(painted(&kit, &s, &scene), painted(&kit, &s, &lake));
        // Its ranges and flashes don't tint it.
        scene.tint([p(1, 1)], DANGER);
        scene.tiles[4].flashes.push(1.0);
        assert_eq!(painted(&kit, &s, &scene), painted(&kit, &s, &lake));
        // What the tiles lack becomes nothing: the tile has no picture.
        let mut scene = view(["...", "...", "..."]);
        scene.tiles[4].becomes = Some(TerrainId(999));
        assert_eq!(painted(&kit, &s, &scene).sprites().len(), 8);
    }

    /// The second frame of `still`'s clip: a rectangle of its size no
    /// picture of the toy's has.
    const fn second(still: ImageRect) -> ImageRect {
        ImageRect {
            x: still.x + 1000,
            ..still
        }
    }

    /// Each of `stills` playing itself then [`second`], 200 ms each.
    fn two_frames(stills: &[ImageRect], phase: TilePhase) -> TileMotion {
        let mut motion = TileMotion::new();
        for &still in stills {
            let frames = [still, second(still)].map(|show| ClipFrame { show, ms: 200 });
            motion.insert(still, AnimationClip::new(frames.to_vec()), phase);
        }
        motion
    }

    /// The sprites of `buf`, each of `stills` in their sources swapped for
    /// its second frame.
    fn swapped(buf: &GlyphBuffer, stills: &[ImageRect]) -> Vec<Sprite> {
        let swaps: Vec<(PxRect, PxRect)> = stills
            .iter()
            .map(|&r| (src_rect(r), src_rect(second(r))))
            .collect();
        let swap = |src: PxRect| swaps.iter().find(|s| s.0 == src).map_or(src, |s| s.1);
        let sprites = buf.sprites();
        sprites
            .iter()
            .map(|&s| Sprite {
                src: swap(s.src),
                ..s
            })
            .collect()
    }

    #[test]
    fn together_every_kind_of_picture_plays_its_clip_on_the_scenes_clock() {
        let kit = Kit::new();
        let water = tiles(kit.tiles_image()).look.tiles[&WATER];
        // A terrain's own picture, a corner layer's, a tile layer's (the
        // bridge between water) and a placed picture's.
        let stills = [water, mix_rect(0b0001), mix_rect(0), LAMP];
        let still = with_lamp(layered(kit.tiles_image()), LAMP);
        let moving = still
            .clone()
            .with_motion(two_frames(&stills, TilePhase::Together));
        let lake = placed(view(["...", ".~.", "..."]), "lamp", &[(2, 2)]);
        for mut scene in [lake, view(["...", "~=~", "..."])] {
            for clock in [0, 199, 200, 399, 400] {
                scene.clock_ms = clock;
                let (before, now) = (
                    painted(&kit, &still, &scene),
                    painted(&kit, &moving, &scene),
                );
                let first = (clock / 200) % 2 == 0;
                if first {
                    assert_eq!(now, before, "{clock}");
                } else {
                    assert_eq!(now.sprites(), swapped(&before, &stills), "{clock}");
                    assert_ne!(now, before, "{clock}");
                }
            }
        }
        // Every kind was drawn: each still is in one of the scenes.
        let lake = placed(view(["...", ".~.", "..."]), "lamp", &[(2, 2)]);
        let both = [lake, view(["...", "~=~", "..."])].map(|mut scene| {
            scene.clock_ms = 200;
            painted(&kit, &moving, &scene)
        });
        for r in stills {
            let shown = both
                .iter()
                .any(|buf| buf.sprites().iter().any(|s| s.src == src_rect(second(r))));
            assert!(shown, "{r:?}");
        }
        // The glyph skin's ground has no pictures to move.
        let glyphs = sprite(None).with_motion(two_frames(&stills, TilePhase::Together));
        let mut scene = view(["...", ".~.", "..."]);
        scene.clock_ms = 200;
        assert_eq!(
            painted(&kit, &glyphs, &scene),
            painted(&kit, &sprite(None), &scene)
        );
    }

    /// A 3 × 3 view of water from `origin`.
    fn sea(origin: Pos, clock_ms: u64) -> MapScene<Piece> {
        let mut scene = MapScene::new(origin, (3, 3));
        scene.set_terrain(|_| Some(WATER));
        scene.clock_ms = clock_ms;
        scene
    }

    #[test]
    fn by_tile_each_map_tile_keeps_its_own_frame_as_the_view_pans() {
        let kit = Kit::new();
        let water = tiles(kit.tiles_image()).look.tiles[&WATER];
        let skin = sprite(Some(tiles(kit.tiles_image())))
            .with_motion(two_frames(&[water], TilePhase::ByTile));
        // Each tile's own picture: `a` the still, `b` the second frame, a
        // row of the view at a time.
        let frames = |scene: &MapScene<Piece>| -> String {
            let buf = painted(&kit, &skin, scene);
            let mut rows = Vec::new();
            for row in buf.sprites()[..9].chunks(3) {
                let row = row
                    .iter()
                    .map(|s| if s.src == src_rect(water) { 'a' } else { 'b' });
                rows.push(row.collect::<String>());
            }
            rows.join(" ")
        };
        let at_0 = frames(&sea(p(0, 0), 0));
        assert_eq!(at_0, BY_TILE_AT_0);
        assert!(at_0.contains('a') && at_0.contains('b'));
        // Panned one tile right: each map tile shows what it showed.
        let panned = frames(&sea(p(1, 0), 0));
        let shifted = |s: &str| -> String {
            s.split(' ')
                .map(|row| &row[1..])
                .collect::<Vec<_>>()
                .join(" ")
        };
        let cut = |s: &str| -> String {
            s.split(' ')
                .map(|row| &row[..2])
                .collect::<Vec<_>>()
                .join(" ")
        };
        assert_eq!(cut(&panned), shifted(&at_0));
        // A clock half a cycle on swaps every tile.
        let later = frames(&sea(p(0, 0), 200));
        let flipped: String = at_0
            .chars()
            .map(|c| match c {
                'a' => 'b',
                'b' => 'a',
                c => c,
            })
            .collect();
        assert_eq!(later, flipped);
    }

    /// The frames of the view of water from (0, 0) at clock 0, by tile.
    const BY_TILE_AT_0: &str = "aba bab bab";

    #[test]
    fn the_tint_over_a_moving_tile_has_the_shape_of_the_frame_shown() {
        let kit = Kit::new();
        let water = tiles(kit.tiles_image()).look.tiles[&WATER];
        let skin = shore(&kit).with_motion(two_frames(&[water], TilePhase::Together));
        let mut scene = view(["...", ".~.", "..."]);
        scene.tint([p(1, 1)], MOVE);
        for (clock, src) in [(0, src_rect(water)), (200, src_rect(second(water)))] {
            scene.clock_ms = clock;
            let buf = painted(&kit, &skin, &scene);
            let wash = *buf.sprites().last().unwrap();
            assert_eq!(wash.paint, Paint::Solid(kit.looks().range(MOVE)));
            assert_eq!((wash.src, wash.dest), (src, Rect::new(24, 28, 24, 24)));
        }
    }

    #[test]
    fn tints_blend_as_the_glyph_skin_blends() {
        let red = Rgb::new(200, 0, 0);
        let blue = Rgb::new(0, 0, 255);
        assert_eq!(blend(&[]), (1.0, [0.0; 3]));
        let (kept, added) = blend(&[(red, 0.75)]);
        assert!((kept - 0.25).abs() < 1e-6);
        assert!((added[0] - 150.0).abs() < 1e-4 && added[1].abs() < 1e-6);
        // Bad strengths: none (NaN) or clamped.
        assert_eq!(blend(&[(red, f32::NAN)]), (1.0, [0.0; 3]));
        assert_eq!(blend(&[(red, -1.0)]), (1.0, [0.0; 3]));
        assert_eq!(blend(&[(red, 2.0)]), blend(&[(red, 1.0)]));
        // Whatever the tile's color, `kept × tile + added` is the tile
        // lerped towards each tint in turn.
        let tints = [(red, 0.75), (blue, 0.75), (Rgb::new(9, 200, 9), 0.3)];
        let (kept, added) = blend(&tints);
        for tile in [
            Rgb::new(0, 0, 0),
            Rgb::new(255, 255, 255),
            Rgb::new(30, 140, 60),
        ] {
            let glyph = tints.iter().fold(tile, |bg, &(c, t)| bg.lerp(c, t));
            let channels = [tile.r, tile.g, tile.b].into_iter().zip(added);
            let ours: Vec<f32> = channels.map(|(v, a)| kept * f32::from(v) + a).collect();
            for (o, g) in ours.iter().zip([glyph.r, glyph.g, glyph.b]) {
                assert!(
                    (o - f32::from(g)).abs() <= 1.5,
                    "{tile:?}: {ours:?} vs {glyph:?}"
                );
            }
        }
    }

    #[test]
    fn a_tinted_tile_has_its_own_shape_over_it_in_the_tints_color() {
        let kit = Kit::new();
        let looks = kit.looks();
        let s = shore(&kit);
        let mut scene = view(["...", ".~.", "..."]);
        scene.tint([p(0, 0)], MOVE);
        scene.tint([p(1, 1)], DANGER);
        scene.tint([p(1, 1)], ATTACK);
        let buf = painted(&kit, &s, &scene);
        // After the tiles and the shore: the grass tile's own shape in the
        // range's color, three quarters strong.
        let wash = sprite_at(&buf, 13);
        assert_eq!(
            (wash.src, wash.dest),
            (own(&kit, GRASS), Rect::new(0, 4, 24, 24))
        );
        assert_eq!(
            (wash.paint, wash.opacity),
            (Paint::Solid(looks.range(MOVE)), 191)
        );
        assert_eq!((wash.clip, wash.layer), (wash.dest, Depth::Under));
        // Two ranges: their mix, fifteen sixteenths strong.
        let both = sprite_at(&buf, 14);
        let (danger, attack) = (looks.range(DANGER), looks.range(ATTACK));
        assert_eq!(both.paint, Paint::Solid(danger.lerp(attack, 0.8)));
        assert_eq!((both.src, both.opacity), (own(&kit, WATER), 239));
        assert_eq!(both.dest, Rect::new(24, 28, 24, 24));
        assert_eq!(buf.items().len(), 15);
        // Off the map, a range tints the dark under it.
        let mut scene = plains();
        scene.tiles[0].terrain = None;
        scene.tint([p(0, 0)], HEAL);
        let buf = painted(&kit, &s, &scene);
        // After the five tiles on the map, and the shore round the water.
        let off = buf
            .items()
            .iter()
            .find_map(|item| match item {
                Item::Rect(o) => Some(*o),
                _ => None,
            })
            .unwrap();
        assert_eq!(
            off.color,
            looks.dark().lerp(looks.range(HEAL), OVERLAY_BLEND)
        );
        assert_eq!(
            (off.rect, off.layer),
            (Rect::new(0, 4, 24, 24), Depth::Under)
        );
    }

    #[test]
    fn a_tile_is_tinted_only_as_strongly_as_its_tints_are() {
        let rect = Rect::new(8, 16, 24, 24);
        let kit = Kit::new();
        let own = Some(Picture {
            image: kit.tiles_image(),
            rect: tiles(kit.tiles_image()).look.tiles[&GRASS],
        });
        let base = Rgb::new(200, 100, 40);
        let red = Rgb::new(250, 0, 0);
        // Whatever is under a tile with no picture: here not black.
        let mut buf = blank();
        paint_tinted(&mut buf, rect, None, &[(red, 0.5)], base);
        let over = rect_at(&buf, 0);
        assert_eq!((over.rect, over.color), (rect, Rgb::new(225, 50, 20)));
        assert_eq!(over.color, base.lerp(red, 0.5));
        // No tints: nothing, with a picture or without.
        paint_tinted(&mut buf, rect, None, &[], base);
        paint_tinted(&mut buf, rect, own, &[], base);
        // Tints of no strength: nothing over a picture.
        paint_tinted(&mut buf, rect, own, &[(red, 0.0)], base);
        assert_eq!(buf.items().len(), 1);
        // The faintest tint is there.
        paint_tinted(&mut buf, rect, own, &[(red, 0.01)], base);
        let faint = sprite_at(&buf, 1);
        assert_eq!((faint.paint, faint.opacity), (Paint::Solid(red), 3));
        // A full one covers the tile.
        paint_tinted(&mut buf, rect, own, &[(red, 1.0)], base);
        assert_eq!(sprite_at(&buf, 2).opacity, 255);
    }

    #[test]
    fn flashes_tint_towards_the_terrain_color_then_the_ranges() {
        let kit = Kit::new();
        let looks = kit.looks();
        let fg = kit.palette.lookup("grass_fg").unwrap();
        let attack = looks.range(ATTACK);
        let mut tile = TileView {
            terrain: Some(GRASS),
            flashes: vec![1.0, 0.5],
            becomes: None,
            light: None,
        };
        assert_eq!(
            tints(&looks, &tile, &[ATTACK], OVERLAY_BLEND),
            [
                (fg, OVERLAY_BLEND),
                (fg, OVERLAY_BLEND * 0.5),
                (attack, OVERLAY_BLEND),
            ]
        );
        // A tile that would change: nothing.
        tile.becomes = Some(WATER);
        let found = tints(&looks, &tile, &[ATTACK], OVERLAY_BLEND);
        assert!(found.is_empty(), "{found:?}");
        // Off the map, a flash has no color to go towards.
        let off = TileView {
            terrain: None,
            flashes: vec![1.0],
            becomes: None,
            light: None,
        };
        assert_eq!(
            tints(&looks, &off, &[ATTACK], OVERLAY_BLEND),
            [(attack, OVERLAY_BLEND)]
        );
        // A terrain the game lacks: no color either.
        let unknown = TileView {
            terrain: Some(TerrainId(999)),
            ..off
        };
        assert_eq!(tints(&looks, &unknown, &[], OVERLAY_BLEND), []);
    }

    #[test]
    fn a_tile_with_no_flash_has_no_terrain_color_looked_up() {
        let kit = Kit::new();
        let looks = kit.looks();
        let mut tile = TileView {
            terrain: Some(GRASS),
            flashes: Vec::new(),
            becomes: None,
            light: None,
        };
        let count = || LOOKUPS.with(core::cell::Cell::get);
        let before = count();
        assert_eq!(tints(&looks, &tile, &[], OVERLAY_BLEND), []);
        assert_eq!(count(), before);
        tile.flashes.push(1.0);
        assert_eq!(tints(&looks, &tile, &[], OVERLAY_BLEND).len(), 1);
        assert_eq!(count(), before + 1);
    }

    proptest! {
        /// Whatever the scene, the area and the tile size: every tile of
        /// the map that is drawn has exactly one picture of its own, on
        /// its own pixels (none if the tiles have none for what it
        /// shows); and every picture, or part of one, placed pictures
        /// too, lies inside drawn tiles of the map.
        #[test]
        fn every_tile_of_the_map_has_one_picture_of_its_own_and_none_spills(
            scene in any_scene(),
            area in any_area(),
            tile in (8..=64u32, 8..=64u32),
            props in prop::collection::btree_map(
                (-3..48i32, -3..42i32),
                prop::sample::select(vec!["lamp", "well"]),
                0..6,
            ),
        ) {
            let kit = Kit::new();
            let mut terrain = with_indoor(layered(kit.tiles_image()));
            terrain.tile_px = tile;
            // And a face taller than the toy's tiles, off its points,
            // that leaves the bridges bare.
            let face = ImageRect { x: 0, y: 96, w: 24, h: 37 };
            let mut face_layer = CornerLayer::new(BTreeSet::from([WATER]), [Some(face); MIXES]);
            face_layer.skip = BTreeSet::from([BRIDGE]);
            face_layer.offset = (5, -7);
            terrain.look.layers.push(Layer::Corners(face_layer));
            // And a lamp, in every look, for a map to place.
            for look in core::iter::once(&mut terrain.look).chain(terrain.looks.values_mut()) {
                look.props.insert("lamp".to_owned(), LAMP);
            }
            let s = sprite(Some(terrain));
            // The ground alone: nothing on it, nothing tinting it.
            let mut scene = scene;
            scene.look.props = props.into_iter().map(|(at, name)| (at, name.to_owned())).collect();
            scene.units.clear();
            scene.cursor = None;
            scene.path.clear();
            scene.threat = None;
            scene.ranges.clear();
            for tile in &mut scene.tiles {
                tile.flashes.clear();
            }
            let mut buf = blank();
            s.paint(&kit.looks(), &scene, area, &crate::grid::NoUnits, &mut buf);
            prop_assert!(buf.overlays().is_empty());
            let grid = s.grid(&scene, area);
            let shown = Shown::of(&scene);
            let (across, down) = grid.tiles;
            let on_map: Vec<(i32, i32, PxRect)> = (0..down)
                .flat_map(|dy| (0..across).map(move |dx| (dx, dy)))
                .filter(|&(dx, dy)| scene.tile_at(dx, dy).is_some_and(|t| t.terrain.is_some()))
                .map(|(dx, dy)| (dx, dy, grid.rect_at(dx, dy)))
                .collect();
            // A terrain's own tile is on the image's first row (the
            // outdoor look) or its fourth (the indoor one); the layers'
            // pictures are below them.
            let sprites = buf.sprites();
            let own = |sprite: &&Sprite| sprite.src.y < 96;
            // Every terrain has a tile; a made-up id past them has none.
            for &(dx, dy, rect) in &on_map {
                let pictures = sprites.iter().filter(own).filter(|s| s.dest == rect);
                // A tile wholly off the console has nothing to show.
                let seen = rect.intersect(&buf.pixel_bounds()).is_some();
                let has = seen && shown.at(dx, dy).is_some_and(|id| id.0 < 4);
                prop_assert_eq!(pictures.count(), usize::from(has), "tile ({}, {})", dx, dy);
            }
            let area_of = |r: PxRect| i64::from(r.w) * i64::from(r.h);
            for sprite in &sprites {
                let parts = on_map.iter().filter_map(|(_, _, tile)| tile.intersect(&sprite.clip));
                let covered: i64 = parts.map(area_of).sum();
                prop_assert_eq!(covered, area_of(sprite.clip), "{:?}", sprite);
            }
            // No part of the face is on a bridge.
            let faces = sprites.iter().filter(|s| (s.src.w, s.src.h) == (24, 37));
            for sprite in faces {
                for &(dx, dy, rect) in &on_map {
                    if shown.at(dx, dy) == Some(BRIDGE) {
                        prop_assert_eq!(rect.intersect(&sprite.clip), None, "{:?}", sprite);
                    }
                }
            }
        }
    }

    #[test]
    fn an_empty_place_is_drawn_nowhere() {
        // Not a map at all: nothing.
        let kit = Kit::new();
        let s = shore(&kit);
        let empty = MapScene::<Piece>::new(Pos::new(0, 0), (3, 3));
        let found = painted(&kit, &s, &empty);
        assert!(found.items().is_empty(), "{:?}", found.items());
    }
}
