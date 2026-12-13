//! Tests of the A\*: [`search`] and [`find_path`] against [`reachable_on`].

use core::cell::RefCell;

use super::eight::{arb_topology, assert_no_cut_corner};
use super::*;

impl Costs {
    fn find(&self, from: Pos, to: Pos, options: PathOptions) -> Option<TilePath> {
        find_path(self.width, self.height, from, to, options, |q| self.cost(q))
    }
}

fn on(topology: Topology) -> PathOptions {
    PathOptions::default().with_topology(topology)
}

fn king() -> Topology {
    Topology::Square8(Diagonals::KING)
}

/// Checks `path` is steps of `topology` from `from` adding up to its cost,
/// cutting no corner under `BothOpen`.
fn check_steps(costs: &Costs, topology: Topology, from: Pos, path: &TilePath) {
    assert_eq!(path.tiles.first(), Some(&from));
    let mut total = 0u32;
    for pair in path.tiles.windows(2) {
        let weight = topology.step_weight(pair[0], pair[1], |q| costs.open(q));
        let weight = weight.unwrap_or_else(|| panic!("{pair:?} is no step"));
        total += weight * costs.cost(pair[1]).unwrap_or(0);
        assert_no_cut_corner(topology, costs, pair[0], pair[1]);
    }
    assert_eq!(total, path.cost);
}

// ------------------------------------------------------------------- search

#[test]
fn search_breaks_ties_by_the_nodes_order() {
    // Two equally cheap ways from 0 to 3: through 1 or through 2.
    let neighbours = |n: u8, _: u32| -> Vec<(u8, u32)> {
        match n {
            0 => vec![(2, 1), (1, 1)],
            1 | 2 => vec![(3, 1)],
            _ => vec![],
        }
    };
    let found = search(0u8, 3, neighbours, |_| 0u32);
    assert!(found.reached());
    assert_eq!(found.expanded(), [0, 1, 2, 3]);
    assert_eq!(found.path_to(3), Some(vec![0, 1, 3]));
    assert_eq!(found.cost(3), Some(2));
    // A node never expanded has no cost and no path.
    let found = search(0u8, 1, neighbours, |_| 0u32);
    assert_eq!(found.expanded(), [0, 1]);
    assert_eq!(found.cost(3), None);
    assert_eq!(found.path_to(2), None);
    assert_eq!(found.cost(7), None);
}

#[test]
fn search_with_no_way_to_the_goal_expands_everything_it_can_reach() {
    let found = search(0u8, 9, |n: u8, _| (n < 3).then_some((n + 1, 2u32)), |_| 0);
    assert!(!found.reached());
    assert_eq!(found.expanded(), [0, 1, 2, 3]);
    assert_eq!(found.cost(3), Some(6));
}

// ---------------------------------------------------------------- find_path

#[test]
fn a_path_from_a_tile_to_itself_is_the_tile() {
    let costs = Costs::parse(&["#1", "11"]);
    for options in [PathOptions::default(), on(king()).with_partial(true)] {
        let path = costs.find(p(0, 0), p(0, 0), options).unwrap();
        assert_eq!(path.tiles, [p(0, 0)]);
        assert_eq!((path.cost, path.reached), (0, true));
    }
}

#[test]
fn from_off_the_grid_there_is_no_path() {
    let costs = Costs::parse(&["11", "11"]);
    for from in [p(-1, 0), p(2, 0), p(0, 2), p(0, -1)] {
        assert_eq!(costs.find(from, p(0, 0), PathOptions::default()), None);
        assert_eq!(
            costs.find(from, p(0, 0), on(king()).with_partial(true)),
            None
        );
    }
}

#[test]
fn to_off_the_grid_is_none_or_the_nearest_tile() {
    let costs = Costs::parse(&["111", "111"]);
    assert_eq!(costs.find(p(0, 0), p(5, 0), PathOptions::default()), None);
    let path = costs
        .find(p(0, 0), p(5, 0), PathOptions::default().with_partial(true))
        .unwrap();
    assert_eq!(path.tiles, [p(0, 0), p(1, 0), p(2, 0)]);
    assert_eq!((path.cost, path.reached), (2, false));
}

#[test]
fn a_walled_off_goal_gives_the_path_to_the_nearest_tile() {
    let costs = Costs::parse(&["11#1", "11#1"]);
    let options = PathOptions::default().with_partial(true);
    assert_eq!(costs.find(p(0, 0), p(3, 0), PathOptions::default()), None);
    let path = costs.find(p(0, 0), p(3, 0), options).unwrap();
    assert_eq!(path.tiles, [p(0, 0), p(1, 0)]);
    assert_eq!((path.cost, path.reached), (1, false));
    // The start itself may be the nearest.
    let path = costs.find(p(3, 0), p(0, 0), options).unwrap();
    assert_eq!(path.tiles, [p(3, 0)]);
    // Nothing reachable but the start: the start alone.
    let alone = Costs::parse(&["1#1"])
        .find(p(2, 0), p(0, 0), options)
        .unwrap();
    assert_eq!(alone.tiles, [p(2, 0)]);
    assert_eq!((alone.cost, alone.reached), (0, false));
}

/// Among the tiles nearest the goal, the cheapest, then the smallest
/// `(y, x)`.
#[test]
fn a_partial_paths_ties_go_to_the_cheapest_then_the_first_row() {
    let options = PathOptions::default().with_partial(true);
    // (0, 0), (2, 0) and (1, 1) are all 4 from (1, -3).
    let dear = Costs::parse(&["2#1", "111"]);
    let path = dear.find(p(0, 1), p(1, -3), options).unwrap();
    assert_eq!(path.tiles, [p(0, 1), p(1, 1)]);
    assert_eq!(path.cost, 1);
    let even = Costs::parse(&["1#1", "111"]);
    let path = even.find(p(0, 1), p(1, -3), options).unwrap();
    assert_eq!(path.tiles, [p(0, 1), p(0, 0)]);
}

#[test]
fn a_least_cost_of_zero_is_a_dijkstra_to_the_goal() {
    let costs = Costs::parse(&["1111", "1#21", "1111"]);
    for topology in [Topology::Square4, king()] {
        let astar = costs.find(p(0, 0), p(3, 2), on(topology)).unwrap();
        let dijkstra = costs
            .find(p(0, 0), p(3, 2), on(topology).with_least_cost(0))
            .unwrap();
        assert_eq!(astar.cost, dijkstra.cost);
        check_steps(&costs, topology, p(0, 0), &dijkstra);
        assert!(dijkstra.reached);
    }
}

#[test]
fn a_least_cost_too_high_still_gives_a_valid_path() {
    let costs = Costs::parse(&["1111", "1#41", "1111"]);
    let path = costs
        .find(p(0, 0), p(3, 2), on(king()).with_least_cost(9))
        .unwrap();
    check_steps(&costs, king(), p(0, 0), &path);
    assert!(path.reached);
}

/// The documented order, `(f, h, y, x)`: among equally good tiles the
/// one on the first row, then the first column, goes first.
#[test]
fn ties_in_an_open_room_come_out_in_the_documented_order() {
    let room = Costs::parse(&["111", "111", "111"]);
    let four = room.find(p(0, 0), p(2, 2), PathOptions::default()).unwrap();
    assert_eq!(four.tiles, [p(0, 0), p(1, 0), p(2, 0), p(2, 1), p(2, 2)]);
    let back = room.find(p(2, 2), p(0, 0), PathOptions::default()).unwrap();
    assert_eq!(back.tiles, [p(2, 2), p(2, 1), p(2, 0), p(1, 0), p(0, 0)]);
    let king_step = room.find(p(0, 0), p(2, 1), on(king())).unwrap();
    assert_eq!(king_step.tiles, [p(0, 0), p(1, 0), p(2, 1)]);
    let diagonal = room.find(p(0, 0), p(2, 2), on(king())).unwrap();
    assert_eq!(diagonal.tiles, [p(0, 0), p(1, 1), p(2, 2)]);
    // The same call gives the same path.
    assert_eq!(
        room.find(p(0, 0), p(2, 2), PathOptions::default()),
        Some(four)
    );
}

/// One eight-way path pinned: its tiles and cost. CI runs it on x64,
/// ARM64 and wasm32.
#[test]
fn the_pinned_eight_way_path() {
    let costs = Costs::parse(&[
        "1111111", //
        "11#1111", //
        "11#1#21", //
        "1112#31", //
        "1111111", //
    ]);
    let octile = Topology::Square8(Diagonals::OCTILE);
    let path = costs.find(p(0, 0), p(6, 1), on(octile)).unwrap();
    let reach = costs.reach_on(octile, p(0, 0), u32::MAX);
    assert_eq!(reach.cost(p(6, 1)), Some(path.cost));
    assert_eq!(path.tiles, PINNED);
    assert_eq!(path.cost, PINNED_COST);
    assert!(path.reached);
    check_steps(&costs, octile, p(0, 0), &path);
}

/// Along the top row, then down past the wall at its first diagonal that
/// cuts no corner: equal `f`, smaller `h`.
const PINNED: [Pos; 7] = [
    Pos::new(0, 0),
    Pos::new(1, 0),
    Pos::new(2, 0),
    Pos::new(3, 0),
    Pos::new(4, 1),
    Pos::new(5, 1),
    Pos::new(6, 1),
];
/// Five straight steps of 10 and one diagonal of 14, every tile costing 1.
const PINNED_COST: u32 = 64;

/// A cost function that records the tiles it is asked about.
struct Asked<'a> {
    costs: &'a Costs,
    tiles: RefCell<BTreeSet<Pos>>,
}

impl Asked<'_> {
    fn cost(&self, pos: Pos) -> Option<u32> {
        self.tiles.borrow_mut().insert(pos);
        self.costs.cost(pos)
    }
}

/// The searches ask the cost function about a tile once when they step
/// onto it, and never about a tile already expanded: four-way, what
/// `reachable` and `flow_field` asked before topologies.
#[test]
fn each_tile_is_asked_about_once() {
    let line = Costs::parse(&["11111"]);
    let asked = RefCell::new(Vec::new());
    let ask = |q: Pos| {
        asked.borrow_mut().push(q);
        line.cost(q)
    };
    let all = [p(1, 0), p(2, 0), p(3, 0), p(4, 0)];
    reachable(5, 1, p(0, 0), 9, ask);
    assert_eq!(asked.take(), all);
    // The flow field also asks about each tile as it expands it: what
    // walking onto it costs.
    flow_field(5, 1, [p(0, 0)], ask);
    let twice = [0, 1, 1, 2, 2, 3, 3, 4, 4].map(|x| p(x, 0));
    assert_eq!(asked.take(), twice);
    find_path(5, 1, p(0, 0), p(4, 0), PathOptions::default(), ask);
    assert_eq!(asked.take(), all);
}

#[test]
fn find_path_asks_about_fewer_tiles_than_reachable_on() {
    let open = Costs {
        width: 100,
        height: 100,
        cells: vec![Some(1); 100 * 100],
    };
    let octile = Topology::Square8(Diagonals::OCTILE);
    for topology in [Topology::Square4, king(), octile] {
        let a_star = Asked {
            costs: &open,
            tiles: RefCell::default(),
        };
        let path = find_path(100, 100, p(0, 0), p(99, 99), on(topology), |q| {
            a_star.cost(q)
        });
        assert!(path.is_some_and(|path| path.reached));
        let dijkstra = Asked {
            costs: &open,
            tiles: RefCell::default(),
        };
        let reach = reachable_on(topology, 100, 100, p(0, 0), u32::MAX, |q| dijkstra.cost(q));
        assert!(reach.contains(p(99, 99)));
        let (few, all) = (a_star.tiles.borrow().len(), dijkstra.tiles.borrow().len());
        assert!(few < all, "{topology:?}: {few} tiles against {all}");
        assert!(few < 1_000, "{topology:?}: {few} tiles");
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(300))]

    /// With `least_cost` at most every tile's cost, `find_path` finds a
    /// cheapest path: `reachable_on`'s cost, by steps of the topology.
    #[test]
    fn find_path_costs_what_reachable_on_does(
        costs in arb_costs(1),
        topology in arb_topology(),
        from in arb_pos(),
        to in arb_pos(),
        least_cost in 0u32..=1,
    ) {
        let options = on(topology).with_least_cost(least_cost);
        let path = costs.find(from, to, options);
        let reach = costs.reach_on(topology, from, u32::MAX);
        prop_assert_eq!(path.as_ref().map(|path| path.cost), reach.cost(to));
        if let Some(path) = path {
            prop_assert!(path.reached);
            prop_assert_eq!(path.tiles.last(), Some(&to));
            check_steps(&costs, topology, from, &path);
        }
    }

    /// Whatever the least cost, and with free tiles, the path is valid.
    #[test]
    fn find_path_is_always_a_valid_path(
        costs in arb_costs(0),
        topology in arb_topology(),
        from in arb_pos(),
        to in arb_pos(),
        least_cost in 0u32..=10,
        partial: bool,
    ) {
        let options = on(topology).with_least_cost(least_cost).with_partial(partial);
        let reach = costs.reach_on(topology, from, u32::MAX);
        let Some(path) = costs.find(from, to, options) else {
            prop_assert!(!costs.in_bounds(from) || (!partial && !reach.contains(to)));
            return Ok(());
        };
        check_steps(&costs, topology, from, &path);
        let end = *path.tiles.last().unwrap_or(&from);
        prop_assert!(reach.cost(end).is_some_and(|cheapest| cheapest <= path.cost));
        prop_assert_eq!(path.reached, end == to);
    }

    /// Out of reach, a partial path ends on a reachable tile, and no
    /// reachable tile is nearer the goal. In reach, `partial` changes
    /// nothing.
    #[test]
    fn a_partial_path_ends_nearest_the_goal(
        costs in arb_costs(1),
        topology in arb_topology(),
        from in arb_pos(),
        to in arb_pos(),
    ) {
        let partial = costs.find(from, to, on(topology).with_partial(true));
        let whole = costs.find(from, to, on(topology));
        let reach = costs.reach_on(topology, from, u32::MAX);
        if !costs.in_bounds(from) {
            prop_assert_eq!(partial, None);
            return Ok(());
        }
        let Some(partial) = partial else {
            return Err(TestCaseError::fail("a start on the grid always has a path"));
        };
        if reach.contains(to) {
            prop_assert!(partial.reached);
            prop_assert_eq!(Some(partial), whole);
            return Ok(());
        }
        prop_assert!(!partial.reached);
        prop_assert_eq!(whole, None);
        let end = *partial.tiles.last().unwrap_or(&from);
        prop_assert_eq!(reach.cost(end), Some(partial.cost));
        let nearest = reach.tiles().iter().map(|q| topology.distance(q, to)).min();
        prop_assert_eq!(Some(topology.distance(end, to)), nearest);
    }
}

/// Tiles so dear that two or three steps pass `u32::MAX`.
fn arb_dear_costs() -> impl Strategy<Value = Costs> {
    (1u16..=6, 1u16..=6).prop_flat_map(|(width, height)| {
        let cell = prop_oneof![
            4 => (u32::MAX / 4..=u32::MAX / 2).prop_map(Some),
            1 => Just(Some(1)),
            1 => Just(None),
        ];
        let n = usize::from(width) * usize::from(height);
        prop::collection::vec(cell, n).prop_map(move |cells| Costs {
            width,
            height,
            cells,
        })
    })
}

/// Four-way or a king's step: weights that leave the dear tiles' steps
/// within `u32::MAX` one at a time.
fn arb_light_topology() -> impl Strategy<Value = Topology> {
    prop_oneof![
        Just(Topology::Square4),
        Just(king()),
        Just(Topology::Square8(Diagonals::KING.with_diagonal(2))),
    ]
}

/// A goal past `u32::MAX` is never queued, so it can't end the search on a
/// tie before a tile at `u32::MAX` beside it is expanded.
#[test]
fn a_goal_past_u32_max_doesnt_end_the_search() {
    // y0: # # T G
    // y1: S A Q V
    // Q costs `u32::MAX - 2`; its diagonal onto G, weighing 2, reaches G
    // at `u32::MAX + 1`, on the same `f` as T and V and with a smaller `h`.
    let costs = Costs {
        width: 4,
        height: 2,
        cells: vec![
            None,
            None,
            Some(1),
            Some(1),
            Some(1),
            Some(1),
            Some(u32::MAX - 2),
            Some(1),
        ],
    };
    let one_two = Topology::Square8(Diagonals::KING.with_diagonal(2));
    let options = on(one_two).with_partial(true);
    let path = costs.find(p(0, 1), p(3, 0), options).unwrap();
    assert_eq!(path.tiles, [p(0, 1), p(1, 1), p(2, 1), p(2, 0)]);
    assert_eq!((path.cost, path.reached), (u32::MAX, false));
    let reach = costs.reach_on(one_two, p(0, 1), u32::MAX);
    assert_eq!(reach.cost(p(2, 0)), Some(u32::MAX));
    assert_eq!(reach.cost(p(3, 0)), None);
}

#[test]
fn search_tells_neighbours_the_cost_it_expands_at() {
    let seen = RefCell::new(Vec::new());
    let found = search(
        0u8,
        3,
        |n: u8, g: u32| {
            seen.borrow_mut().push((n, g));
            (n < 3).then_some((n + 1, 5))
        },
        |_| 0,
    );
    assert!(found.reached());
    assert_eq!(seen.take(), [(0, 0), (1, 5), (2, 10)]);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(300))]

    /// Near `u32::MAX`, no step past it is taken: `find_path` costs what
    /// `reachable_on` does, and a partial path still ends nearest the goal.
    #[test]
    fn no_step_passes_u32_max(
        costs in arb_dear_costs(),
        topology in arb_light_topology(),
        from in arb_pos(),
        to in arb_pos(),
        least_cost in 0u32..=1,
    ) {
        let options = on(topology).with_least_cost(least_cost);
        let reach = costs.reach_on(topology, from, u32::MAX);
        let whole = costs.find(from, to, options);
        prop_assert_eq!(whole.as_ref().map(|path| path.cost), reach.cost(to));
        let Some(partial) = costs.find(from, to, options.with_partial(true)) else {
            prop_assert!(!costs.in_bounds(from));
            return Ok(());
        };
        let end = *partial.tiles.last().unwrap_or(&from);
        prop_assert_eq!(reach.cost(end), Some(partial.cost));
        let nearest = reach.tiles().iter().map(|q| topology.distance(q, to)).min();
        prop_assert_eq!(Some(topology.distance(end, to)), nearest);
    }
}
