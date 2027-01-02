use proptest::prelude::*;
use shuyi_assets::image::{ImageId, ImageRect};

use super::*;
use crate::frame::glyph_buffer::Item;
use crate::grid::sprite::tests::{blank, fill, p};
use crate::toy::grid::Kit;

const BLUE: Rgb = Rgb::new(40, 90, 220);
const WHITE: Rgb = Rgb::new(255, 250, 240);

fn image() -> ImageId {
    Kit::new().tiles_image()
}

/// A 16 × 20 piece on `tile`, outlined: 6 px into the tile above, standing
/// 2 px over its tile's foot ([`OPTIONS`]).
fn piece(tile: Pos) -> PieceLook {
    let rect = ImageRect {
        x: 0,
        y: 0,
        w: 16,
        h: 20,
    };
    let picture = Picture {
        image: image(),
        rect,
    };
    PieceLook::new(tile, picture).with_outline(Some(BLUE))
}

const OPTIONS: PieceOptions = PieceOptions::new().with_foot_px(2);

/// 3 × 2 tiles of 16 px, the tile (0, 0) at the pixel (16, 16).
fn grid() -> Grid {
    Grid::top_down(p(0, 0), (16, 16))
        .with_corner((16, 16))
        .with_tiles((3, 2))
}

fn at(pieces: &[PieceLook], index: usize) -> Placed {
    place(&grid(), pieces, index, OPTIONS).unwrap()
}

fn painted_with(pieces: &[PieceLook], options: PieceOptions) -> Vec<Sprite> {
    let mut buf = blank();
    paint(&grid(), pieces, &mut buf, options);
    buf.seal();
    buf.sprites()
}

fn painted(pieces: &[PieceLook]) -> Vec<Sprite> {
    painted_with(pieces, OPTIONS)
}

/// The sprites of `pieces` standing on the pixels `base`: one piece's.
fn standing_on(pieces: &[PieceLook], base: PxRect) -> Vec<Sprite> {
    let all = painted(pieces).into_iter();
    all.filter(|s| s.base == Some(base)).collect()
}

fn clips(sprites: &[Sprite]) -> Vec<PxRect> {
    sprites.iter().map(|s| s.clip).collect()
}

#[test]
fn a_picture_stands_centred_on_its_tiles_foot() {
    let tile = Rect::new(32, 48, 16, 16);
    assert_eq!(foot_dest((16, 24), tile, 0), Rect::new(32, 40, 16, 24));
    // Above a 2 px strip.
    assert_eq!(foot_dest((16, 20), tile, 2), Rect::new(32, 42, 16, 20));
    // Narrower: centred; wider: over both sides.
    assert_eq!(foot_dest((8, 16), tile, 2), Rect::new(36, 46, 8, 16));
    assert_eq!(foot_dest((24, 16), tile, 2), Rect::new(28, 46, 24, 16));
    assert_eq!(foot_dest((17, 16), tile, 2).x, 32);
}

#[test]
fn the_outline_is_the_picture_one_pixel_each_way() {
    assert_eq!(
        outline_dests(Rect::new(40, 46, 16, 20)),
        [
            Rect::new(40, 45, 16, 20),
            Rect::new(40, 47, 16, 20),
            Rect::new(39, 46, 16, 20),
            Rect::new(41, 46, 16, 20),
        ]
    );
}

#[test]
fn an_offset_is_whole_pixels_of_the_tile_a_tile_at_most() {
    assert_eq!(offset_px((0.0, 0.0), (16, 16)), (0, 0));
    assert_eq!(offset_px((-0.25, 1.0), (16, 16)), (-4, 16));
    assert_eq!(offset_px((0.5, -0.5), (24, 32)), (12, -16));
    // Rounded to the nearest pixel.
    assert_eq!(offset_px((0.03, 0.04), (16, 16)), (0, 1));
    assert_eq!(offset_px((-0.03, -0.04), (16, 16)), (0, -1));
    // Never more than a tile; not a number: none.
    assert_eq!(offset_px((2.0, -7.0), (16, 24)), (16, -24));
    assert_eq!(offset_px((f32::NAN, f32::INFINITY), (16, 16)), (0, 0));
    assert_eq!(offset_px((f32::NEG_INFINITY, 0.5), (16, 16)), (0, 8));
}

#[test]
fn a_piece_walks_toward_the_next_tile_its_offset_goes_to() {
    let to = |offset| toward(p(4, 4), offset);
    assert_eq!(to((0.0, 0.0)), p(4, 4));
    assert_eq!(to((0.25, 0.0)), p(5, 4));
    assert_eq!(to((-0.25, 0.0)), p(3, 4));
    assert_eq!(to((0.0, 0.75)), p(4, 5));
    assert_eq!(to((0.0, -0.75)), p(4, 3));
    // What isn't a number moves nothing, as in `offset_px`.
    assert_eq!(to((f32::NAN, f32::INFINITY)), p(4, 4));
    // At the ends of the positions it stays there.
    let end = p(i32::MAX, i32::MIN);
    assert_eq!(toward(end, (0.5, -0.5)), end);
}

#[test]
fn a_falling_piece_fades_its_outline_first_and_its_flash_with_it() {
    let solid = |fall: f32, flash: f32| {
        let look = piece(p(0, 0))
            .with_fall(fall)
            .with_flash(Some((WHITE, flash)));
        let o = opacities(&look);
        (o.picture, o.outline, o.flash)
    };
    assert_eq!(solid(0.0, 1.0), (255, 255, 255));
    assert_eq!(solid(0.25, 1.0), (191, 128, 191));
    assert_eq!(solid(0.5, 0.5), (128, 0, 64));
    assert_eq!(solid(0.75, 1.0), (64, 0, 64));
    assert_eq!(solid(1.0, 1.0), (0, 0, 0));
    // Past the ends, and not a number.
    assert_eq!(solid(-3.0, 9.0), (255, 255, 255));
    assert_eq!(solid(7.0, 1.0), (0, 0, 0));
    assert_eq!(solid(f32::NAN, f32::NAN), (255, 255, 0));
    assert_eq!(solid(f32::INFINITY, f32::INFINITY), (255, 255, 0));
    assert_eq!(opacities(&piece(p(0, 0))).flash, 0, "no flash given");
}

#[test]
fn place_a_piece_alone_has_the_whole_view() {
    let alone = at(&[piece(p(1, 1))], 0);
    assert_eq!(alone.tile, Rect::new(32, 32, 16, 16));
    assert_eq!((alone.row, alone.under), (1, false));
    assert_eq!(alone.open, [grid().bounds()]);
    // Off the view, or no such piece: nowhere.
    assert_eq!(place(&grid(), &[piece(p(3, 1))], 0, OPTIONS), None);
    assert_eq!(place(&grid(), &[piece(p(1, 1))], 1, OPTIONS), None);
    // Half a tile up: its feet still in its own row.
    let up = at(&[piece(p(1, 1)).with_offset((0.0, -0.5))], 0);
    assert_eq!((up.tile, up.row), (Rect::new(32, 24, 16, 16), 1));
    assert_eq!((up.open, up.under), (vec![grid().bounds()], false));
    // Down, past half way: in the row below.
    let down = at(&[piece(p(1, 0)).with_offset((0.0, 0.75))], 0);
    assert_eq!((down.tile, down.row), (Rect::new(32, 28, 16, 16), 1));
}

#[test]
fn place_a_piece_under_another_is_cut_at_its_rows_top() {
    let whole = Rect::new(32, 26, 16, 20);
    let alone = painted(&[piece(p(1, 1))]);
    assert_eq!((alone[4].dest, alone[4].clip), (whole, whole));
    assert_eq!(alone[0].clip, Rect::new(32, 25, 16, 20));
    let base = Rect::new(32, 32, 16, 16);
    // One beside it, or diagonally above, doesn't cut its picture.
    for other in [p(0, 1), p(2, 1), p(0, 0), p(2, 0)] {
        let pieces = [piece(p(1, 1)), piece(other)];
        assert!(!at(&pieces, 0).under, "{other:?}");
        let own = standing_on(&pieces, base);
        assert_eq!(own.last().unwrap().clip, whole, "{other:?}");
    }
    // One directly above: the picture and its outline end at the tile's
    // top edge (y = 32).
    let pieces = [piece(p(1, 1)), piece(p(1, 0))];
    assert!(at(&pieces, 0).under);
    assert_eq!(
        clips(&standing_on(&pieces, base)),
        [
            Rect::new(32, 32, 16, 13),
            Rect::new(32, 32, 16, 15),
            Rect::new(31, 32, 16, 14),
            Rect::new(33, 32, 16, 14),
            Rect::new(32, 32, 16, 14),
        ]
    );
}

#[test]
fn place_the_top_row_of_the_view_is_cut_by_the_view_alone() {
    // Its head is past the view's top edge (y = 16).
    let top = painted(&[piece(p(1, 0))]);
    assert_eq!(top[4].dest, Rect::new(32, 10, 16, 20));
    assert_eq!(top[4].clip, Rect::new(32, 16, 16, 14));
    // One just above the view still cuts it, which changes nothing seen.
    let pieces = [piece(p(1, 0)), piece(p(1, -1))];
    assert!(at(&pieces, 0).under);
    assert_eq!(at(&pieces, 0).open, [grid().bounds()]);
    assert_eq!(painted(&pieces), top);
}

#[test]
fn place_a_piece_half_out_of_the_view_ends_where_it_does() {
    // Right, off (2, 1): 56..72, and the view ends at x = 64.
    let right = [piece(p(2, 1)).with_offset((0.5, 0.0))];
    assert_eq!(at(&right, 0).open, [grid().bounds()]);
    assert_eq!(painted(&right)[4].clip, Rect::new(56, 26, 8, 20));
    // Left, off (0, 1): 8..24, and the view starts at x = 16.
    let left = [piece(p(0, 1)).with_offset((-0.5, 0.0))];
    assert_eq!(painted(&left)[4].clip, Rect::new(16, 26, 8, 20));
    // Under one above the column it leaves: cut there, and in the side
    // column with it; the other column is past the view.
    let under = [right[0], piece(p(2, 0))];
    let open = at(&under, 0).open;
    assert_eq!(open, [Rect::new(16, 32, 48, 16)]);
}

/// A piece walking along the row below another is never drawn inside that
/// one's tile, and all the rest of it is.
#[test]
fn place_a_piece_gliding_under_another_is_cut_only_where_it_is_under_it() {
    let above = Rect::new(32, 16, 16, 16);
    for sixteenths in 0u8..=32 {
        let (x, part) = (i32::from(sixteenths / 16), sixteenths % 16);
        let walker = piece(p(x, 1)).with_offset((f32::from(part) / 16.0, 0.0));
        let stand = Rect::new(16 + i32::from(sixteenths), 32, 16, 16);
        let own = standing_on(&[piece(p(1, 0)), walker], stand);
        assert!(own.len() >= 5, "{sixteenths}");
        for s in &own {
            assert_eq!(s.clip.intersect(&above), None, "{sixteenths}: {s:?}");
        }
        let dest = Rect::new(stand.x, 26, 16, 20);
        let picture = own.iter().filter(|s| s.paint == Paint::Image);
        let seen: i32 = picture.map(|s| s.clip.w * s.clip.h).sum();
        let hidden = dest.intersect(&above).map_or(0, |r| r.w * r.h);
        assert_eq!(seen, dest.w * dest.h - hidden, "{sixteenths}");
    }
    // Half under: two parts, the left whole, the right from its row's top.
    let half = piece(p(0, 1)).with_offset((0.5, 0.0));
    let pieces = [piece(p(1, 0)), half];
    let own = standing_on(&pieces, Rect::new(24, 32, 16, 16));
    assert_eq!(own.len(), 10);
    assert_eq!(
        clips(&own[8..]),
        [Rect::new(24, 26, 8, 20), Rect::new(32, 32, 8, 14)]
    );
    let parts = [Rect::new(16, 16, 16, 32), Rect::new(32, 32, 32, 16)];
    let placed = at(&pieces, 1);
    assert_eq!((placed.open.as_slice(), placed.under), (&parts[..], true));
    // Nobody above either column: one part, all of the view.
    let past = at(&[piece(p(2, 0)), piece(p(0, 1))], 1);
    assert_eq!((past.open, past.under), (vec![grid().bounds()], false));
    // Under two, one above each column: cut across both.
    let two = [piece(p(0, 0)), piece(p(1, 0)), half];
    let placed = at(&two, 2);
    assert_eq!(placed.open, [Rect::new(16, 32, 48, 16)]);
    // The same wherever the view starts on the map.
    let far_grid = Grid {
        origin: p(5, 3),
        ..grid()
    };
    let far = [piece(p(6, 3)), piece(p(5, 4)).with_offset((0.5, 0.0))];
    let placed = place(&far_grid, &far, 1, OPTIONS).unwrap();
    assert_eq!((placed.open.as_slice(), placed.row), (&parts[..], 4));
}

#[test]
fn place_an_outlines_edge_beside_a_piece_above_is_cut_with_it() {
    // Beside the column of the one above: only the 1-pixel edge of the
    // outline on its side is cut, so that outline has two parts.
    for (x, edge) in [(0, 32), (2, 47)] {
        let pieces = [piece(p(1, 0)), piece(p(x, 1))];
        let own = standing_on(&pieces, Rect::new(16 + 16 * x, 32, 16, 16));
        assert_eq!(own.len(), 6);
        let cut: Vec<PxRect> = clips(&own).into_iter().filter(|c| c.y == 32).collect();
        assert_eq!(cut, [Rect::new(edge, 32, 1, 14)]);
    }
}

#[test]
fn place_a_walkers_own_two_tiles_dont_cut_it() {
    // Up, onto the tile another stands on, and down off it: whole.
    let base = Rect::new(32, 24, 16, 16);
    let whole = Rect::new(32, 18, 16, 20);
    for walker in [
        piece(p(1, 1)).with_offset((0.0, -0.5)),
        piece(p(1, 0)).with_offset((0.0, 0.5)),
    ] {
        let pieces = [walker, piece(p(1, 0))];
        assert!(!at(&pieces, 0).under);
        let own = standing_on(&pieces, base);
        assert_eq!((own.len(), own[4].clip), (5, whole));
    }
    // One standing below a walker is cut from the moment it sets out for
    // the tile above until it has left it.
    let under = |walker: PieceLook| at(&[piece(p(1, 1)), walker], 0).under;
    assert!(!under(piece(p(0, 0))));
    assert!(under(piece(p(0, 0)).with_offset((0.5, 0.0))));
    assert!(under(piece(p(1, 0))));
    assert!(under(piece(p(1, 0)).with_offset((0.5, 0.0))));
    assert!(!under(piece(p(2, 0))));
}

#[test]
fn with_the_clip_off_every_piece_has_the_whole_view() {
    let options = OPTIONS.with_clip(false);
    let pieces = [
        piece(p(1, 0)),
        piece(p(1, 1)),
        piece(p(0, 1)).with_offset((0.5, 0.0)),
    ];
    for i in 0..3 {
        let placed = place(&grid(), &pieces, i, options).unwrap();
        assert_eq!(placed.open, [grid().bounds()], "{i}");
        assert_eq!(placed.under, i > 0, "{i}");
    }
    let drawn = painted_with(&pieces, options);
    assert_eq!(drawn.len(), 15);
    assert_eq!(drawn[9].clip, Rect::new(32, 26, 16, 20), "over the head");
}

/// Each piece whole before the next: outlines, picture, flash, with one
/// key and its tile as base.
#[test]
fn a_piece_is_its_outlines_its_picture_then_its_flash() {
    let flashing = piece(p(1, 1))
        .with_paint(Paint::Dimmed)
        .with_flash(Some((WHITE, 0.5)));
    let pieces = [flashing, piece(p(2, 1)).with_outline(None), flashing];
    let drawn = painted(&pieces);
    assert_eq!(drawn.len(), 6 + 1 + 6);
    let dest = Rect::new(32, 26, 16, 20);
    for own in [&drawn[..6], &drawn[7..]] {
        let dests: Vec<PxRect> = own[..4].iter().map(|s| s.dest).collect();
        assert_eq!(dests, outline_dests(dest));
        for s in &own[..4] {
            assert_eq!((s.paint, s.opacity), (Paint::Solid(BLUE), 255));
        }
        assert_eq!((own[4].dest, own[4].paint), (dest, Paint::Dimmed));
        assert_eq!((own[5].dest, own[5].paint), (dest, Paint::Solid(WHITE)));
        assert_eq!((own[4].opacity, own[5].opacity), (255, 128));
        for s in own {
            assert_eq!((s.image, s.src), (image(), Rect::new(0, 0, 16, 20)));
            assert_eq!(s.base, Some(Rect::new(32, 32, 16, 16)));
            assert_eq!(s.layer, Layer::Over);
            assert_eq!(s.sort, SortKey::UNITS.with_y(47));
        }
    }
}

#[test]
fn a_fall_that_isnt_a_number_paints_as_standing() {
    let standing = piece(p(1, 1));
    let odd = standing.with_fall(f32::NAN);
    assert_eq!(painted(&[odd]), painted(&[standing]));
    // Half fallen: no outline left; fallen: nothing.
    let falling = painted(&[standing.with_fall(0.5)]);
    assert_eq!((falling.len(), falling[0].opacity), (1, 128));
    assert_eq!(painted(&[standing.with_fall(1.0)]), [] as [Sprite; 0]);
}

/// The bases of `sprites`, each once, in the order drawn.
fn order(sprites: &[Sprite]) -> Vec<PxRect> {
    let mut bases: Vec<PxRect> = sprites.iter().filter_map(|s| s.base).collect();
    bases.dedup();
    bases
}

#[test]
fn pieces_go_by_the_row_of_their_feet_and_a_walker_last_in_its_row() {
    let back = piece(p(2, 0));
    let walker = piece(p(0, 1)).with_offset((0.5, 0.0));
    let front = piece(p(1, 1));
    let tile = |x, y| Rect::new(x, y, 16, 16);
    let drawn_in = [tile(48, 16), tile(32, 32), tile(24, 32)];
    for pieces in [
        [back, walker, front],
        [walker, front, back],
        [front, back, walker],
        [walker, back, front],
    ] {
        // By the units' band, and with no key at all.
        for band in [SortKey::UNITS, SortKey::DEFAULT] {
            let drawn = painted_with(&pieces, OPTIONS.with_band(band));
            assert_eq!(order(&drawn), drawn_in);
        }
    }
    let plain = painted_with(&[walker], OPTIONS.with_band(SortKey::DEFAULT));
    assert!(plain.iter().all(|s| s.sort.is_default()));
    let keyed = painted(&[walker]);
    let key = SortKey::UNITS.with_y(47).with_order(1);
    assert!(keyed.iter().all(|s| s.sort == key));
}

#[test]
fn a_prop_stands_in_front_of_the_row_behind_it_and_behind_the_row_in_front() {
    let prop = |row: i32| {
        // 32 px tall, its foot on the row's.
        let dest = Rect::new(32, 16 * row, 16, 32);
        Sprite::new(image(), Rect::new(0, 0, 16, 32), dest, Layer::Over)
            .with_sort(SortKey::UNITS)
            .sorted_by_foot()
    };
    for (row, tile, in_front) in [(1, p(1, 0), true), (0, p(1, 1), false)] {
        for prop_first in [true, false] {
            let mut buf = blank();
            if prop_first {
                buf.add_sprite(prop(row));
            }
            paint(&grid(), &[piece(tile)], &mut buf, OPTIONS);
            if !prop_first {
                buf.add_sprite(prop(row));
            }
            buf.seal();
            let drawn = buf.sprites();
            assert_eq!(drawn.len(), 6);
            let at = drawn.iter().position(|s| s.src.h == 32);
            let expected = if in_front { 5 } else { 0 };
            assert_eq!(at, Some(expected), "{row} {prop_first}");
        }
    }
}

#[test]
fn cells_over_a_pieces_tile_take_its_head_away() {
    let cells = Grid::top_down(p(0, 0), (16, 16)).with_tiles((3, 2));
    let mut buf = blank();
    paint(&cells, &[piece(p(1, 1))], &mut buf, PieceOptions::new());
    assert_eq!(buf.sprites().len(), 5);
    // Tile (1, 1) is 16..32 × 16..32: two cells of 8 × 16.
    buf.fill_rect(Rect::new(2, 1, 2, 1), fill());
    buf.seal();
    for item in buf.items() {
        if let Item::Sprite(s) = item {
            // Only an outline's column past the tile's sides may be left.
            let over = Rect::new(16, 0, 16, 32);
            assert_eq!(s.clip.intersect(&over), None, "{s:?}");
        }
    }
}

#[test]
fn a_zoomed_piece_is_that_many_times_the_size() {
    let twice = Grid::top_down(p(0, 0), (32, 32))
        .with_tiles((3, 3))
        .with_scale(2);
    let mut buf = blank();
    let pieces = [piece(p(1, 1)).with_offset((0.5, 0.0))];
    paint(&twice, &pieces, &mut buf, OPTIONS);
    let drawn = buf.sprites();
    assert_eq!(drawn[4].dest, Rect::new(48, 20, 32, 40));
    assert_eq!(drawn[0].dest, Rect::new(48, 18, 32, 40));
    assert_eq!(drawn[3].dest, Rect::new(50, 20, 32, 40));
}

#[test]
fn the_setters_and_the_default_say_what_they_set() {
    assert_eq!(PieceOptions::default(), PieceOptions::new());
    let plain = PieceOptions::new();
    assert!(plain.clip);
    assert_eq!((plain.band, plain.foot_px), (SortKey::UNITS, 0));
}

prop_compose! {
    fn any_look()(
        x in -2..7i32,
        y in -2..6i32,
        dx in prop_oneof![Just(0.0f32), -1.5..1.5f32, Just(f32::NAN)],
        dy in prop_oneof![Just(0.0f32), -1.5..1.5f32, Just(f32::INFINITY)],
    ) -> PieceLook {
        piece(p(x, y)).with_offset((dx, dy))
    }
}

proptest! {
    /// The parts a piece may be drawn in are inside the view, in order
    /// from the left, and share no pixel.
    #[test]
    fn open_parts_are_inside_the_view_and_dont_overlap(
        pieces in prop::collection::vec(any_look(), 1..12),
        corner in (-20..20i32, -20..20i32),
        tile in (1..30i32, 1..30i32),
        tiles in (1..6i32, 1..5i32),
        clip in any::<bool>(),
    ) {
        let grid = Grid::top_down(p(0, 0), tile).with_corner(corner).with_tiles(tiles);
        let view = grid.bounds();
        for i in 0..pieces.len() {
            let Some(placed) = place(&grid, &pieces, i, OPTIONS.with_clip(clip)) else {
                prop_assert!(grid.rect(pieces[i].tile).is_none());
                continue;
            };
            for part in &placed.open {
                prop_assert!(part.w > 0 && part.h > 0);
                prop_assert_eq!(part.intersect(&view), Some(*part));
            }
            for pair in placed.open.windows(2) {
                prop_assert!(pair[0].x + pair[0].w <= pair[1].x);
            }
        }
    }
}
