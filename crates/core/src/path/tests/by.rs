//! Tests of the forms that take a rule for each step, `(from, to)`. The
//! slow answer relaxes every step of a small map until nothing changes, and
//! the searches are held equal to it.

use super::*;
use crate::grid::Dir8;

const OCTILE: Topology = Topology::Square8(Diagonals::OCTILE);

fn topologies() -> [Topology; 5] {
    let king = |corners| Topology::Square8(Diagonals::KING.with_corners(corners));
    [
        Topology::Square4,
        OCTILE,
        king(Corners::BothOpen),
        king(Corners::OneOpen),
        king(Corners::Always),
    ]
}

/// A step from one tile to another, as `(x, y)` pairs.
type Step = ((i32, i32), (i32, i32));

/// A map of tile costs where some steps are forbidden one way.
#[derive(Debug, Clone)]
struct Walls {
    costs: Costs,
    closed: BTreeSet<(Pos, Pos)>,
}

impl Walls {
    fn new(rows: &[&str], closed: &[Step]) -> Self {
        Walls {
            costs: Costs::parse(rows),
            closed: closed
                .iter()
                .map(|&(from, to)| (p(from.0, from.1), p(to.0, to.1)))
                .collect(),
        }
    }

    /// The rule, which is never asked about a tile off the map.
    fn step(&self, from: Pos, to: Pos) -> Option<u32> {
        assert!(self.costs.in_bounds(from), "asked about {from:?}, outside");
        let cost = self.costs.cost(to)?;
        (!self.closed.contains(&(from, to))).then_some(cost)
    }

    fn size(&self) -> (u16, u16) {
        (self.costs.width, self.costs.height)
    }

    /// What one step from `from` to `to` costs, weight and corners counted.
    fn edge(&self, topology: Topology, from: Pos, to: Pos) -> Option<u32> {
        if !self.costs.in_bounds(from) || !self.costs.in_bounds(to) {
            return None;
        }
        let open = |q: Pos| self.costs.in_bounds(q) && self.step(from, q).is_some();
        let weight = topology.step_weight(from, to, open)?;
        self.step(from, to)?.checked_mul(weight)
    }

    /// The cheapest cost from `start` to each tile it can walk to, walking
    /// on only from the tiles `may_leave` keeps.
    fn slow_reach(
        &self,
        topology: Topology,
        start: Pos,
        budget: u32,
        may_leave: impl Fn(Pos) -> bool,
    ) -> BTreeMap<Pos, u32> {
        let mut best = BTreeMap::new();
        if self.costs.in_bounds(start) {
            best.insert(start, 0);
        }
        loop {
            let mut changed = false;
            for from in self.costs.positions() {
                let Some(&so_far) = best.get(&from).filter(|_| may_leave(from)) else {
                    continue;
                };
                for to in around(from) {
                    let Some(total) = self
                        .edge(topology, from, to)
                        .map(|e| so_far + e)
                        .filter(|&t| t <= budget)
                    else {
                        continue;
                    };
                    if best.get(&to).is_none_or(|&old| total < old) {
                        best.insert(to, total);
                        changed = true;
                    }
                }
            }
            if !changed {
                return best;
            }
        }
    }

    /// The cheapest walk from each tile that stands (some neighbour may
    /// step onto it) to a goal.
    fn slow_flow(&self, topology: Topology, goals: &[Pos]) -> BTreeMap<Pos, u32> {
        let stands = |tile: Pos| {
            let steps = match topology {
                Topology::Square4 => 4,
                Topology::Square8(_) => 8,
            };
            Dir8::ALL
                .into_iter()
                .filter(|dir| steps == 8 || !dir.is_diagonal())
                .map(|dir| tile.step8(dir))
                .any(|from| self.costs.in_bounds(from) && self.step(from, tile).is_some())
        };
        let mut best: BTreeMap<Pos, u32> = goals
            .iter()
            .filter(|&&g| self.costs.in_bounds(g))
            .map(|&g| (g, 0))
            .collect();
        loop {
            let mut changed = false;
            for from in self.costs.positions().filter(|&t| stands(t)) {
                for to in around(from) {
                    let Some(total) = self
                        .edge(topology, from, to)
                        .and_then(|e| Some(best.get(&to)? + e))
                    else {
                        continue;
                    };
                    if best.get(&from).is_none_or(|&old| total < old) {
                        best.insert(from, total);
                        changed = true;
                    }
                }
            }
            if !changed {
                return best;
            }
        }
    }
}

/// The tiles beside `tile`, any direction.
fn around(tile: Pos) -> impl Iterator<Item = Pos> {
    Dir8::ALL.into_iter().map(move |dir| tile.step8(dir))
}

fn costs_of(reach: &Reach, walls: &Walls) -> BTreeMap<Pos, u32> {
    walls
        .costs
        .positions()
        .filter_map(|t| Some((t, reach.cost(t)?)))
        .collect()
}

fn distances(flow: &Grid<Option<u32>>) -> BTreeMap<Pos, u32> {
    flow.positions()
        .filter_map(|t| Some((t, (*flow.get(t)?)?)))
        .collect()
}

/// A five-tile corridor with a ledge: a walker drops from 1 onto 2, and
/// can't climb back.
fn ledge() -> Walls {
    Walls::new(&["11111"], &[((2, 0), (1, 0))])
}

#[test]
fn a_one_way_step_is_passed_from_one_side_only() {
    let walls = ledge();
    let step = |a, b| walls.step(a, b);
    let above = reachable_by(Topology::Square4, 5, 1, p(0, 0), 9, step);
    assert_eq!(above.cost(p(4, 0)), Some(4));
    let below = reachable_by(Topology::Square4, 5, 1, p(4, 0), 9, step);
    assert_eq!(below.cost(p(2, 0)), Some(2));
    assert!(!below.contains(p(1, 0)) && !below.contains(p(0, 0)));
}

#[test]
fn a_flow_field_walks_a_one_way_step_the_walkers_way() {
    let walls = ledge();
    let step = |a, b| walls.step(a, b);
    // The goal below the ledge: every tile walks down to it.
    let down = flow_field_by(Topology::Square4, 5, 1, [p(4, 0)], step);
    assert_eq!(down.get(p(0, 0)), Some(&Some(4)));
    // The goal above: the tiles below have no way back up.
    let up = flow_field_by(Topology::Square4, 5, 1, [p(0, 0)], step);
    assert_eq!(up.get(p(1, 0)), Some(&Some(1)));
    for x in 2..5 {
        assert_eq!(up.get(p(x, 0)), Some(&None), "x {x}");
    }
}

#[test]
fn a_tile_nothing_enters_has_no_distance_but_can_be_walked_from() {
    // Tile 0 can be left, and nothing steps onto it: a wall to the flow
    // field, a start to the other searches.
    let walls = Walls::new(&["111"], &[((1, 0), (0, 0))]);
    let step = |a, b| walls.step(a, b);
    let flow = flow_field_by(Topology::Square4, 3, 1, [p(2, 0)], step);
    assert_eq!(flow.get(p(0, 0)), Some(&None));
    let path = find_path_by(3, 1, p(0, 0), p(2, 0), PathOptions::DEFAULT, step);
    assert_eq!(path.map(|path| path.cost), Some(2));
}

#[test]
fn a_path_goes_round_a_door_that_opens_from_the_other_side() {
    let walls = Walls::new(&["111", "111"], &[((0, 0), (1, 0))]);
    let step = |a, b| walls.step(a, b);
    let round = find_path_by(3, 2, p(0, 0), p(2, 0), PathOptions::DEFAULT, step).unwrap();
    assert_eq!(round.cost, 4);
    assert_eq!(round.tiles, [p(0, 0), p(0, 1), p(1, 1), p(1, 0), p(2, 0)]);
    let back = find_path_by(3, 2, p(2, 0), p(0, 0), PathOptions::DEFAULT, step).unwrap();
    assert_eq!(back.tiles, [p(2, 0), p(1, 0), p(0, 0)]);
}

#[test]
fn a_stop_is_entered_from_the_neighbour_the_rule_lets_step() {
    // The stop at (1, 1). Up comes first in the tie order, and a one-way
    // step keeps it from there: it is entered from the left.
    let walls = Walls::new(&["111", "111", "111"], &[((1, 0), (1, 1))]);
    let step = |a, b| walls.step(a, b);
    let stops = |t: Pos| t == p(1, 1);
    let reach = reachable_with_stops_by(Topology::Square4, 3, 3, p(0, 0), 9, step, stops);
    assert!(reach.is_stop(p(1, 1)));
    assert_eq!(reach.cost(p(1, 1)), Some(2));
    assert_eq!(
        reach.path_to(p(1, 1)),
        Some(vec![p(0, 0), p(0, 1), p(1, 1)])
    );
    let closed = [p(0, 0), p(1, 0), p(1, 1)];
    assert_eq!(
        walk_cost_by(Topology::Square4, &closed, step, stops),
        Err(StepError {
            index: 2,
            kind: StepErrorKind::Closed
        })
    );
    let open = [p(0, 0), p(0, 1), p(1, 1)];
    assert_eq!(walk_cost_by(Topology::Square4, &open, step, stops), Ok(2));
}

#[test]
fn a_wall_between_two_tiles_closes_the_corner() {
    // No step from (0, 0) onto (1, 0), so none from (0, 0) past it onto
    // (1, 1).
    let walls = Walls::new(&["11", "11"], &[((0, 0), (1, 0))]);
    let step = |a, b| walls.step(a, b);
    let path = find_path_by(
        2,
        2,
        p(0, 0),
        p(1, 1),
        PathOptions::DEFAULT.with_topology(OCTILE),
        step,
    )
    .unwrap();
    assert_eq!((path.cost, path.tiles.len()), (20, 3));
    let flow = flow_field_by(OCTILE, 2, 2, [p(1, 1)], step);
    assert_eq!(flow.get(p(0, 0)), Some(&Some(20)));
    let reach = reachable_by(OCTILE, 2, 2, p(0, 0), 99, step);
    assert_eq!(reach.cost(p(1, 1)), Some(20));
    let diagonal = [p(0, 0), p(1, 1)];
    let error = walk_cost_by(OCTILE, &diagonal, step, |_| false).unwrap_err();
    assert_eq!(error.kind, StepErrorKind::NotAdjacent);
    // The way back passes the wall from its open side.
    let back = [p(1, 1), p(0, 0)];
    assert_eq!(walk_cost_by(OCTILE, &back, step, |_| false), Ok(14));
}

#[test]
fn a_flow_field_asks_the_corner_from_the_walkers_tile() {
    // The wall is between (1, 0) and the goal (1, 1), not beside the
    // diagonal's start, so the diagonal onto the goal stays open.
    let walls = Walls::new(&["11", "11"], &[((1, 0), (1, 1))]);
    let step = |a, b| walls.step(a, b);
    let flow = flow_field_by(OCTILE, 2, 2, [p(1, 1)], step);
    assert_eq!(flow.get(p(0, 0)), Some(&Some(14)));
}

#[test]
fn a_rule_that_ignores_from_gives_todays_answers() {
    let maps = [
        Costs::parse(&["11111", "11111", "11111"]),
        Costs::parse(&["11#11", "12#31", "11111", "#1#1#"]),
        Costs::parse(&["0001", "0#00", "1100"]),
        Costs::parse(&["1#1", "###", "1#1"]),
    ];
    for costs in &maps {
        let (w, h) = (costs.width, costs.height);
        let cost = |t: Pos| costs.cost(t);
        let by = |_: Pos, to: Pos| costs.cost(to);
        for topology in topologies() {
            for goal in costs.positions() {
                assert_eq!(
                    flow_field_by(topology, w, h, [goal], by),
                    flow_field_on(topology, w, h, [goal], cost),
                    "{topology:?} to {goal:?}"
                );
            }
            for from in costs.positions() {
                assert_eq!(
                    reachable_by(topology, w, h, from, 7, by),
                    reachable_on(topology, w, h, from, 7, cost)
                );
                let stops = |t: Pos| (t.x + t.y) % 3 == 0;
                assert_eq!(
                    reachable_with_stops_by(topology, w, h, from, 7, by, stops),
                    reachable_with_stops_on(topology, w, h, from, 7, cost, stops)
                );
                let options = PathOptions::DEFAULT
                    .with_topology(topology)
                    .with_partial(true);
                let to = p(i32::from(w) - 1, i32::from(h) - 1);
                let path = find_path_by(w, h, from, to, options, by);
                assert_eq!(path, find_path(w, h, from, to, options, cost));
                if let Some(path) = path {
                    let tiles = &path.tiles;
                    assert_eq!(
                        walk_cost_by(topology, tiles, by, |_| false),
                        walk_cost_on(topology, tiles, cost, |_| false)
                    );
                }
            }
        }
    }
}

fn arb_walls() -> impl Strategy<Value = Walls> {
    let cell = prop_oneof![1 => Just(None), 4 => (0u32..4).prop_map(Some)];
    (1u16..5, 1u16..5).prop_flat_map(move |(width, height)| {
        let cells = proptest::collection::vec(cell.clone(), usize::from(width * height));
        let pair = ((0..width, 0..height), 0usize..8);
        let closed = proptest::collection::vec(pair, 0..16);
        (cells, closed).prop_map(move |(cells, closed)| {
            let closed = closed
                .into_iter()
                .map(|((x, y), dir)| {
                    let from = p(i32::from(x), i32::from(y));
                    (from, from.step8(Dir8::ALL[dir]))
                })
                .collect();
            Walls {
                costs: Costs {
                    width,
                    height,
                    cells,
                },
                closed,
            }
        })
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(300))]

    #[test]
    fn each_form_agrees_with_the_slow_answer(
        walls in arb_walls(),
        which in 0usize..5,
        from in (0i32..4, 0i32..4),
        to in (0i32..4, 0i32..4),
        budget in 0u32..60,
    ) {
        let topology = topologies()[which];
        let (w, h) = walls.size();
        let clamp = |(x, y): (i32, i32)| p(x % i32::from(w), y % i32::from(h));
        let (from, to) = (clamp(from), clamp(to));
        let step = |a, b| walls.step(a, b);

        let reach = reachable_by(topology, w, h, from, budget, step);
        let slow = walls.slow_reach(topology, from, budget, |_| true);
        prop_assert_eq!(costs_of(&reach, &walls), slow);
        for tile in walls.costs.positions() {
            if let Some(path) = reach.path_to(tile) {
                let walked = walk_cost_by(topology, &path, step, |_| false);
                prop_assert_eq!(walked.ok(), reach.cost(tile));
            }
        }

        let stops = |t: Pos| (t.x * 2 + t.y) % 3 == 1;
        let stopped = reachable_with_stops_by(topology, w, h, from, budget, step, stops);
        let may_leave = |t: Pos| t == from || !stops(t);
        let slow = walls.slow_reach(topology, from, budget, may_leave);
        prop_assert_eq!(costs_of(&stopped, &walls), slow);
        for tile in walls.costs.positions() {
            if let Some(path) = stopped.path_to(tile) {
                let walked = walk_cost_by(topology, &path, step, stops);
                prop_assert_eq!(walked.ok(), stopped.cost(tile));
            }
        }

        let flow = flow_field_by(topology, w, h, [to, from], step);
        prop_assert_eq!(distances(&flow), walls.slow_flow(topology, &[to, from]));

        // A least cost of 0, since a tile may cost 0.
        let options = PathOptions::DEFAULT
            .with_topology(topology)
            .with_least_cost(0);
        let path = find_path_by(w, h, from, to, options, step);
        let slow = walls.slow_reach(topology, from, u32::MAX, |_| true);
        prop_assert_eq!(path.as_ref().map(|path| path.cost), slow.get(&to).copied());
        if let Some(path) = path {
            let walked = walk_cost_by(topology, &path.tiles, step, |_| false);
            prop_assert_eq!(walked, Ok(path.cost));
        }
    }
}
