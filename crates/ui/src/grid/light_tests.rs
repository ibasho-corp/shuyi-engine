//! Tests of a light per tile ([`TileView::light`](super::TileView::light))
//! and of the game's own marks ([`MapScene::marks`]) under every skin.

use alloc::collections::BTreeSet;

use proptest::prelude::*;
use shuyi_assets::image::ImageRect;
use shuyi_assets::lighting::Light;
use shuyi_assets::tileset::{CornerLayer, Layer as GroundLayer, MIXES};
use shuyi_core::Pos;

use super::scene::{MapScene, RangeName};
use super::skin::{GridSkin, NoUnits};
use super::sprite::SpriteSkin;
use super::testing::{any_area, any_range, any_scene};
use crate::frame::color::Rgb;
use crate::frame::glyph_buffer::{Cell, GlyphBuffer, Paint, PxRect, Rect, Sprite};
use crate::prelude::*;
use crate::toy::grid::{
    BRIDGE, GLYPH, GRASS, Kit, MOVE, ONE_BIT, Piece, WATER, layered, sprite, tiles,
};

/// 9 × 5 cells: 3 × 3 tiles of 24 px, the first one's corner at (0, 4).
const AREA: Rect = Rect::new(0, 0, 9, 5);

const EYES: RangeName = RangeName("eyes");

/// A picture two of the toy's tiles tall, in its tiles' image.
const LAMP: ImageRect = ImageRect {
    x: 96,
    y: 96,
    w: 24,
    h: 48,
};

const FILL: Cell = Cell::new('x', Rgb::new(100, 120, 140), Rgb::new(40, 50, 60));

fn p(x: i32, y: i32) -> Pos {
    Pos::new(x, y)
}

fn paint(
    kit: &Kit,
    skin: &dyn GridSkin<Piece>,
    scene: &MapScene<Piece>,
    area: Rect,
) -> GlyphBuffer {
    let mut buf = GlyphBuffer::new(100, 32, FILL);
    skin.paint(&kit.looks(), scene, area, &NoUnits, &mut buf);
    buf
}

/// The toy's tiles with its layers, a lamp to place, and a face taller than
/// a tile that leaves the bridges bare.
fn shore(kit: &Kit) -> SpriteSkin {
    let mut terrain = layered(kit.tiles_image());
    let face = ImageRect { h: 37, ..LAMP };
    let mut pictures = [Some(face); MIXES];
    pictures[0] = None;
    let mut layer = CornerLayer::new(BTreeSet::from([WATER]), pictures);
    layer.skip = BTreeSet::from([BRIDGE]);
    layer.offset = (5, -7);
    terrain.look.layers.push(GroundLayer::Corners(layer));
    terrain.look.props.insert("lamp".to_owned(), LAMP);
    sprite(Some(terrain))
}

/// Every skin: the sprite skin with layers and with none, on glyph ground,
/// the glyph skin and the one-bit style.
fn skins(kit: &Kit) -> Vec<Box<dyn GridSkin<Piece>>> {
    vec![
        Box::new(shore(kit)),
        Box::new(sprite(Some(tiles(kit.tiles_image())))),
        Box::new(sprite(None)),
        Box::new(GLYPH),
        Box::new(ONE_BIT),
    ]
}

/// A 3 × 3 view of grass, and as much round it.
fn meadow() -> MapScene<Piece> {
    let mut scene = MapScene::new(p(0, 0), (3, 3));
    scene.set_terrain(|_| Some(GRASS));
    scene
}

fn dusk(kit: &Kit) -> Light {
    kit.lights.get("dusk").unwrap()
}

/// Each sprite's pixels and paint.
fn painted(buf: &GlyphBuffer) -> Vec<(PxRect, Paint)> {
    let sprites = buf.sprites();
    sprites.iter().map(|s| (s.clip, s.paint)).collect()
}

#[test]
fn a_tile_in_a_light_of_its_own_has_its_picture_in_it() {
    let kit = Kit::new();
    let skin = sprite(Some(tiles(kit.tiles_image())));
    let mut scene = meadow();
    let plain = paint(&kit, &skin, &scene, AREA);
    scene.light_tile(p(1, 1), "dusk");
    scene.light_tile(p(2, 1), "no such light");
    scene.tint([p(1, 1)], MOVE);
    let lit = paint(&kit, &skin, &scene, AREA);
    let shaded = Paint::Shaded(dusk(&kit));
    for (i, sprite) in plain.sprites().iter().enumerate() {
        let want = if i == 4 {
            sprite.painted(shaded)
        } else {
            *sprite
        };
        assert_eq!(lit.sprites()[i], want, "{i}");
    }
    // The range over it is as strong as on any tile.
    let wash = lit.sprites()[9];
    assert_eq!(wash.paint, Paint::Solid(kit.looks().range(MOVE)));
    // In a map at dusk: a tile lit as at noon is plain, one in a light the
    // game lacks is in the map's.
    scene.look.light = "dusk".to_owned();
    scene.light_tile(p(1, 1), "noon");
    let map = paint(&kit, &skin, &scene, AREA);
    for (i, sprite) in map.sprites()[..9].iter().enumerate() {
        let want = if i == 4 { Paint::Image } else { shaded };
        assert_eq!(sprite.paint, want, "{i}");
    }
}

#[test]
fn a_picture_over_tiles_in_two_lights_is_cut_between_them() {
    let kit = Kit::new();
    let skin = shore(&kit);
    let mut scene = meadow();
    // A lamp on the middle tile, its top half over the tile above.
    scene.look.props.insert((1, 1), "lamp".to_owned());
    let (top, foot) = (Rect::new(24, 4, 24, 24), Rect::new(24, 28, 24, 24));
    let whole = Rect::new(24, 4, 24, 48);
    let lamp = |scene: &MapScene<Piece>| painted(&paint(&kit, &skin, scene, AREA)).split_off(9);
    let shaded = Paint::Shaded(dusk(&kit));
    assert_eq!(lamp(&scene), [(whole, Paint::Image)]);
    scene.light_tile(p(1, 1), "dusk");
    assert_eq!(lamp(&scene), [(top, Paint::Image), (foot, shaded)]);
    // Both in one light: whole again, in that light.
    scene.light_tile(p(1, 0), "dusk");
    assert_eq!(lamp(&scene), [(whole, shaded)]);
    // Two names of one light are one light.
    scene.light_tile(p(1, 1), "noon");
    scene.light_tile(p(1, 0), "no such light");
    assert_eq!(lamp(&scene), [(whole, Paint::Image)]);
    // A tile off the map still has no part of it.
    scene.light_tile(p(1, 1), "dusk");
    scene.tile_mut(p(1, 0)).unwrap().terrain = None;
    assert_eq!(
        painted(&paint(&kit, &skin, &scene, AREA)).split_off(8),
        [(foot, shaded)]
    );
}

#[test]
fn the_glyph_skin_shades_a_lit_tiles_cells_ranges_and_all() {
    let kit = Kit::new();
    let light = dusk(&kit);
    for skin in [GLYPH, ONE_BIT] {
        let mut scene = meadow();
        scene.tint([p(1, 1), p(2, 1)], MOVE);
        scene.tile_mut(p(1, 2)).unwrap().becomes = Some(WATER);
        // The map's light is a look of pictures: no cell changes by it.
        let plain = paint(&kit, &skin, &scene, AREA);
        scene.look.light = "dusk".to_owned();
        assert_eq!(paint(&kit, &skin, &scene, AREA), plain);
        for (x, y) in [(1, 1), (1, 2), (0, 0)] {
            scene.light_tile(p(x, y), "dusk");
        }
        scene.light_tile(p(2, 0), "no such light");
        scene.light_tile(p(2, 2), "noon");
        let lit = paint(&kit, &skin, &scene, AREA);
        let left = skin.style.side_cells;
        let shade = |c: Rgb| Rgb::from(light.apply([c.r, c.g, c.b]));
        for (x, y) in (0..32).flat_map(|y| (0..100).map(move |x| (x, y))) {
            let tile = ((x - left).div_euclid(2), y);
            let &cell = plain.get(x, y).unwrap();
            let want = if [(1, 1), (1, 2), (0, 0)].contains(&tile) {
                Cell::new(cell.glyph, shade(cell.fg), shade(cell.bg))
            } else {
                cell
            };
            assert_eq!(lit.get(x, y), Some(&want), "({x}, {y})");
        }
        // A tile off the map has no ground to shade.
        let mut void = MapScene::new(p(0, 0), (3, 3));
        let dark = paint(&kit, &skin, &void, AREA);
        void.light_tile(p(1, 1), "dusk");
        assert_eq!(paint(&kit, &skin, &void, AREA), dark);
    }
}

/// `scene` with a lamp on some of its tiles and nothing that tints one.
fn ground_only(mut scene: MapScene<Piece>) -> MapScene<Piece> {
    let at = scene.origin;
    for d in 0..4 {
        scene
            .look
            .props
            .insert((at.x + d, at.y + 1 + d), "lamp".to_owned());
    }
    scene.ranges.clear();
    for tile in &mut scene.tiles {
        tile.flashes.clear();
    }
    scene
}

/// The ground's sprites that show inside `tile`, each cut to it.
fn inside(sprites: &[Sprite], tile: PxRect) -> Vec<Sprite> {
    let cut = |s: &Sprite| {
        Some(Sprite {
            clip: s.clip.intersect(&tile)?,
            ..*s
        })
    };
    sprites.iter().filter_map(cut).collect()
}

proptest! {
    /// Whatever the scene, inside each tile of the map the same pictures are
    /// drawn with lights per tile as without, only in the tile's light.
    #[test]
    fn a_light_changes_only_the_paint_inside_its_tile(scene in any_scene(), area in any_area()) {
        let kit = Kit::new();
        let skin = shore(&kit);
        let lit = ground_only(scene);
        let mut plain = lit.clone();
        for tile in &mut plain.tiles {
            tile.light = None;
        }
        let grid = skin.grid(&lit, area);
        let (with, without) = (paint(&kit, &skin, &lit, area), paint(&kit, &skin, &plain, area));
        let (with, without) = (with.sprites(), without.sprites());
        for (dx, dy) in (0..grid.tiles.1).flat_map(|dy| (0..grid.tiles.0).map(move |dx| (dx, dy))) {
            let Some(tile) = lit.tile_at(dx, dy) else { continue };
            let rect = grid.rect_at(dx, dy);
            let mut want = inside(&without, rect);
            let name = tile.light.as_deref().unwrap_or(&lit.look.light);
            // A light the toy lacks is the map's, and noon is plain.
            let light = if name == "midnight" { lit.look.light.as_str() } else { name };
            let shown = if light == "dusk" { Paint::Shaded(dusk(&kit)) } else { Paint::Image };
            for sprite in want.iter_mut().filter(|s| s.image == kit.tiles_image()) {
                sprite.paint = shown;
            }
            prop_assert_eq!(inside(&with, rect), want, "tile ({}, {})", dx, dy);
        }
    }

    /// A light per tile that is the map's own, or one the game lacks,
    /// changes nothing under a skin with pictures, its sprites' count and
    /// clips included.
    #[test]
    fn a_tile_in_the_maps_light_is_drawn_as_one_with_none(
        mut scene in any_scene(),
        area in any_area(),
        unknown in any::<bool>(),
    ) {
        let kit = Kit::new();
        let skin = shore(&kit);
        for tile in &mut scene.tiles {
            tile.light = None;
        }
        let plain = paint(&kit, &skin, &scene, area);
        let name = if unknown { "midnight" } else { scene.look.light.as_str() }.to_owned();
        for tile in &mut scene.tiles {
            tile.light = Some(name.clone());
        }
        prop_assert_eq!(paint(&kit, &skin, &scene, area), plain);
    }

    /// No skin of the kit paints a game's marks.
    #[test]
    fn marks_are_left_to_the_games_painter(
        mut scene in any_scene(),
        area in any_area(),
        marks in prop::collection::vec(any_range(), 1..4),
    ) {
        let kit = Kit::new();
        scene.marks.clear();
        let mut marked = scene.clone();
        marked.marks = marks;
        for skin in skins(&kit) {
            let (with, without) = (
                paint(&kit, skin.as_ref(), &marked, area),
                paint(&kit, skin.as_ref(), &scene, area),
            );
            prop_assert_eq!(with, without, "{}", skin.name());
        }
    }
}

/// A mark of a range's name is no range.
#[test]
fn a_mark_named_as_a_range_is_not_painted_as_one() {
    let kit = Kit::new();
    for skin in skins(&kit) {
        let mut scene = meadow();
        let plain = paint(&kit, skin.as_ref(), &scene, AREA);
        scene.mark([p(1, 1)], MOVE);
        scene.mark([p(0, 0)], EYES);
        assert_eq!(scene.marks.len(), 2);
        assert_eq!(paint(&kit, skin.as_ref(), &scene, AREA), plain);
    }
}
