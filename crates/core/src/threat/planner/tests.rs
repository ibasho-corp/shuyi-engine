//! Tests of the planner and the areas: each rule that settles a tile, the
//! searches they save, and the planner against the slow answer, which
//! searches every piece again for every tile.

use alloc::vec;
use core::cell::RefCell;

use proptest::prelude::*;
use proptest::test_runner::RngSeed;

use super::*;
use crate::path::{Corners, Diagonals, reachable_with_stops_on};

const FOUR: Option<Topology> = Some(Topology::Square4);
const EIGHT: Option<Topology> = Some(Topology::Square8(Diagonals::KING));

fn p(x: i32, y: i32) -> Pos {
    Pos::new(x, y)
}

/// A piece of the tests' game; its id is its place in the list.
#[derive(Debug, Clone)]
struct Piece {
    at: Pos,
    /// The side it is on: it closes its tile to the other's pieces, and
    /// only holds it for its own.
    side: u8,
    budget: u32,
    ranges: Vec<(u32, u32)>,
    fixed: bool,
    /// Where it ends the moves of the other side's pieces.
    zone: Option<Topology>,
}

impl Piece {
    /// A piece of side 1 that walks `budget` tiles and strikes the next one.
    fn foe(at: Pos, budget: u32) -> Self {
        Self {
            at,
            side: 1,
            budget,
            ranges: vec![(1, 1)],
            fixed: false,
            zone: None,
        }
    }

    /// The piece the tests ask about: side 0, and never searched.
    fn hero(at: Pos) -> Self {
        Self {
            side: 0,
            ..Self::foe(at, 0)
        }
    }

    fn ranges(self, ranges: &Ranges) -> Self {
        Self {
            ranges: ranges.to_vec(),
            ..self
        }
    }

    fn zone(self, zone: Option<Topology>) -> Self {
        Self { zone, ..self }
    }
}

/// A board, its pieces and the pieces searched so far, in order.
#[derive(Debug)]
struct World {
    width: u16,
    height: u16,
    topology: Topology,
    /// What entering each tile costs, row by row; `None`: closed.
    costs: Vec<Option<u32>>,
    pieces: Vec<Piece>,
    searched: RefCell<Vec<usize>>,
}

impl World {
    /// A four-way board from rows of text: `#` is closed, `.` costs 1.
    /// Piece 0 is the target of the tests.
    fn new(rows: &[&str], pieces: Vec<Piece>) -> Self {
        let cells = rows.iter().flat_map(|row| row.bytes());
        Self {
            width: u16::try_from(rows[0].len()).unwrap(),
            height: u16::try_from(rows.len()).unwrap(),
            topology: Topology::Square4,
            costs: cells.map(|cell| (cell == b'.').then_some(1)).collect(),
            pieces,
            searched: RefCell::default(),
        }
    }

    fn cost(&self, tile: Pos) -> Option<u32> {
        let index = tile.y * i32::from(self.width) + tile.x;
        self.costs[usize::try_from(index).unwrap()]
    }

    fn on_board(&self, tile: Pos) -> bool {
        (0..i32::from(self.width)).contains(&tile.x)
            && (0..i32::from(self.height)).contains(&tile.y)
    }

    /// Every tile of the board, and a border of tiles off it.
    fn tiles(&self) -> impl Iterator<Item = Pos> + use<> {
        let (width, height) = (i32::from(self.width), i32::from(self.height));
        (-1..=height).flat_map(move |y| (-1..=width).map(move |x| p(x, y)))
    }

    /// The game's search, which counts itself.
    fn search(&self, piece: usize, standing: Standing<usize>) -> Moves {
        self.searched.borrow_mut().push(piece);
        let mover = &self.pieces[piece];
        if mover.fixed {
            return Moves::fixed(self.width, self.height, mover.at);
        }
        let others: Vec<(&Piece, Pos)> = self
            .pieces
            .iter()
            .enumerate()
            .filter(|&(id, _)| id != piece)
            .filter_map(|(id, other)| Some((other, standing.tile_of(id, other.at)?)))
            .collect();
        let foes = || others.iter().filter(|(other, _)| other.side != mover.side);
        let closed = |tile| foes().any(|&(_, at)| at == tile);
        let stops = |tile| {
            foes().any(|&(foe, at)| foe.zone.is_some_and(|z| next_to(at, z).any(|t| t == tile)))
        };
        let reach = reachable_with_stops_on(
            self.topology,
            self.width,
            self.height,
            mover.at,
            mover.budget,
            |tile| self.cost(tile).filter(|_| !closed(tile)),
            stops,
        );
        Moves::new(reach, |tile| others.iter().any(|&(_, at)| at == tile))
    }

    /// The pieces searched since the last call.
    fn take_searched(&self) -> Vec<usize> {
        self.searched.take()
    }

    fn ids(&self) -> core::ops::Range<usize> {
        0..self.pieces.len()
    }

    fn planner(&self) -> ThreatPlanner<usize> {
        let ranges = |id: usize| self.pieces[id].ranges.clone();
        let search = |id, standing| self.search(id, standing);
        ThreatPlanner::new(0, self.pieces[0].zone, self.ids(), ranges, search)
    }

    fn areas(&self) -> ThreatAreas<usize> {
        let ranges = |id: usize| self.pieces[id].ranges.clone();
        ThreatAreas::new(self.ids(), ranges, |id, standing| self.search(id, standing))
    }

    fn planner_with(&self, areas: &ThreatAreas<usize>) -> ThreatPlanner<usize> {
        let target = &self.pieces[0];
        let search = |id, standing| self.search(id, standing);
        ThreatPlanner::with_areas(areas, 0, target.at, target.zone, search)
    }

    /// What `planner` answers for the target on `at`, and which pieces it
    /// searched again for it.
    fn asked(&self, planner: &ThreatPlanner<usize>, at: Pos) -> (Vec<usize>, Vec<usize>) {
        self.take_searched();
        let threats = planner.threats_at(at, |id, standing| self.search(id, standing));
        (threats, self.take_searched())
    }

    /// The slow answer: every other piece searched with the target on `at`.
    fn slow(&self, at: Pos) -> Vec<usize> {
        self.ids()
            .skip(1)
            .filter(|&id| {
                let moves = self.search(id, Standing::with(0, at));
                strike_area(moves.stops(), &self.pieces[id].ranges).contains(at)
            })
            .collect()
    }
}

const YES: &[usize] = &[1];
const NO: &[usize] = &[];

/// Asserts what a fresh planner answers for the target on each tile, whether
/// it searched piece 1 again for it, and that the slow answer is the same.
#[track_caller]
fn check(world: &World, cases: &[(Pos, &[usize], &[usize])]) {
    let planner = world.planner();
    for &(at, threats, searched) in cases {
        let (got, again) = world.asked(&planner, at);
        assert_eq!(got, threats, "the threats at {at:?}");
        assert_eq!(again, searched, "searched again for {at:?}");
        assert_eq!(world.slow(at), threats, "the slow answer at {at:?}");
    }
}

// ------------------------------------------------------------ the settling

#[test]
fn a_corridor_is_settled_by_the_moves_kept() {
    let world = World::new(
        &["......."],
        vec![Piece::hero(p(6, 0)), Piece::foe(p(0, 0), 3)],
    );
    check(
        &world,
        &[
            // The foe's own tile, which it can always stop on.
            (p(0, 0), YES, NO),
            // Struck from the tile before, whose path is clear.
            (p(1, 0), YES, NO),
            (p(3, 0), YES, NO),
            // Out of the walk and in range of its end.
            (p(4, 0), YES, NO),
            // Outside the area.
            (p(5, 0), NO, NO),
            (p(0, 1), NO, NO),
        ],
    );
}

#[test]
fn a_target_in_the_way_is_searched_again() {
    // The foe strikes at exactly 2: on (1, 0) the target is struck only from
    // (3, 0), and is in the way there.
    let foe = Piece::foe(p(0, 0), 3).ranges(&[(2, 2)]);
    let corridor = World::new(&["......."], vec![Piece::hero(p(6, 0)), foe]);
    check(&corridor, &[(p(1, 0), NO, YES), (p(2, 0), YES, NO)]);

    // At exactly 3 it is struck from (3, 1). The path kept goes along the
    // top, through the target; the search finds the one along the bottom.
    let foe = Piece::foe(p(0, 0), 4).ranges(&[(3, 3)]);
    let two_rows = World::new(&[".....", "....."], vec![Piece::hero(p(4, 1)), foe]);
    check(&two_rows, &[(p(1, 0), YES, YES)]);
}

#[test]
fn a_target_that_stops_pieces_next_to_it_ends_a_path_past_it() {
    // The target stands in a nook under the corridor, struck at 3 from
    // (4, 0) alone, a path that goes on from (2, 0), right above it.
    let foe = Piece::foe(p(1, 0), 3).ranges(&[(3, 3)]);
    let world = |zone| {
        let hero = Piece::hero(p(2, 1)).zone(zone);
        World::new(&["#....", "##.##"], vec![hero, foe.clone()])
    };
    check(&world(None), &[(p(2, 1), YES, NO)]);
    check(&world(FOUR), &[(p(2, 1), NO, YES)]);
    check(&world(EIGHT), &[(p(2, 1), NO, YES)]);
}

#[test]
fn a_stopped_piece_strikes_from_the_tile_it_is_stopped_on() {
    // The foe walks the top to (0, 0) and strikes the target under it. Four
    // ways, only that last tile is next to the target; eight ways, (1, 0)
    // is too, and ends the move a tile early.
    let foe = Piece::foe(p(2, 0), 2);
    let world = |zone| {
        let hero = Piece::hero(p(0, 1)).zone(zone);
        World::new(&["...", ".##"], vec![hero, foe.clone()])
    };
    check(&world(FOUR), &[(p(0, 1), YES, NO)]);
    check(&world(EIGHT), &[(p(0, 1), NO, YES)]);
}

#[test]
fn a_piece_may_leave_the_tile_it_starts_on_in_a_zone() {
    // It starts next to the target's tile and strikes at 2 only, so it
    // steps back to strike.
    let foe = Piece::foe(p(2, 0), 1).ranges(&[(2, 2)]);
    let world = World::new(&["....."], vec![Piece::hero(p(4, 0)).zone(FOUR), foe]);
    check(&world, &[(p(3, 0), YES, NO)]);
}

#[test]
fn a_target_closes_the_corner_of_a_diagonal() {
    // The foe strikes (1, 1) at 2 from (1, 3), down the diagonal from
    // (0, 1) to (1, 2). It needs one open corner: (0, 2) is a wall, and the
    // other is the target's tile, which no path enters.
    let foe = Piece::foe(p(0, 1), 2).ranges(&[(2, 2)]);
    let rows = ["###", "..#", "#.#", "#.#"];
    let mut world = World::new(&rows, vec![Piece::hero(p(1, 1)), foe]);
    world.topology = Topology::Square8(Diagonals::KING.with_corners(Corners::OneOpen));
    check(&world, &[(p(1, 1), NO, YES)]);
}

#[test]
fn a_piece_that_never_moves_strikes_from_its_tile_and_is_never_searched_again() {
    let post = Piece {
        fixed: true,
        ..Piece::foe(p(2, 0), 6).ranges(&[(1, 2)])
    };
    let world = World::new(&["......."], vec![Piece::hero(p(6, 0)), post]);
    check(
        &world,
        &[
            (p(0, 0), YES, NO),
            (p(3, 0), YES, NO),
            (p(4, 0), YES, NO),
            (p(5, 0), NO, NO),
        ],
    );
    // Lent whole, even next to the target.
    let mut world = world;
    world.pieces[0].at = p(3, 0);
    let areas = world.areas();
    assert_eq!(areas.threats_to(0, p(3, 0)), YES);
    world.take_searched();
    let planner = world.planner_with(&areas);
    assert_eq!(world.take_searched(), NO);
    assert_eq!(world.asked(&planner, p(4, 0)), (YES.to_vec(), NO.to_vec()));
}

#[test]
fn a_piece_without_a_range_strikes_nothing() {
    let foe = Piece::foe(p(0, 0), 3).ranges(&[]);
    let world = World::new(&["....."], vec![Piece::hero(p(4, 0)), foe]);
    check(&world, &[(p(0, 0), NO, NO), (p(1, 0), NO, NO)]);
}

// ------------------------------------------------------- moves and standing

#[test]
fn moves_stop_on_every_free_tile_and_on_their_own() {
    let reach = crate::path::reachable(5, 1, p(1, 0), 2, |_| Some(1));
    let moves = Moves::new(reach, |tile| tile.x == 1 || tile.x == 2);
    assert_eq!(
        moves.stops().iter().collect::<Vec<_>>(),
        [p(0, 0), p(1, 0), p(3, 0)]
    );
    let fixed = Moves::fixed(5, 1, p(4, 0));
    assert_eq!(fixed.stops().iter().collect::<Vec<_>>(), [p(4, 0)]);
    assert_eq!((fixed.stops().width(), fixed.stops().height()), (5, 1));
}

#[test]
fn the_planner_names_its_target_and_leaves_it_out() {
    let world = World::new(
        &["...."],
        vec![Piece::hero(p(0, 0)), Piece::foe(p(3, 0), 1)],
    );
    let planner = world.planner();
    assert_eq!(planner.target(), 0);
    // Piece 0 was given among the pieces, and never searched.
    assert_eq!(world.take_searched(), YES);
}

// ---------------------------------------------------------------- the areas

/// The pieces searched to make a planner from the areas of a corridor of 9
/// tiles, the target on (8, 0) and a foe that walks `budget` from (0, 0).
fn lent(budget: u32, zone: Option<Topology>) -> Vec<usize> {
    let hero = Piece::hero(p(8, 0)).zone(zone);
    let world = World::new(&["........."], vec![hero, Piece::foe(p(0, 0), budget)]);
    let areas = world.areas();
    assert_eq!(world.take_searched(), [0, 1], "each piece once");
    let planner = world.planner_with(&areas);
    let searched = world.take_searched();
    assert_eq!(planner, world.planner(), "lent or searched, it is the same");
    searched
}

#[test]
fn areas_lend_the_moves_that_never_come_next_to_the_target() {
    assert_eq!(lent(6, None), NO);
    assert_eq!(lent(7, None), YES);
    // Stopping them next to it changes no more moves than that.
    assert_eq!(lent(6, FOUR), NO);
    assert_eq!(lent(7, FOUR), YES);
}

#[test]
fn areas_lend_no_moves_a_diagonal_away_on_an_eight_way_board() {
    // The foe comes to (1, 1), a diagonal from the target's tile.
    let pieces = vec![Piece::hero(p(2, 0)), Piece::foe(p(0, 1), 1)];
    let mut world = World::new(&["###", "..#"], pieces);
    for (topology, searched) in [(FOUR, NO), (EIGHT, YES)] {
        world.topology = topology.unwrap();
        let areas = world.areas();
        world.take_searched();
        world.planner_with(&areas);
        assert_eq!(world.take_searched(), searched, "{topology:?}");
    }
}

#[test]
fn areas_lend_no_moves_ended_in_the_targets_zone() {
    // The foe walks four ways to (1, 1), no step of its own from (2, 0),
    // and is stopped there by a zone of eight.
    let rows = ["##.", "..#", "#.."];
    let make = |zone| {
        let hero = Piece::hero(p(2, 0)).zone(zone);
        World::new(&rows, vec![hero, Piece::foe(p(0, 1), 3)])
    };
    for (zone, searched) in [(None, NO), (FOUR, NO), (EIGHT, YES)] {
        let world = make(zone);
        let areas = world.areas();
        world.take_searched();
        let planner = world.planner_with(&areas);
        assert_eq!(world.take_searched(), searched, "{zone:?}");
        assert_eq!(planner, world.planner());
    }
}

#[test]
fn areas_name_who_strikes_a_piece_where_it_stands() {
    let pieces = vec![
        Piece::hero(p(4, 0)),
        Piece::foe(p(0, 0), 3),
        Piece::foe(p(8, 0), 1),
        Piece::foe(p(6, 0), 1),
    ];
    let world = World::new(&["........."], pieces);
    let areas = world.areas();
    // Its own area holds its tile, and isn't a threat to it.
    assert_eq!(areas.threats_to(0, p(4, 0)), [1, 3]);
    assert_eq!(areas.threats_to(1, p(0, 0)), NO);
}

#[test]
fn the_union_is_every_area_and_searches_nothing() {
    let pieces = vec![Piece::foe(p(0, 0), 1), Piece::foe(p(8, 0), 0)];
    let world = World::new(&["........."], pieces);
    let areas = world.areas();
    world.take_searched();
    let union = areas.union();
    assert_eq!(
        union.iter().map(|tile| tile.x).collect::<Vec<_>>(),
        [0, 1, 2, 7, 8]
    );
    assert_eq!(world.take_searched(), NO);

    let none = ThreatAreas::<u8>::new([], |_| unreachable!(), |_, _| unreachable!());
    assert_eq!(none.union(), TileSet::new(0, 0));
}

// ------------------------------------------------------------- the searches

#[test]
fn a_cursor_over_every_tile_makes_at_most_a_fifth_of_the_searches() {
    // 20 × 20 tiles, the target and 30 other pieces, no two on one tile.
    let tile = |n: i32| p((n * 7) % 20, (n * 13 + n / 20) % 20);
    let mut pieces = vec![Piece::hero(tile(0)).zone(FOUR)];
    for n in 1..=30 {
        let foe = Piece::foe(tile(n), 4 + u32::try_from(n % 3).unwrap());
        pieces.push(foe.ranges(if n % 4 == 0 { &[(2, 3)] } else { &[(1, 1)] }));
    }
    let world = World::new(&["...................."; 20], pieces);

    let planner = world.planner();
    let mut searches = world.take_searched().len();
    assert_eq!(searches, 30);
    let mut slow_searches = 0;
    for at in world.tiles().filter(|&at| world.on_board(at)) {
        let (threats, again) = world.asked(&planner, at);
        searches += again.len();
        assert_eq!(threats, world.slow(at), "{at:?}");
        slow_searches += world.take_searched().len();
    }
    assert_eq!(slow_searches, 400 * 30);
    assert!(
        searches * 5 <= slow_searches,
        "{searches} searches against {slow_searches}"
    );
}

// ------------------------------------------------------------- the property

fn arb_zone() -> impl Strategy<Value = Option<Topology>> {
    prop_oneof![3 => Just(None), 2 => Just(FOUR), 1 => Just(EIGHT)]
}

fn arb_topology() -> impl Strategy<Value = Topology> {
    let corners = prop_oneof![
        Just(Corners::BothOpen),
        Just(Corners::OneOpen),
        Just(Corners::Always)
    ];
    prop_oneof![
        2 => Just(Topology::Square4),
        1 => corners.prop_map(|corners| Topology::Square8(Diagonals::KING.with_corners(corners))),
    ]
}

fn arb_piece(width: i32, height: i32) -> impl Strategy<Value = Piece> {
    (
        (0..width, 0..height),
        prop::bool::weighted(0.8),
        0u32..7,
        prop::collection::vec((0u32..4, 0u32..4), 0..=2),
        prop::bool::weighted(0.1),
        arb_zone(),
    )
        .prop_map(|((x, y), foe, budget, ranges, fixed, zone)| Piece {
            at: p(x, y),
            side: u8::from(foe),
            budget,
            ranges,
            fixed,
            zone,
        })
}

/// A board of up to 7 × 7 with walls and rough ground, and up to 6 pieces of
/// two sides on it, some on one tile. Piece 0 is the target, of side 0.
fn arb_world() -> impl Strategy<Value = World> {
    (1u16..=7, 1u16..=7).prop_flat_map(|(width, height)| {
        let cell = prop_oneof![5 => Just(Some(1)), 1 => Just(Some(2)), 1 => Just(Some(0)), 2 => Just(None)];
        let cells = usize::from(width) * usize::from(height);
        (
            arb_topology(),
            prop::collection::vec(cell, cells),
            prop::collection::vec(arb_piece(i32::from(width), i32::from(height)), 1..=6),
        )
            .prop_map(move |(topology, costs, mut pieces)| {
                pieces[0].side = 0;
                World {
                    width,
                    height,
                    topology,
                    costs,
                    pieces,
                    searched: RefCell::default(),
                }
            })
    })
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 1000,
        rng_seed: RngSeed::Fixed(2152),
        ..ProptestConfig::default()
    })]

    /// The planner, searched anew or from the areas, answers what searching
    /// every piece again does, on every tile and off the board.
    #[test]
    fn the_planner_agrees_with_the_slow_answer(world in arb_world()) {
        let planner = world.planner();
        let areas = world.areas();
        let from_areas = world.planner_with(&areas);
        prop_assert_eq!(&from_areas, &planner);
        for at in world.tiles() {
            let slow = world.slow(at);
            prop_assert_eq!(&world.asked(&planner, at).0, &slow, "{:?}", at);
        }
        let home = world.pieces[0].at;
        prop_assert_eq!(areas.threats_to(0, home), world.slow(home));
    }

    /// The union is each piece's area put together, with no search but the
    /// one a piece that made the areas.
    #[test]
    fn the_union_is_each_area_put_together(world in arb_world()) {
        let areas = world.areas();
        let union = areas.union();
        prop_assert_eq!(world.take_searched(), world.ids().collect::<Vec<_>>());
        let mut together = TileSet::new(world.width, world.height);
        for id in world.ids() {
            let moves = world.search(id, Standing::in_place());
            together.union_with(&strike_area(moves.stops(), &world.pieces[id].ranges));
        }
        prop_assert_eq!(union, together);
    }
}
