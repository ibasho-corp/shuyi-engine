//! Unit and property tests of the rooms, the regions and their repair.

use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use proptest::prelude::*;
use shuyi_core::grid::{Grid, Pos};
use shuyi_core::rng::{ScriptedRng, SimRng};

use super::{Cell, Room, RoomRules, Rooms, RulesError, corridor, rooms};
use crate::regions::{Repair, regions, repair};

/// A map drawn with `.` for open and `#` for solid.
fn drawn(rows: &[&str]) -> Grid<Cell> {
    let cells: Vec<Cell> = rows
        .iter()
        .flat_map(|row| row.chars())
        .map(|c| if c == '.' { Cell::Open } else { Cell::Solid })
        .collect();
    let width = rows.first().map_or(0, |r| r.len());
    let width = u16::try_from(width).unwrap_or(0);
    let height = u16::try_from(rows.len()).unwrap_or(0);
    Grid::from_cells(width, height, cells).unwrap_or_else(|| panic!("a ragged drawing"))
}

fn draw(grid: &Grid<Cell>) -> Vec<String> {
    grid.cells()
        .chunks(usize::from(grid.width()).max(1))
        .map(|row| {
            row.iter()
                .map(|c| if *c == Cell::Open { '.' } else { '#' })
                .collect()
        })
        .collect()
}

fn rules(min_leaf: u16, min_room: u16, max_room: u16, max_depth: u8) -> RoomRules {
    RoomRules {
        min_leaf,
        min_room,
        max_room,
        max_depth,
    }
}

fn open_count(grid: &Grid<Cell>) -> usize {
    grid.cells().iter().filter(|&&c| c == Cell::Open).count()
}

fn ring_is_solid(grid: &Grid<Cell>) -> bool {
    let (w, h) = (i32::from(grid.width()), i32::from(grid.height()));
    grid.positions()
        .filter(|p| p.x == 0 || p.y == 0 || p.x == w - 1 || p.y == h - 1)
        .all(|p| grid.get(p) == Some(&Cell::Solid))
}

/// Two 3 × 3 rooms: one vertical cut of a 12 × 5 map, and each draw in
/// its order.
#[test]
fn one_split_takes_its_draws_in_order() {
    let rules = rules(5, 2, 3, 1);
    // The cut leaves 5 + 0 tiles first. The first room: width 2 + 1,
    // height 2 + 0, x + 0, y + 0. The second: width 2 + 0, height 2 + 1,
    // x + 1, y + 0. The corridor: horizontal first.
    let mut rng = ScriptedRng::new(vec![]).with_below(vec![0, 1, 0, 0, 0, 0, 1, 1, 0, 0]);
    let made = rooms(12, 7, &rules, &mut rng);
    assert_eq!(
        made.rooms,
        vec![
            Room {
                origin: Pos::new(2, 2),
                width: 3,
                height: 2
            },
            Room {
                origin: Pos::new(8, 2),
                width: 2,
                height: 3
            },
        ]
    );
    assert_eq!(
        draw(&made.cells),
        [
            "############",
            "############",
            "##...###..##",
            "##........##",
            "########..##",
            "############",
            "############",
        ]
    );
}

/// A cut is made only while there is room for it: `2 * min_leaf` tiles,
/// and fewer than `max_depth` splits deep.
#[test]
fn a_leaf_is_cut_only_when_both_parts_fit_and_depth_allows() {
    let count = |width, rules: RoomRules| {
        rooms(
            width,
            7,
            &rules,
            &mut ScriptedRng::new(vec![]).with_below(vec![0; 32]),
        )
        .rooms
        .len()
    };
    // The inner side is `width - 2`.
    assert_eq!(count(11, rules(5, 2, 3, 1)), 1);
    assert_eq!(count(12, rules(5, 2, 3, 1)), 2);
    assert_eq!(count(12, rules(5, 2, 3, 0)), 1);
    // The second part is a split deeper too: its 17 tiles aren't cut again.
    assert_eq!(count(24, rules(5, 2, 3, 1)), 2);
}

/// A tall leaf takes a horizontal cut, a square one a vertical cut.
#[test]
fn the_longer_side_is_cut_and_a_square_vertically() {
    let zeros = || ScriptedRng::new(vec![]).with_below(vec![0; 32]);
    let tall = rooms(7, 12, &rules(5, 2, 3, 1), &mut zeros());
    assert_eq!(tall.rooms.len(), 2);
    assert_eq!(tall.rooms[0].origin.x, tall.rooms[1].origin.x);
    assert!(tall.rooms[0].origin.y < tall.rooms[1].origin.y);
    let square = rooms(12, 12, &rules(5, 2, 3, 1), &mut zeros());
    assert_eq!(square.rooms[0].origin.y, square.rooms[1].origin.y);
    assert!(square.rooms[0].origin.x < square.rooms[1].origin.x);
}

/// A leaf under `min_room + 2` on either side takes no draw and no room.
#[test]
fn a_leaf_too_small_gets_no_room_and_no_draws() {
    // Inner 5 x 3: a room of 2 needs 4 rows.
    let mut rng = ScriptedRng::new(vec![]).with_below(vec![1]);
    let made = rooms(7, 5, &rules(4, 2, 3, 0), &mut rng);
    assert_eq!(made.rooms, []);
    assert_eq!(open_count(&made.cells), 0);
    assert_eq!(shuyi_core::rng::RandomSource::roll_below(&mut rng, 2), 1);
    let fits = rooms(7, 6, &rules(4, 2, 3, 0), &mut SimRng::new(1));
    assert_eq!(fits.rooms.len(), 1);
    // Exactly `min_room + 2` across is enough.
    let narrow = rooms(6, 10, &rules(4, 2, 3, 0), &mut SimRng::new(1));
    assert_eq!(narrow.rooms.len(), 1);
}

/// The room is cut to its leaf less the margin.
#[test]
fn a_room_is_cut_to_its_leaf() {
    let made = rooms(
        8,
        7,
        &rules(10, 3, 9, 0),
        &mut ScriptedRng::new(vec![]).with_below(vec![6, 6, 0, 0]),
    );
    assert_eq!(
        made.rooms,
        vec![Room {
            origin: Pos::new(2, 2),
            width: 4,
            height: 3,
        }]
    );
}

#[test]
fn a_rooms_centre_rounds_down() {
    let room = Room {
        origin: Pos::new(2, 3),
        width: 5,
        height: 4,
    };
    assert_eq!(room.center(), Pos::new(4, 5));
}

#[test]
fn a_corridor_takes_either_leg_first() {
    let solid = drawn(&["####", "####", "####"]);
    let mut across = solid.clone();
    corridor(&mut across, Pos::new(0, 0), Pos::new(3, 2), true);
    assert_eq!(draw(&across), ["....", "###.", "###."]);
    let mut down = solid;
    corridor(&mut down, Pos::new(3, 2), Pos::new(0, 0), false);
    assert_eq!(draw(&down), ["....", "###.", "###."]);
}

#[test]
fn a_map_with_no_inner_tile_or_broken_rules_is_solid() {
    let zeros = || ScriptedRng::new(vec![]).with_below(vec![0; 8]);
    for (w, h) in [(0, 0), (2, 9), (9, 2)] {
        let made = rooms(w, h, &RoomRules::default(), &mut zeros());
        assert_eq!((made.cells.width(), made.cells.height()), (w, h));
        assert_eq!(open_count(&made.cells), 0);
    }
    let broken = rooms(20, 20, &rules(8, 0, 4, 5), &mut zeros());
    assert_eq!(broken.rooms, []);
    assert_eq!(open_count(&broken.cells), 0);
}

#[test]
fn each_rule_is_refused_past_its_bound_naming_its_field() {
    let field = |r: RoomRules| r.check().err().map(|e| RulesError::field(&e));
    assert_eq!(field(rules(8, 4, 10, 16)), None);
    assert_eq!(field(rules(8, 4, 10, 17)), Some("max_depth"));
    assert_eq!(field(rules(8, 1, 10, 5)), None);
    assert_eq!(field(rules(8, 0, 10, 5)), Some("min_room"));
    assert_eq!(field(rules(8, 4, 4, 5)), None);
    assert_eq!(field(rules(8, 5, 4, 5)), Some("min_room"));
    assert_eq!(field(rules(6, 4, 10, 5)), None);
    assert_eq!(field(rules(5, 4, 10, 5)), Some("min_leaf"));
    assert_eq!(
        field(rules(u16::MAX, u16::MAX, u16::MAX, 5)),
        Some("min_leaf")
    );
    let e = rules(5, 4, 10, 5).check().unwrap_err();
    assert_eq!(e.rule(), "must be at least min_room + 2");
    assert_eq!(e.to_string(), "min_leaf must be at least min_room + 2");
}

#[test]
fn rules_read_from_ron_with_defaults_and_refuse_bad_values() {
    let read = |text: &str| ron::from_str::<RoomRules>(text).map_err(|e| e.to_string());
    assert_eq!(read("()"), Ok(RoomRules::default()));
    assert_eq!(read("(min_leaf: 9, max_depth: 2)"), Ok(rules(9, 4, 10, 2)));
    for (text, field) in [
        ("(max_depth: 17)", "max_depth"),
        ("(min_room: 0)", "min_room"),
        ("(min_room: 11)", "min_room"),
        ("(min_leaf: 5)", "min_leaf"),
        ("(colour: 1)", "colour"),
    ] {
        let error = read(text).expect_err(text);
        assert!(error.contains(field), "{text}: {error}");
    }
    let rules = rules(9, 3, 7, 4);
    let text = ron::to_string(&rules).unwrap_or_default();
    assert_eq!(read(&text), Ok(rules));
}

/// Two islands, the larger on the right.
const ISLANDS: [&str; 4] = ["..##....", "..##....", "####....", "########"];

#[test]
fn regions_come_in_the_order_of_their_first_tiles() {
    let found = regions(&drawn(&ISLANDS));
    let sizes: Vec<usize> = found.iter().map(shuyi_core::grid::TileSet::len).collect();
    assert_eq!(sizes, [4, 12]);
    assert_eq!(found[1].iter().next(), Some(Pos::new(4, 0)));
    // A diagonal doesn't join.
    assert_eq!(regions(&drawn(&[".#", "#."])).len(), 2);
    assert_eq!(regions(&drawn(&["##"])), []);
}

#[test]
fn keep_largest_fills_the_others_and_the_first_wins_a_tie() {
    let mut map = drawn(&ISLANDS);
    repair(&mut map, Repair::KeepLargest);
    assert_eq!(draw(&map), ["####....", "####....", "####....", "########"]);
    let mut tied = drawn(&["..#.."]);
    repair(&mut tied, Repair::KeepLargest);
    assert_eq!(draw(&tied), ["..###"]);
}

#[test]
fn connect_digs_from_each_first_tile_to_the_nearest_of_the_largest() {
    let mut map = drawn(&ISLANDS);
    repair(&mut map, Repair::Connect);
    // From (0, 0) to (4, 0), the largest region's nearest tile.
    assert_eq!(draw(&map), ["........", "..##....", "####....", "########"]);
    // Two tiles as near: the first row-major is taken, (2, 0), though
    // (0, 2) is as far, and the corridor goes across first.
    let mut tied = drawn(&[".#..", "####", ".###", ".###", ".###"]);
    repair(&mut tied, Repair::Connect);
    assert_eq!(regions(&tied).len(), 1);
    assert_eq!(draw(&tied)[0], "....");
}

#[test]
fn repairing_a_map_with_no_open_tile_changes_nothing() {
    let mut map = drawn(&["##", "##"]);
    repair(&mut map, Repair::Connect);
    repair(&mut map, Repair::KeepLargest);
    assert_eq!(draw(&map), ["##", "##"]);
}

/// Rules that pass or fail `check`, small enough to fit some rooms.
fn any_rules() -> impl Strategy<Value = RoomRules> {
    (0u16..24, 0u16..12, 0u16..16, 0u8..20).prop_map(|(a, b, c, d)| rules(a, b, c, d))
}

/// A map of random cells.
fn any_map() -> impl Strategy<Value = Grid<Cell>> {
    (0u16..20, 0u16..20).prop_flat_map(|(w, h)| {
        let cell = prop_oneof![Just(Cell::Open), Just(Cell::Solid)];
        proptest::collection::vec(cell, usize::from(w) * usize::from(h)).prop_map(move |cells| {
            Grid::from_cells(w, h, cells).unwrap_or_else(|| panic!("the count is w * h"))
        })
    })
}

/// Whether two rooms, each grown by one tile, share a tile.
fn touch(a: &Room, b: &Room) -> bool {
    let span = |from: i32, len: u16| (from - 1, from + i32::from(len));
    let meets = |(a0, a1): (i32, i32), (b0, b1): (i32, i32)| a0 <= b1 && b0 <= a1;
    meets(span(a.origin.x, a.width), span(b.origin.x, b.width))
        && meets(span(a.origin.y, a.height), span(b.origin.y, b.height))
}

fn check_rooms(made: &Rooms) -> Result<(), TestCaseError> {
    prop_assert!(ring_is_solid(&made.cells));
    prop_assert!(regions(&made.cells).len() <= 1);
    for (i, a) in made.rooms.iter().enumerate() {
        for b in made.rooms.iter().skip(i + 1) {
            prop_assert!(!touch(a, b), "{a:?} touches {b:?}");
        }
    }
    Ok(())
}

proptest! {
    #[test]
    fn rooms_never_panic_touch_or_leave_a_room_cut_off(
        width in 0u16..=64,
        height in 0u16..=64,
        rules in any_rules(),
        seed in any::<u64>(),
    ) {
        check_rooms(&rooms(width, height, &rules, &mut SimRng::new(seed)))?;
    }

    #[test]
    fn a_seed_gives_the_same_rooms(seed in any::<u64>()) {
        let make = || rooms(40, 30, &RoomRules::default(), &mut SimRng::new(seed));
        prop_assert_eq!(make(), make());
        check_rooms(&make())?;
    }

    #[test]
    fn either_repair_leaves_one_region_at_most(map in any_map()) {
        let found = regions(&map);
        let largest = found.iter().map(shuyi_core::grid::TileSet::len).max().unwrap_or(0);
        let mut joined = map.clone();
        repair(&mut joined, Repair::Connect);
        prop_assert!(regions(&joined).len() <= 1);
        // Connecting only opens tiles.
        for pos in map.positions() {
            prop_assert!(map.get(pos) == Some(&Cell::Solid) || joined.get(pos) == Some(&Cell::Open));
        }
        let mut kept = map.clone();
        repair(&mut kept, Repair::KeepLargest);
        let left = regions(&kept);
        prop_assert!(left.len() <= 1);
        prop_assert_eq!(open_count(&kept), largest);
        prop_assert!(left.iter().all(|r| found.contains(r)));
    }
}
