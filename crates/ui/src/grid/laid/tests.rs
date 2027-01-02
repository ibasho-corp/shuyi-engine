//! Tests of what a painter lays on the ground: where the step comes in each
//! skin, and how what it lays is tinted.

use core::cell::RefCell;

use shuyi_assets::image::{ImageRect, Picture};
use shuyi_core::Pos;

use super::*;
use crate::frame::glyph_buffer::{Cell, Item, Rect, SortKey, Sprite};
use crate::grid::glyph::OVERLAY_BLEND;
use crate::grid::pieces::{self, PieceLook, PieceOptions};
use crate::grid::scene::{CursorStyle, CursorView, RangeName};
use crate::grid::skin::{GridSkin, NoUnits};
use crate::grid::sprite::tests::{blank, p, plains, sheets, skin};
use crate::toy::grid::{GLYPH, Kit, ONE_BIT, Piece, WATER, tile_at};

/// 48 × 64 px: the whole 3 × 2 view in every skin.
const AREA: Rect = Rect::new(2, 1, 10, 4);

/// The colour of what the tests lay on the ground.
const TREE: Rgb = Rgb::new(40, 120, 50);

/// The game's data of these tests: where its trees stand.
#[derive(Debug, Clone, PartialEq)]
struct Trees(Vec<Pos>);

type Scene = MapScene<Piece, Trees>;

/// The four skins: glyphs, one bit, terrain tiles, and pictures on glyph
/// ground.
fn skins(kit: &Kit) -> [Box<dyn GridSkin<Piece, Trees>>; 4] {
    [
        Box::new(GLYPH),
        Box::new(ONE_BIT),
        Box::new(skin(kit)),
        Box::new(sheets()),
    ]
}

/// Lays each tree as a rectangle over its tile and the one above.
struct Plants;

impl UnitPainter<Piece, Trees> for Plants {
    fn paint_ground(&self, scene: &Scene, grid: &Grid, buf: &mut GlyphBuffer) {
        for &tree in &scene.map.0 {
            let tile = grid.rect(tree).expect("a tile in view");
            let tall = Rect::new(tile.x, tile.y - tile.h, tile.w, 2 * tile.h);
            // Over the glyphs and keyed: laid on the ground all the same.
            let tree = Overlay::new(tall, TREE, Layer::Over).with_sort(SortKey::UNITS);
            buf.add_overlay(tree);
        }
    }

    fn paint(&self, scene: &Scene, grid: &Grid, buf: &mut GlyphBuffer) {
        for piece in &scene.units {
            let tile = grid.rect(piece.pos).expect("a tile in view");
            buf.add_overlay(Overlay::new(tile, UNIT, Layer::Under));
        }
    }
}

/// The colour of [`Plants`]' units.
const UNIT: Rgb = Rgb::new(9, 8, 7);

fn painted(
    kit: &Kit,
    skin: &dyn GridSkin<Piece, Trees>,
    units: &dyn UnitPainter<Piece, Trees>,
    scene: &Scene,
) -> GlyphBuffer {
    let mut buf = blank();
    skin.paint(&kit.looks(), scene, AREA, units, &mut buf);
    buf
}

/// The plains with a tree on (0, 1), reaching up over (0, 0).
fn wood() -> Scene {
    plains().with_map(Trees(vec![p(0, 1)]))
}

/// Writes each step's name and the data it read.
#[derive(Default)]
struct Steps(RefCell<Vec<(&'static str, Trees)>>);

impl Steps {
    fn note(&self, step: &'static str, scene: &Scene) {
        self.0.borrow_mut().push((step, scene.map.clone()));
    }
}

impl UnitPainter<Piece, Trees> for Steps {
    fn paint_ground(&self, scene: &Scene, _: &Grid, _: &mut GlyphBuffer) {
        self.note("ground", scene);
    }
    fn paint_under(&self, scene: &Scene, _: &Grid, _: &mut GlyphBuffer) {
        self.note("under", scene);
    }
    fn paint(&self, scene: &Scene, _: &Grid, _: &mut GlyphBuffer) {
        self.note("units", scene);
    }
    fn paint_over(&self, scene: &Scene, _: &Grid, _: &mut GlyphBuffer) {
        self.note("over", scene);
    }
}

#[test]
fn every_skin_calls_the_four_steps_in_order_with_the_scenes_data() {
    let kit = Kit::new();
    for skin in skins(&kit) {
        let steps = Steps::default();
        painted(&kit, skin.as_ref(), &steps, &wood());
        let data = wood().map;
        let expect = ["ground", "under", "units", "over"].map(|step| (step, data.clone()));
        assert_eq!(steps.0.into_inner(), expect, "{}", skin.name());
    }
}

#[test]
fn a_tree_over_two_tiles_is_tinted_on_the_one_in_a_range() {
    let kit = Kit::new();
    let mut scene = wood();
    scene.tint([p(0, 1)], RangeName("move"));
    let blue = kit.looks().range(RangeName("move"));
    // One bit fills its tiles instead: below.
    let [glyph, _, tiles, sheets] = skins(&kit);
    for skin in [glyph, tiles, sheets] {
        let name = skin.name();
        let buf = painted(&kit, skin.as_ref(), &Plants, &scene);
        let grid = skin.grid(&scene, AREA);
        let over_tree: Vec<Overlay> = buf
            .overlays()
            .into_iter()
            .skip_while(|o| o.color != TREE)
            .skip(1)
            .collect();
        let wash = Overlay::new(grid.rect(p(0, 1)).unwrap(), blue, Layer::Under)
            .with_opacity(to_channel(255.0 * OVERLAY_BLEND));
        assert_eq!(over_tree, [wash], "{name}");
        // Its cells are tinted by the wash alone, not twice.
        let (x, y) = (grid.corner.0 / 8, grid.corner.1 / 16);
        if name != "sprite" {
            let bg = |y: i32| buf.get(x, y).map(|c| c.bg);
            assert_eq!(bg(y), bg(y + 1), "{name}");
        }
    }
}

#[test]
fn one_bit_fills_the_tile_under_the_tree() {
    let kit = Kit::new();
    let mut scene = wood();
    scene.tint([p(0, 1)], RangeName("move"));
    let buf = painted(&kit, &ONE_BIT, &Plants, &scene);
    let blue = kit.looks().range(RangeName("move"));
    // A cell is left at the side.
    assert_eq!(buf.get(3, 2).map(|c| c.bg), Some(blue));
    assert_ne!(buf.get(3, 1).map(|c| c.bg), Some(blue));
    assert_eq!(buf.overlays().len(), 1);
    // A flash in a style that blends still tints a tile with no fill.
    let blends = ONE_BIT.with_style(
        ONE_BIT
            .style
            .with_flash(crate::grid::glyph::FlashLook::Blend),
    );
    let mut flashing = wood();
    flashing.tiles[3].flashes.push(1.0);
    let washes = |skin| painted(&kit, skin, &Plants, &flashing).overlays().len();
    assert_eq!(washes(&blends), 2);
}

#[test]
fn a_flash_tints_the_tree_and_a_tile_that_would_change_does_not() {
    let kit = Kit::new();
    for skin in [&GLYPH as &dyn GridSkin<Piece, Trees>, &self::skin(&kit)] {
        let mut scene = wood();
        scene.tiles[3].flashes.push(0.5);
        let count = |scene: &Scene| painted(&kit, skin, &Plants, scene).overlays().len();
        assert_eq!(count(&scene), 2, "{}", skin.name());
        scene.tiles[3].becomes = Some(WATER);
        assert_eq!(count(&scene), 1, "{}", skin.name());
    }
}

/// A tile off the map, tinted, would be an opaque square: what stands over
/// it from the tile below still shows through its tint.
#[test]
fn a_tree_over_a_tinted_tile_off_the_map_shows() {
    let kit = Kit::new();
    let mut scene = wood();
    scene.tiles[0].terrain = None;
    scene.tint([p(0, 0), p(1, 0)], RangeName("move"));
    let buf = painted(&kit, &skin(&kit), &Plants, &scene);
    let wash = buf.overlays().into_iter().find(|o| o.color != TREE);
    assert!(wash.is_some_and(|o| o.opacity < 255), "{wash:?}");
}

#[test]
fn a_tree_lies_under_the_path_the_units_and_the_cursor_in_each_skin() {
    let kit = Kit::new();
    let looks = kit.looks();
    let mut scene = wood();
    scene.path = vec![p(0, 0), p(0, 1)];
    scene.push_unit(Piece::new(1, 'y', p(0, 1)));
    scene.cursor = Some(CursorView::new(p(0, 1), 1.0, CursorStyle::Corners));
    for skin in skins(&kit) {
        let name = skin.name();
        let buf = painted(&kit, skin.as_ref(), &Plants, &scene);
        let rects = buf.overlays();
        let first = |color: Rgb| rects.iter().position(|o| o.color == color);
        let tree = first(TREE);
        assert_eq!(rects[tree.unwrap()].layer, Layer::Under, "{name}");
        for over in [looks.path(&GLYPH.colors), UNIT, looks.cursor(&GLYPH.colors)] {
            assert!(tree < first(over), "{name}: {over:?} in {rects:?}");
        }
    }
}

/// Tall pictures by the pieces' painter, keyed and over the glyphs there:
/// on the ground row by row, and in the map's light.
struct Pictures(Picture);

impl<M> UnitPainter<Piece, M> for Pictures {
    fn paint_ground(&self, _: &MapScene<Piece, M>, grid: &Grid, buf: &mut GlyphBuffer) {
        let trees = [p(0, 1), p(0, 0)].map(|tile| PieceLook::new(tile, self.0));
        pieces::paint(grid, &trees, buf, PieceOptions::new().with_clip(false));
        // A solid one keeps its colour, and a default key goes first.
        let src = Rect::new(0, 0, 8, 8);
        let dest = grid.rect_at(1, 1);
        let solid = Sprite::new(self.0.image, src, dest, Layer::Over);
        buf.add_sprite(solid.painted(Paint::Solid(TREE)));
    }

    fn paint(&self, _: &MapScene<Piece, M>, _: &Grid, _: &mut GlyphBuffer) {}
}

#[test]
fn pictures_on_the_ground_keep_their_order_and_take_the_maps_light() {
    let kit = Kit::new();
    let image = kit.tiles_image();
    let rect = ImageRect {
        h: 24,
        ..tile_at(0, 3)
    };
    let painter = Pictures(Picture { image, rect });
    let mut scene = plains();
    scene.look.light = "dusk".to_owned();
    let dusk = kit.lights.get("dusk").unwrap();
    let lit = |skin: &dyn GridSkin<Piece>| {
        let mut before = blank();
        skin.paint(&kit.looks(), &scene, AREA, &NoUnits, &mut before);
        let mut buf = blank();
        skin.paint(&kit.looks(), &scene, AREA, &painter, &mut buf);
        buf.sprites().split_off(before.sprites().len())
    };
    for (skin, light) in [
        (
            &self::skin(&kit) as &dyn GridSkin<Piece>,
            Paint::Shaded(dusk),
        ),
        (&GLYPH, Paint::Image),
    ] {
        let laid = lit(skin);
        let paints: Vec<Paint> = laid.iter().map(|s| s.paint).collect();
        assert_eq!(paints, [Paint::Solid(TREE), light, light]);
        assert!(laid[1].dest.y < laid[2].dest.y, "{laid:?}");
        for s in laid {
            assert_eq!((s.layer, s.sort), (Layer::Under, SortKey::DEFAULT));
        }
    }
}

/// Lays a picture over the tile (0, 1) and the one above, and a solid one
/// and a rectangle, which no light changes, on (0, 1).
struct Lamp(Picture);

impl UnitPainter<Piece, Trees> for Lamp {
    fn paint_ground(&self, _: &Scene, grid: &Grid, buf: &mut GlyphBuffer) {
        let (above, tile) = (grid.rect_at(0, 0), grid.rect_at(0, 1));
        let tall = Rect::new(above.x, above.y, above.w, above.h + tile.h);
        let src = Rect::new(0, 0, 8, 8);
        let image = self.0.image;
        buf.add_sprite(Sprite::new(image, src, tall, Layer::Under));
        let solid = Sprite::new(image, src, tile, Layer::Under);
        buf.add_sprite(solid.painted(Paint::Solid(TREE)));
        buf.add_overlay(Overlay::new(tile, TREE, Layer::Under));
    }

    fn paint(&self, _: &Scene, _: &Grid, _: &mut GlyphBuffer) {}
}

#[test]
fn a_laid_picture_takes_the_light_of_each_tile_it_is_over() {
    let kit = Kit::new();
    let image = kit.tiles_image();
    let painter = Lamp(Picture {
        image,
        rect: tile_at(0, 0),
    });
    let dusk = Paint::Shaded(kit.lights.get("dusk").unwrap());
    for skin in skins(&kit) {
        let name = skin.name();
        // The map's light shades the pictures on terrain tiles alone.
        let on_tiles = name == "sprite";
        let (above, tile) = {
            let grid = skin.grid(&wood(), AREA);
            (grid.rect_at(0, 0), grid.rect_at(0, 1))
        };
        let whole = Rect::new(above.x, above.y, above.w, above.h + tile.h);
        let lit = |scene: &Scene| -> Vec<(PxRect, Paint)> {
            let before = painted(&kit, skin.as_ref(), &NoUnits, scene)
                .sprites()
                .len();
            let buf = painted(&kit, skin.as_ref(), &painter, scene);
            assert!(buf.overlays().iter().any(|o| o.color == TREE), "{name}");
            let mut laid = buf.sprites().split_off(before);
            let solid = laid.pop().expect("the solid one");
            assert_eq!((solid.clip, solid.paint), (tile, Paint::Solid(TREE)));
            laid.iter().map(|s| (s.clip, s.paint)).collect()
        };
        let mut scene = wood();
        assert_eq!(lit(&scene), [(whole, Paint::Image)], "{name}");
        scene.light_tile(p(0, 1), "dusk");
        assert_eq!(lit(&scene), [(above, Paint::Image), (tile, dusk)], "{name}");
        // One light over both: whole. A light the game lacks is none.
        scene.light_tile(p(0, 0), "dusk");
        assert_eq!(lit(&scene), [(whole, dusk)], "{name}");
        scene.light_tile(p(0, 0), "no such light");
        assert_eq!(lit(&scene), [(above, Paint::Image), (tile, dusk)], "{name}");
        // Off the map there is no ground to light.
        scene.light_tile(p(0, 0), "dusk");
        scene.tiles[0].terrain = None;
        let off = lit(&scene);
        assert_eq!(off, [(above, Paint::Image), (tile, dusk)], "{name}");
        // In a map at dusk, a tile lit as at noon.
        let mut dark = wood();
        dark.look.light = "dusk".to_owned();
        dark.light_tile(p(0, 1), "noon");
        let want = if on_tiles {
            vec![(above, dusk), (tile, Paint::Image)]
        } else {
            vec![(whole, Paint::Image)]
        };
        assert_eq!(lit(&dark), want, "{name}");
    }
}

#[test]
fn on_glyph_ground_the_tint_over_something_laid_is_in_the_tiles_light() {
    let kit = Kit::new();
    let mut scene = wood();
    scene.tint([p(0, 0), p(0, 1)], RangeName("move"));
    scene.light_tile(p(0, 1), "dusk");
    let blue = kit.looks().range(RangeName("move"));
    let dusk = Paint::Shaded(kit.lights.get("dusk").unwrap()).apply(blue);
    assert_ne!(dusk, blue);
    let washes = |skin: &dyn GridSkin<Piece, Trees>| {
        let all = painted(&kit, skin, &Plants, &scene).overlays();
        let tints = all.into_iter().filter(|o| o.color != TREE);
        tints.map(|o| o.color).collect::<Vec<Rgb>>()
    };
    assert_eq!(washes(&GLYPH), [blue, dusk]);
    // Over terrain tiles no light shades a range.
    assert_eq!(washes(&self::skin(&kit)), [blue, blue]);
}

/// The scene's own data is set on the whole scene, the game's marks and the
/// tiles' lights too.
#[test]
fn a_scene_keeps_its_marks_and_lights_with_the_games_data() {
    let mut scene = plains();
    scene.mark([p(1, 0)], RangeName("eyes"));
    scene.light_tile(p(0, 1), "dusk");
    let with = scene.clone().with_map(Trees(Vec::new()));
    assert_eq!(with.marks, scene.marks);
    assert_eq!(with.tiles, scene.tiles);
    assert_eq!(with.with_map(()), scene);
}

/// Each picture in its own colours, whole.
fn plain(rect: PxRect) -> Vec<(PxRect, Paint)> {
    vec![(rect, Paint::Image)]
}

/// Two items off the ground and one on it keep each its own layer and key.
#[test]
fn every_item_there_before_keeps_its_own_layer_and_key() {
    let at = |x, layer| Overlay::new(Rect::new(x, 0, 8, 8), UNIT, layer);
    let low = at(0, Layer::Under).with_sort(SortKey::UNITS);
    let menu = at(8, Layer::Over).with_sort(SortKey::UI);
    let ground = at(16, Layer::Under);
    let tree = at(24, Layer::Over);
    let mut buf = GlyphBuffer::new(4, 2, Cell::new(' ', UNIT, UNIT));
    for item in [low, menu, ground] {
        buf.add_overlay(item);
    }
    buf.lay_down(plain, |buf| buf.add_overlay(tree));
    buf.seal();
    let mut all = buf.overlays();
    all.sort_by_key(|o| o.rect.x);
    let laid = Overlay {
        layer: Layer::Under,
        ..tree
    };
    assert_eq!(all, [low, menu, ground, laid]);
}

/// What was on the buffer before the map keeps its layer and key, and a
/// painter that lays nothing changes nothing.
#[test]
fn only_what_the_step_adds_is_laid_down() {
    let menu = Overlay::new(Rect::new(0, 0, 8, 8), UNIT, Layer::Over).with_sort(SortKey::UI);
    let mut buf = GlyphBuffer::new(4, 2, Cell::new(' ', UNIT, UNIT));
    buf.add_overlay(menu);
    let before = buf.clone();
    assert_eq!(buf.lay_down(plain, |_| {}), Vec::<PxRect>::new());
    assert_eq!(buf, before);
    let low = Overlay::new(Rect::new(8, 8, 8, 8), TREE, Layer::Over);
    let laid = buf.lay_down(plain, |buf| {
        buf.add_overlay(low.with_sort(SortKey::UNITS.with_y(9)));
        buf.add_overlay(Overlay::new(Rect::new(0, 0, 4, 4), TREE, Layer::Over));
    });
    assert_eq!(laid, [Rect::new(0, 0, 4, 4), low.rect]);
    buf.seal();
    assert!(buf.items().contains(&Item::Rect(menu)));
    assert!(
        buf.overlays()
            .iter()
            .skip(1)
            .all(|o| o.layer == Layer::Under)
    );
}

/// A painter that seals the buffer, or fills cells (which seals it, and
/// cuts what is there), moves the items there before: they still keep their
/// layer and key, and what it added is still what is laid down.
#[test]
fn a_step_that_seals_or_fills_lays_down_its_own_items_alone() {
    let menu = Overlay::new(Rect::new(0, 0, 32, 16), UNIT, Layer::Over).with_sort(SortKey::UI);
    let under = Overlay::new(Rect::new(0, 0, 32, 16), UNIT, Layer::Under);
    let tree = Overlay::new(Rect::new(8, 16, 8, 8), TREE, Layer::Over).with_sort(SortKey::UNITS);
    let ground = Overlay::new(tree.rect, TREE, Layer::Under);
    let blank = Cell::new(' ', UNIT, UNIT);
    let lay = |step: &dyn Fn(&mut GlyphBuffer)| {
        let mut buf = GlyphBuffer::new(4, 2, blank);
        buf.add_overlay(menu);
        buf.add_overlay(under);
        let laid = buf.lay_down(plain, |buf| {
            buf.add_overlay(tree);
            step(buf);
        });
        assert_eq!(laid, [tree.rect]);
        buf.seal();
        let of = |layer| move |o: &Overlay| o.layer == layer;
        let all = buf.overlays();
        let over: Vec<Overlay> = all.iter().copied().filter(of(Layer::Over)).collect();
        let under: Vec<Overlay> = all.into_iter().filter(of(Layer::Under)).collect();
        (over, under)
    };
    assert_eq!(lay(&GlyphBuffer::seal), (vec![menu], vec![under, ground]));
    // The second cell of the first row: each is cut in two.
    let parts = |o: Overlay| {
        [(0, 8), (16, 16)].map(|(x, w)| Overlay {
            rect: Rect::new(x, 0, w, 16),
            ..o
        })
    };
    let (over, below) = lay(&|buf| buf.fill_rect(Rect::new(1, 0, 1, 1), blank));
    assert_eq!(over, parts(menu));
    let [left, right] = parts(under);
    assert_eq!(below, [left, right, ground]);
}

/// Writes a letter in each cell of the tile (0, 1).
struct Crops;

/// What [`Crops`] writes.
const CROP: Cell = Cell::new('T', TREE, UNIT);

impl UnitPainter<Piece, Trees> for Crops {
    fn paint_ground(&self, _: &Scene, grid: &Grid, buf: &mut GlyphBuffer) {
        let tile = grid.rect_at(0, 1);
        for x in 0..2 {
            buf.set(tile.x / 8 + x, tile.y / 16, CROP);
        }
    }

    fn paint(&self, _: &Scene, _: &Grid, _: &mut GlyphBuffer) {}
}

#[test]
fn cells_laid_on_a_tile_that_would_change_stay_in_every_skin() {
    let kit = Kit::new();
    let mut scene = wood();
    scene.tiles[3].becomes = Some(WATER);
    scene.tiles[3].flashes.push(0.4);
    scene.tint([p(0, 1)], RangeName("move"));
    for skin in skins(&kit) {
        let name = skin.name();
        let tile = skin.grid(&scene, AREA).rect_at(0, 1);
        let cells = |units: &dyn UnitPainter<Piece, Trees>, scene: &Scene| {
            let buf = painted(&kit, skin.as_ref(), units, scene);
            [0, 1].map(|x| buf.get(tile.x / 8 + x, tile.y / 16).copied())
        };
        assert_eq!(cells(&Crops, &scene), [Some(CROP); 2], "{name}");
        // With nothing laid there it is the plain new terrain.
        let mut changed = wood();
        changed.tiles[3].terrain = Some(WATER);
        assert_eq!(cells(&NoUnits, &scene), cells(&NoUnits, &changed), "{name}");
    }
}

/// A tile that would become a terrain with no glyphs is drawn as it is, and
/// tinted as it is.
#[test]
fn a_tile_that_would_become_nothing_drawn_is_tinted() {
    let kit = Kit::new();
    let mut scene = plains().with_map(Trees(Vec::new()));
    scene.tint([p(0, 1)], RangeName("move"));
    let plain = painted(&kit, &GLYPH, &NoUnits, &scene);
    scene.tiles[3].becomes = Some(shuyi_core::TerrainId(999));
    assert_eq!(painted(&kit, &GLYPH, &NoUnits, &scene), plain);
}

#[test]
fn several_tints_are_one() {
    assert_eq!(one_tint(&[]), None);
    assert_eq!(one_tint(&[(TREE, 0.0)]), None);
    assert_eq!(one_tint(&[(TREE, 1.0)]), Some((TREE, 255)));
    assert_eq!(one_tint(&[(UNIT, 0.5), (TREE, 1.0)]), Some((TREE, 255)));
    let laid = Laid(vec![Rect::new(0, 0, 16, 16)]);
    assert!(laid.on(Rect::new(15, 15, 16, 16)) && !laid.on(Rect::new(16, 0, 16, 16)));
}

/// A rect over tiles in different lights is cut at the tiles' own edges,
/// with the view's corner off the console's and a tile that isn't square;
/// one that ends on a tile's edge takes nothing of the next tile.
#[test]
fn a_rect_is_cut_at_the_edges_of_the_tiles_it_lies_on() {
    let grid = Grid::top_down(p(0, 0), (4, 6)).with_corner((5, 7));
    let own = |dx: i32, dy: i32| {
        let channel = |v: i32| u8::try_from(v).unwrap();
        Paint::Solid(Rgb::new(channel(dx), channel(dy), 0))
    };
    let parts = in_lights(Rect::new(10, 14, 8, 9), &grid, own);
    assert_eq!(
        parts,
        [
            (Rect::new(10, 14, 3, 5), own(1, 1)),
            (Rect::new(13, 14, 4, 5), own(2, 1)),
            (Rect::new(17, 14, 1, 5), own(3, 1)),
            (Rect::new(10, 19, 3, 4), own(1, 2)),
            (Rect::new(13, 19, 4, 4), own(2, 2)),
            (Rect::new(17, 19, 1, 4), own(3, 2)),
        ]
    );
    let whole = Rect::new(9, 13, 4, 6);
    assert_eq!(in_lights(whole, &grid, own), [(whole, own(1, 1))]);
}
