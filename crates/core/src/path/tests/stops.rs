//! Reaches with stopping tiles, and the cost of a drawn path.

use super::*;

/// The eight tiles round (2, 2).
fn ring(p: Pos) -> bool {
    let (dx, dy) = ((p.x - 2).abs(), (p.y - 2).abs());
    dx.max(dy) == 1
}

fn five() -> Costs {
    Costs::parse(&["11111", "11111", "11111", "11111", "11111"])
}

#[test]
fn a_ring_of_stops_ends_every_path_into_it() {
    let grid = five();
    let start = Pos::new(0, 0);
    let reach = reachable_with_stops(5, 5, start, 4, |p| grid.cost(p), ring);
    assert!(reach.is_stop(Pos::new(1, 1)));
    assert!(reach.is_stop(Pos::new(2, 1)));
    assert!(reach.is_stop(Pos::new(1, 2)));
    // Inside the ring, only reachable through it.
    assert!(!reach.contains(Pos::new(2, 2)));
    for pos in reach.tiles().iter() {
        let path = reach.path_to(pos).unwrap();
        let mut before_the_end = path.iter().rev().skip(1);
        assert!(before_the_end.all(|&p| !ring(p)), "{path:?}");
    }
    // Round the outside, the walk goes on.
    assert_eq!(reach.cost(Pos::new(4, 0)), Some(4));
    assert!(!reach.is_stop(Pos::new(4, 0)));
}

#[test]
fn a_tie_enters_from_the_first_direction_as_seen_from_the_stop() {
    // `Dir::ALL` is right, down, left, up. Each start is two steps from the
    // stop through two neighbours; in each the smallest `(y, x)`, which the
    // walk's own tie takes, is the other one.
    let grid = Costs::parse(&["111", "111", "111"]);
    let stop = Pos::new(1, 1);
    for (start, from) in [
        // Left of the stop before above it.
        (Pos::new(0, 0), Pos::new(0, 1)),
        // Below before left. Read towards the stop it would be the left one.
        (Pos::new(0, 2), Pos::new(1, 2)),
        // Right before above. Read towards the stop it would be the upper one.
        (Pos::new(2, 0), Pos::new(2, 1)),
    ] {
        let reach = reachable_with_stops(3, 3, start, 9, |p| grid.cost(p), |p| p == stop);
        assert_eq!(reach.cost(stop), Some(2));
        assert_eq!(reach.path_to(stop), Some(vec![start, from, stop]));
    }
}

#[test]
fn a_start_that_stops_can_be_left() {
    let grid = five();
    let start = Pos::new(2, 2);
    let reach = reachable_with_stops(5, 5, start, 2, |p| grid.cost(p), |p| p == start);
    assert!(!reach.is_stop(start));
    assert_eq!(reach.cost(Pos::new(4, 2)), Some(2));
    assert_eq!(
        walk_cost(&[start, Pos::new(3, 2)], |p| grid.cost(p), |p| p == start),
        Ok(1)
    );
}

#[test]
fn a_stop_is_entered_by_a_diagonal_and_never_past_a_closed_corner() {
    let eight = Topology::Square8(Diagonals::OCTILE);
    let start = Pos::new(0, 0);
    let stop = Pos::new(1, 1);
    let open = Costs::parse(&["12", "23"]);
    let reach = reachable_with_stops_on(eight, 2, 2, start, 100, |p| open.cost(p), |p| p == stop);
    assert_eq!(reach.cost(stop), Some(14 * 3));
    assert_eq!(reach.topology(), eight);
    assert_eq!(reach.path_to(stop), Some(vec![start, stop]));

    let walled = Costs::parse(&["1#", "23"]);
    let reach = reachable_with_stops_on(eight, 2, 2, start, 100, |p| walled.cost(p), |p| p == stop);
    assert_eq!(reach.cost(stop), Some(20 + 30));
    assert_eq!(reach.path_to(stop), Some(vec![start, Pos::new(0, 1), stop]));
}

#[test]
fn a_stop_past_the_budget_is_left_out() {
    let grid = Costs::parse(&["13"]);
    let reach = reachable_with_stops(2, 1, Pos::new(0, 0), 2, |p| grid.cost(p), |p| p.x == 1);
    assert!(!reach.contains(Pos::new(1, 0)));
    assert!(!reach.is_stop(Pos::new(1, 0)));
}

#[test]
fn walk_cost_names_the_step_that_goes_wrong() {
    let grid = Costs::parse(&["111", "1#1"]);
    let cost = |p: Pos| {
        (p.x >= 0 && p.y >= 0 && p.x < 3 && p.y < 2)
            .then(|| grid.cost(p))
            .flatten()
    };
    let at = |x, y| Pos::new(x, y);
    let fails = |path: &[Pos], index, kind| {
        assert_eq!(
            walk_cost(path, cost, |p| p == at(1, 0)),
            Err(StepError { index, kind }),
            "{path:?}"
        );
    };
    fails(&[], 0, StepErrorKind::Empty);
    fails(&[at(0, 0), at(1, 0), at(2, 0)], 1, StepErrorKind::Stopped);
    fails(&[at(0, 0), at(1, 1)], 1, StepErrorKind::NotAdjacent);
    fails(&[at(0, 0), at(0, 1), at(1, 1)], 2, StepErrorKind::Closed);
    fails(&[at(0, 0), at(-1, 0)], 1, StepErrorKind::Closed);
    assert_eq!(walk_cost(&[at(1, 0)], cost, |_| true), Ok(0));
    // A diagonal the corner rule forbids is not a step.
    let eight = Topology::Square8(Diagonals::OCTILE);
    assert_eq!(
        walk_cost_on(
            eight,
            &[at(0, 0), at(1, 1)],
            |p| (p != at(1, 0)).then_some(1),
            |_| false
        ),
        Err(StepError {
            index: 1,
            kind: StepErrorKind::NotAdjacent
        })
    );
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(300))]

    /// Every tile of a reach with stops has a path that `walk_cost` accepts
    /// at that tile's cost, on both topologies.
    #[test]
    fn a_reach_and_its_walks_agree(
        cells in prop::collection::vec(prop::option::weighted(0.85, 0u32..4), 36),
        stops in prop::collection::vec(prop::bool::weighted(0.25), 36),
        start in (0i32..6, 0i32..6),
        budget in 0u32..90,
        eight in prop::bool::ANY,
    ) {
        let grid = Costs { width: 6, height: 6, cells };
        let cost = |p: Pos| grid.cost(p);
        let stops = |p: Pos| stops[usize::try_from(p.y * 6 + p.x).unwrap()];
        let (topology, budget) = if eight {
            (Topology::Square8(Diagonals::OCTILE), budget)
        } else {
            (Topology::Square4, budget / 10)
        };
        let start = Pos::new(start.0, start.1);
        let reach = reachable_with_stops_on(topology, 6, 6, start, budget, cost, stops);
        for pos in reach.tiles().iter() {
            let path = reach.path_to(pos).unwrap();
            prop_assert_eq!(path.first(), Some(&start));
            prop_assert_eq!(path.last(), Some(&pos));
            prop_assert_eq!(walk_cost_on(topology, &path, cost, stops).ok(), reach.cost(pos));
            prop_assert!(reach.cost(pos) <= Some(budget));
            prop_assert_eq!(reach.is_stop(pos), pos != start && stops(pos));
        }
        // With no stops it is the plain reach.
        prop_assert_eq!(
            reachable_with_stops_on(topology, 6, 6, start, budget, cost, |_| false),
            reachable_on(topology, 6, 6, start, budget, cost)
        );
    }
}

#[test]
fn a_step_error_says_what_is_wrong_and_where() {
    for (kind, words) in [
        (StepErrorKind::Empty, "the path is empty"),
        (
            StepErrorKind::NotAdjacent,
            "tile 3 isn't one step from the tile before it",
        ),
        (StepErrorKind::Closed, "tile 3 can't be entered"),
        (StepErrorKind::Stopped, "the walk must stop at tile 3"),
    ] {
        let error = StepError { index: 3, kind };
        assert_eq!(alloc::string::ToString::to_string(&error), words);
    }
}
