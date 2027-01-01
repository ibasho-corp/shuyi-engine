use insta::assert_snapshot;
use proptest::prelude::*;
use shuyi_core::{Dir, Pos};

use super::*;
use crate::frame::color::Rgb;
use crate::grid::glyph::{GlyphSkin, GlyphStyle, RangeLook};
use crate::grid::scene::{CursorStyle, CursorView, Ends, MapEdges, RangesShown};
use crate::grid::skin::{GridSkin, NoUnits};
use crate::grid::testing::{any_area, any_scene};
use crate::prelude::*;
use crate::toy::grid::{GLYPH, GRASS, Kit, Letters, MOVE, Piece, WATER};

const ATTACK: RangeName = RangeName("attack");
const PX: i32 = 2;
const ARROWS: EdgeArrows = EdgeArrows::new(['>', 'v', '<', '^'], "cursor", EdgeShow::Steady);
const OUTLINE: RangeOutline = RangeOutline::new(&[MOVE, ATTACK], PX);
/// Both marks, and ranges that don't tint: only the lines show them.
const MARKED: GlyphSkin = GLYPH.with_style(
    GlyphStyle::PLAIN
        .with_edges(ARROWS)
        .with_outline(OUTLINE)
        .with_range(RangeLook::Fill {
            glyphs: "text",
            skip: &[MOVE, ATTACK],
        }),
);

fn p(x: i32, y: i32) -> Pos {
    Pos::new(x, y)
}

fn grass(w: i32, h: i32) -> MapScene<Piece> {
    let mut scene = MapScene::new(p(0, 0), (w, h));
    for tile in &mut scene.tiles {
        tile.terrain = Some(GRASS);
    }
    scene
}

fn blank() -> GlyphBuffer {
    let fill = Cell::new('x', Rgb::new(1, 2, 3), Rgb::new(4, 5, 6));
    GlyphBuffer::new(100, 32, fill)
}

fn paint(skin: &GlyphSkin, scene: &MapScene<Piece>) -> GlyphBuffer {
    let kit = Kit::new();
    let mut buf = blank();
    let area = Rect::new(0, 0, scene.size.0 * 2, scene.size.1);
    skin.paint(&kit.looks(), scene, area, &NoUnits, &mut buf);
    buf
}

/// The cells painted with an arrow, with their glyphs.
fn arrows(buf: &GlyphBuffer) -> Vec<(i32, i32, char)> {
    let mut out = Vec::new();
    for y in 0..32 {
        for x in 0..100 {
            if let Some(c) = buf.get(x, y)
                && ARROWS.glyphs.contains(&c.glyph)
            {
                out.push((x, y, c.glyph));
            }
        }
    }
    out
}

/// The sides of the 16 px tiles that have a line: `(x, y, side)` for each.
fn sides(buf: &GlyphBuffer) -> Vec<(i32, i32, Dir)> {
    let mut out: Vec<(i32, i32, Dir)> = buf
        .overlays()
        .iter()
        .map(|o| {
            let r = o.rect;
            let (x, y) = (r.x / 16, r.y / 16);
            let side = if r.h == PX && r.w == 16 {
                if r.y % 16 == 0 { Dir::Up } else { Dir::Down }
            } else {
                assert_eq!(r.w, PX, "{r:?}");
                if r.x % 16 == 0 { Dir::Left } else { Dir::Right }
            };
            (x, y, side)
        })
        .collect();
    out.sort_by_key(|&(x, y, d)| (y, x, d as u8));
    out
}

/// The lines a range of `tiles` should have in a `w × h` view.
fn expected(tiles: &[Pos], w: i32, h: i32) -> Vec<(i32, i32, Dir)> {
    let mut out = Vec::new();
    for &t in tiles {
        for dir in Dir::ALL {
            let (dx, dy) = dir.delta();
            let n = p(t.x + dx, t.y + dy);
            let seen = (0..w).contains(&n.x) && (0..h).contains(&n.y);
            if seen && !tiles.contains(&n) {
                out.push((t.x, t.y, dir));
            }
        }
    }
    out.sort_by_key(|&(x, y, d)| (y, x, d as u8));
    out
}

#[test]
fn edge_tiles_are_the_middle_tile_of_each_side_in_dir_order() {
    let all = Ends {
        before: true,
        after: true,
    };
    let tiles = |origin, size| {
        let mut scene = MapScene::<Piece>::new(origin, size);
        scene.more = MapEdges { x: all, y: all };
        scene.edge_tiles().collect::<Vec<_>>()
    };
    assert_eq!(
        tiles(p(3, 2), (17, 15)),
        [
            (Dir::Right, p(19, 9)),
            (Dir::Down, p(11, 16)),
            (Dir::Left, p(3, 9)),
            (Dir::Up, p(11, 2)),
        ]
    );
    // Two middle tiles: the first.
    assert_eq!(
        tiles(p(0, 0), (10, 4)),
        [
            (Dir::Right, p(9, 1)),
            (Dir::Down, p(4, 3)),
            (Dir::Left, p(0, 1)),
            (Dir::Up, p(4, 0)),
        ]
    );
    assert_eq!(tiles(p(0, 0), (0, 4)), []);
    assert_eq!(tiles(p(0, 0), (4, 0)), []);
}

#[test]
fn a_view_has_arrows_on_just_the_sides_the_map_goes_on_past() {
    let at = |origin: Pos, map: (i32, i32)| {
        let mut scene = grass(5, 3);
        scene.origin = origin;
        scene.more = MapEdges::of_view(origin, scene.size, map);
        arrows(&paint(&MARKED, &scene))
    };
    // A map one tile bigger on every side: an arrow on each.
    assert_eq!(
        at(p(1, 1), (7, 5)),
        [(4, 0, '^'), (0, 1, '<'), (9, 1, '>'), (4, 2, 'v')]
    );
    // The view in each corner of the map.
    assert_eq!(at(p(0, 0), (6, 4)), [(9, 1, '>'), (4, 2, 'v')]);
    assert_eq!(at(p(1, 0), (6, 4)), [(0, 1, '<'), (4, 2, 'v')]);
    assert_eq!(at(p(0, 1), (6, 4)), [(4, 0, '^'), (9, 1, '>')]);
    assert_eq!(at(p(1, 1), (6, 4)), [(4, 0, '^'), (0, 1, '<')]);
    // A map that fits, and one smaller than the view: none.
    assert_eq!(at(p(0, 0), (5, 3)), []);
    assert_eq!(at(p(-1, -1), (3, 1)), []);
    // Without the option, none.
    let mut scene = grass(5, 3);
    scene.more = MapEdges::of_view(p(0, 0), scene.size, (9, 9));
    assert_eq!(arrows(&paint(&GLYPH, &scene)), []);
}

#[test]
fn an_arrow_keeps_the_background_and_fades_toward_its_color() {
    let kit = Kit::new();
    let color = kit.palette.lookup("cursor").unwrap();
    let show = EdgeShow::Fade {
        period_ms: 1000,
        faintest: 0.5,
    };
    let skin = GLYPH.with_style(GlyphStyle::PLAIN.with_edges(EdgeArrows::new(
        ARROWS.glyphs,
        "cursor",
        show,
    )));
    let mut scene = grass(5, 3);
    scene.more = MapEdges::of_view(p(0, 0), scene.size, (9, 3));
    let under = paint(&GLYPH, &scene);
    let bg = under.get(9, 1).unwrap().bg;
    for (clock_ms, strength) in [(0, 1.0), (500, 0.5)] {
        scene.clock_ms = clock_ms;
        let cell = *paint(&skin, &scene).get(9, 1).unwrap();
        assert_eq!(cell, Cell::new('>', bg.lerp(color, strength), bg));
    }
    let off = GLYPH.with_style(GlyphStyle::PLAIN.with_edges(EdgeArrows::new(
        ARROWS.glyphs,
        "cursor",
        EdgeShow::Blink { period_ms: 1000 },
    )));
    scene.clock_ms = 500;
    assert_eq!(paint(&off, &scene), paint(&GLYPH, &scene));
}

#[test]
fn strength_by_the_clock() {
    assert_eq!(EdgeShow::Steady.strength(123), 1.0);
    let blink = EdgeShow::Blink { period_ms: 800 };
    assert_eq!(
        [0, 399, 400, 799, 800].map(|ms| blink.strength(ms)),
        [1.0, 1.0, 0.0, 0.0, 1.0]
    );
    let fade = EdgeShow::Fade {
        period_ms: 1000,
        faintest: 0.35,
    };
    for (ms, expect) in [
        (0, 1.0),
        (250, 0.675),
        (500, 0.35),
        (750, 0.675),
        (1000, 1.0),
    ] {
        assert!((fade.strength(ms) - expect).abs() < 1e-6, "{ms}");
    }
    // No period: steady.
    assert_eq!(EdgeShow::Blink { period_ms: 0 }.strength(7), 1.0);
    let still = EdgeShow::Fade {
        period_ms: 0,
        faintest: 0.0,
    };
    assert_eq!(still.strength(7), 1.0);
}

proptest! {
    /// A fade stays between its faintest (held within 0 to 1) and full.
    #[test]
    fn a_fade_stays_between_faintest_and_full(
        clock_ms in any::<u64>(),
        period_ms in any::<u16>(),
        faintest in any::<f32>(),
    ) {
        let low = if faintest >= 0.0 { faintest.min(1.0) } else { 0.0 };
        let got = EdgeShow::Fade { period_ms, faintest }.strength(clock_ms);
        prop_assert!((low..=1.0).contains(&got), "{got}");
    }

    /// Whatever the scene and the area, the glyph skin with both marks
    /// changes no cell outside the area and adds no item outside its pixels.
    #[test]
    fn the_marked_glyph_skin_paints_only_the_area(
        scene in any_scene(),
        area in any_area(),
    ) {
        let kit = Kit::new();
        let mut buf = blank();
        MARKED.paint(&kit.looks(), &scene, area, &Letters, &mut buf);
        let px = crate::grid::layout::px_rect(area);
        let untouched = blank();
        for y in 0..32 {
            for x in 0..100 {
                let inside = (area.x..area.x + area.w).contains(&x)
                    && (area.y..area.y + area.h).contains(&y);
                if !inside {
                    prop_assert_eq!(buf.get(x, y), untouched.get(x, y));
                }
            }
        }
        for item in buf.items() {
            let seen = item.visible();
            prop_assert_eq!(seen.intersect(&px), Some(seen), "{:?} in {:?}", item, area);
        }
    }
}

#[test]
fn an_outline_is_a_line_on_each_side_facing_outside_the_range() {
    let ring: Vec<Pos> = (1..4)
        .flat_map(|y| (1..4).map(move |x| p(x, y)))
        .filter(|&t| t != p(2, 2))
        .collect();
    for tiles in [
        // One tile.
        vec![p(2, 2)],
        // A range with a hole.
        ring,
        // Cut by the view's edge: no line there.
        vec![p(0, 0), p(0, 1), p(4, 4)],
    ] {
        let mut scene = grass(5, 5);
        scene.tint(tiles.iter().copied(), MOVE);
        assert_eq!(
            sides(&paint(&MARKED, &scene)),
            expected(&tiles, 5, 5),
            "{tiles:?}"
        );
    }
}

#[test]
fn an_outline_runs_along_the_maps_edge_where_the_view_goes_past_it() {
    // A 2 × 2 map centred in a 4 × 4 view: the tiles off the map are seen.
    let mut scene = MapScene::<Piece>::new(p(-1, -1), (4, 4));
    scene.tint([p(0, 0)], MOVE);
    assert_eq!(sides(&paint(&MARKED, &scene)), expected(&[p(1, 1)], 4, 4));
}

#[test]
fn ranges_that_touch_are_outlined_each_on_its_own_in_their_colors() {
    let kit = Kit::new();
    let mut scene = grass(4, 3);
    scene.tint([p(1, 1)], MOVE);
    scene.tint([p(2, 1)], ATTACK);
    let buf = paint(&MARKED, &scene);
    let color = |name| kit.palette.lookup(name).unwrap();
    for (name, x) in [("move", 1), ("attack", 2)] {
        let overlays = buf.overlays();
        let lines = overlays
            .iter()
            .filter(|o| o.color == color(name) && o.rect.x / 16 == x);
        assert_eq!(lines.count(), 4, "{name}");
    }
    assert!(buf.overlays().iter().all(|o| o.layer == Layer::Under));
    // No pixel is in two lines of one range.
    let overlays = buf.overlays();
    let move_lines: Vec<_> = overlays
        .iter()
        .filter(|o| o.color == color("move"))
        .collect();
    for (i, a) in move_lines.iter().enumerate() {
        for b in &move_lines[i + 1..] {
            assert_eq!(a.rect.intersect(&b.rect), None);
        }
    }
}

#[test]
fn a_tile_about_to_change_or_not_yet_reached_has_no_outline() {
    let mut scene = grass(5, 3);
    scene.tint([p(1, 1), p(2, 1)], MOVE);
    scene.tile_mut(p(1, 1)).unwrap().becomes = Some(WATER);
    let lines = sides(&paint(&MARKED, &scene));
    assert_eq!(lines.len(), 3, "{lines:?}");
    assert!(lines.iter().all(|&(x, ..)| x == 2));
    // A range that spreads: nothing at the moment it opens.
    let spreading = MARKED.with_range_show(RangeShow::TINT.spreading());
    scene.ranges_shown = Some(RangesShown::new(p(0, 0), 0));
    assert_eq!(sides(&paint(&spreading, &scene)), []);
    scene.clock_ms = 60_000;
    assert_eq!(sides(&paint(&spreading, &scene)), lines);
}

#[test]
fn a_spread_reaches_a_tile_by_its_place_on_the_map() {
    let mut scene = grass(5, 3);
    scene.origin = p(10, 20);
    // 33 and 34 tiles from where the range opened.
    scene.tint([p(12, 21), p(13, 21)], MOVE);
    scene.ranges_shown = Some(RangesShown::new(p(0, 0), 0));
    // The first has just begun to show, the second not.
    scene.clock_ms = 34 * crate::grid::ranges::SPREAD_STEP_MS;
    let spreading = MARKED.with_range_show(RangeShow::TINT.spreading());
    let lines = sides(&paint(&spreading, &scene));
    assert_eq!(lines.len(), 3, "{lines:?}");
    assert!(lines.iter().all(|&(x, y, _)| (x, y) == (2, 1)));
}

#[test]
fn a_line_is_no_thicker_than_half_a_tile_and_none_below_one_pixel() {
    let mut scene = grass(3, 3);
    scene.tint([p(1, 1)], MOVE);
    let with = |px| {
        let outline = RangeOutline::new(&[MOVE], px);
        let skin = MARKED.with_style(MARKED.style.with_outline(outline));
        paint(&skin, &scene).overlays().clone()
    };
    // Four lines round one tile, the upright ones between the flat ones.
    let lines: Vec<Rect> = with(2).iter().map(|o| o.rect).collect();
    assert_eq!(
        lines,
        [
            Rect::new(16, 16, 16, 2),
            Rect::new(16, 30, 16, 2),
            Rect::new(16, 18, 2, 12),
            Rect::new(30, 18, 2, 12),
        ]
    );
    assert_eq!(with(0), []);
    assert_eq!(with(-3), []);
    // Two flat lines of 8 cover the tile; the upright ones have no room.
    let rects: Vec<Rect> = with(100)
        .iter()
        .map(|o| o.rect)
        .filter(|r| r.h > 0)
        .collect();
    assert_eq!(rects, [Rect::new(16, 16, 16, 8), Rect::new(16, 24, 16, 8)]);
}

/// Arrows at all four sides, and the move range outlined around a hole,
/// beside an attack range, under the cursor.
#[test]
fn marked_snapshot() {
    let kit = Kit::new();
    let mut scene = grass(5, 3);
    scene.more = MapEdges::of_view(p(1, 1), scene.size, (20, 20));
    scene.tint([p(0, 0), p(1, 0), p(2, 0), p(0, 1), p(2, 1), p(1, 2)], MOVE);
    scene.tint([p(3, 1)], ATTACK);
    scene.cursor = Some(CursorView {
        pos: p(4, 1),
        brightness: 1.0,
        style: CursorStyle::Corners,
    });
    assert_snapshot!(paint(&MARKED, &scene).to_snapshot(&kit.palette));
}
