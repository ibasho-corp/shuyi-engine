use proptest::prelude::*;
use shuyi_assets::image::ImageRect;

use super::*;
use crate::frame::glyph_buffer::{Item, PxRect};
use crate::grid::glyph::{EdgeArrows, GlyphStyle};
use crate::grid::scene::{Ends, MapEdges};
use crate::grid::skin::{GridSkin, NoUnits};
use crate::grid::sprite::SpriteSkin;
use crate::grid::sprite::tests::{blank, fill, p, sheets, skin};
use crate::grid::testing::{any_area, any_scene};
use crate::toy::grid::{GLYPH, GRASS, Kit, Piece, SPRITE_WALK, sprite, tiles};

/// Away from the console's corner, so the grid's bounds start past 0.
const AREA: Rect = Rect::new(2, 3, 30, 20);

/// Boxes of the toy's tile sheet: right and left 8 × 13, down and up 13 × 8.
const BOXES: [ImageRect; 4] = [bx(0, 8, 13), bx(8, 13, 8), bx(24, 8, 13), bx(32, 13, 8)];

const fn bx(x: u32, w: u32, h: u32) -> ImageRect {
    ImageRect { x, y: 0, w, h }
}

fn marks(kit: &Kit, show: EdgeShow) -> EdgeMarks {
    EdgeMarks::new(kit.tiles_image(), BOXES, 1, show)
}

/// A 3 × 3 view of grass with more map on all four sides.
fn open() -> MapScene<Piece> {
    let mut scene = MapScene::new(p(0, 0), (3, 3));
    for tile in &mut scene.tiles {
        tile.terrain = Some(GRASS);
    }
    let all = Ends {
        before: true,
        after: true,
    };
    scene.more = MapEdges { x: all, y: all };
    scene
}

/// The arrows' sprites: those of the boxes' sizes.
fn arrows(skin: &SpriteSkin, scene: &MapScene<Piece>) -> Vec<Sprite> {
    let kit = Kit::new();
    let mut buf = blank();
    skin.paint(&kit.looks(), scene, AREA, &NoUnits, &mut buf);
    buf.items()
        .iter()
        .filter_map(|item| match item {
            Item::Sprite(s) if s.layer == Layer::Over && s.src.w.min(s.src.h) == 8 => Some(*s),
            _ => None,
        })
        .collect()
}

#[test]
fn each_side_has_its_box_in_from_the_views_edge_on_its_middle_tile() {
    let kit = Kit::new();
    // 24 px tiles, 2 px of foot.
    for zoom in [1, 2] {
        let skin = skin(&kit)
            .zoomed(zoom)
            .with_edge_marks(marks(&kit, EdgeShow::Steady));
        let grid = SpriteSkin::grid(&skin, &open(), AREA);
        let got = arrows(&skin, &open());
        let art = [
            (p(2, 1), Rect::new(15, 4, 8, 13)),
            (p(1, 2), Rect::new(5, 14, 13, 8)),
            (p(0, 1), Rect::new(1, 4, 8, 13)),
            (p(1, 0), Rect::new(5, 1, 13, 8)),
        ];
        assert_eq!(got.len(), 4);
        for ((tile, art), (sprite, source)) in art.into_iter().zip(got.iter().zip(BOXES)) {
            let at = grid.rect(tile).unwrap();
            assert_eq!(sprite.dest, grid.zoomed((at.x, at.y), art), "zoom {zoom}");
            assert_eq!(sprite.clip, sprite.dest);
            assert_eq!(sprite.src, src_rect(source));
            assert_eq!(sprite.opacity, 255);
        }
    }
}

#[test]
fn an_arrow_never_covers_the_tiles_foot() {
    let kit = Kit::new();
    let glyph = crate::grid::glyph::GlyphSkin {
        foot_px: 6,
        ..GLYPH
    };
    let mut terrain = tiles(kit.tiles_image());
    // A tile too short for the side arrows.
    terrain.tile_px = (16, 16);
    for zoom in [1, 2] {
        let skin = SpriteSkin::new(Some(terrain.clone()), glyph, SPRITE_WALK)
            .zoomed(zoom)
            .with_edge_marks(marks(&kit, EdgeShow::Steady));
        let scene = open();
        let grid = SpriteSkin::grid(&skin, &scene, AREA);
        let got = arrows(&skin, &scene);
        assert_eq!(got.len(), 4);
        for (sprite, (_, tile)) in got.iter().zip(scene.edge_tiles()) {
            let at = grid.rect(tile).unwrap();
            let foot = PxRect::new(at.x, at.y + at.h - 6 * zoom, at.w, 6 * zoom);
            assert_eq!(
                sprite.clip.intersect(&foot),
                None,
                "zoom {zoom}: {sprite:?}"
            );
        }
    }
}

#[test]
fn the_arrows_show_as_strongly_as_the_clock_says_and_only_where_the_map_goes_on() {
    let kit = Kit::new();
    let show = EdgeShow::Fade {
        period_ms: 1000,
        faintest: 0.2,
    };
    let skin = skin(&kit).with_edge_marks(marks(&kit, show));
    let mut scene = open();
    scene.clock_ms = 500;
    assert!(arrows(&skin, &scene).iter().all(|s| s.opacity == 51));
    scene.more = MapEdges::NONE;
    assert_eq!(arrows(&skin, &scene), []);
    let blink = EdgeShow::Blink { period_ms: 1000 };
    let skin = skin.with_edge_marks(marks(&kit, blink));
    let mut scene = open();
    scene.clock_ms = 500;
    assert_eq!(arrows(&skin, &scene), []);
    // No marks given: none.
    assert_eq!(arrows(&sprite(Some(tiles(kit.tiles_image()))), &open()), []);
}

#[test]
fn on_the_glyph_ground_the_glyph_skins_arrows_show() {
    let kit = Kit::new();
    let arrows = EdgeArrows::new(['>', 'v', '<', '^'], "cursor", EdgeShow::Steady);
    let glyph = GLYPH.with_style(GlyphStyle::PLAIN.with_edges(arrows));
    let skin =
        SpriteSkin::new(None, glyph, SPRITE_WALK).with_edge_marks(marks(&kit, EdgeShow::Steady));
    let mut scene = open();
    let mut buf = blank();
    let area = Rect::new(0, 0, 6, 3);
    skin.paint(&kit.looks(), &scene, area, &NoUnits, &mut buf);
    let glyph = |x, y| buf.get(x, y).map(|c| c.glyph);
    assert_eq!(
        [glyph(5, 1), glyph(2, 2), glyph(0, 1), glyph(2, 0)],
        [Some('>'), Some('v'), Some('<'), Some('^')]
    );
    assert_eq!(buf.items(), []);
    // A map that fits: the plain ground, as without the option.
    scene.more = MapEdges::NONE;
    let mut fits = blank();
    skin.paint(&kit.looks(), &scene, area, &NoUnits, &mut fits);
    let mut plain = blank();
    sheets().paint(&kit.looks(), &scene, area, &NoUnits, &mut plain);
    assert_eq!(fits, plain);
}

proptest! {
    /// Whatever the scene, the area and the zoom, the arrows change no cell
    /// and add nothing outside the area's pixels.
    #[test]
    fn the_arrows_stay_in_the_area(
        scene in any_scene(),
        area in any_area(),
        zoom in 1..=2i32,
    ) {
        let kit = Kit::new();
        let skin = skin(&kit)
            .zoomed(zoom)
            .with_edge_marks(marks(&kit, EdgeShow::Steady));
        let mut buf = blank();
        skin.paint(&kit.looks(), &scene, area, &NoUnits, &mut buf);
        let px = crate::grid::layout::px_rect(area);
        for y in 0..32 {
            for x in 0..100 {
                prop_assert_eq!(buf.get(x, y), Some(&fill()));
            }
        }
        for item in buf.items() {
            let seen = item.visible();
            prop_assert_eq!(seen.intersect(&px), Some(seen), "{:?} in {:?}", item, area);
        }
    }
}
