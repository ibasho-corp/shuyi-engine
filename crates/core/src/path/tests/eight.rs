//! Tests of the topologies: their steps, weights, corner rule and
//! distance, and the Dijkstra on each against the brute-force references.

use super::*;

const RULES: [Corners; 3] = [Corners::BothOpen, Corners::OneOpen, Corners::Always];

/// Four-way, or eight-way with any corner rule and weights: `OCTILE`,
/// `KING`, or any (0 included, and a diagonal over twice the straight).
pub(super) fn arb_topology() -> impl Strategy<Value = Topology> {
    let rule = prop::sample::select(RULES.to_vec());
    let weights = prop_oneof![
        Just(Diagonals::OCTILE),
        Just(Diagonals::KING),
        (0u32..=20, 0u32..=30).prop_map(|(s, d)| Diagonals::KING.with_straight(s).with_diagonal(d)),
    ];
    prop_oneof![
        1 => Just(Topology::Square4),
        3 => (weights, rule).prop_map(|(w, r)| Topology::Square8(w.with_corners(r))),
    ]
}

fn eight(corners: Corners) -> Topology {
    Topology::Square8(Diagonals::KING.with_corners(corners))
}

// -------------------------------------------------------------------- steps

#[test]
fn four_way_steps_are_dir_all_of_weight_one() {
    let steps: Vec<(Pos, u32)> = Topology::Square4.steps(p(5, 5), |_| true).collect();
    let expected: Vec<(Pos, u32)> = Dir::ALL.iter().map(|&d| (p(5, 5).step(d), 1)).collect();
    assert_eq!(steps, expected);
    assert_eq!(Topology::default(), Topology::Square4);
    assert_eq!(Corners::default(), Corners::BothOpen);
}

#[test]
fn eight_way_steps_run_in_dir8_order_with_their_weights() {
    let octile = Topology::Square8(Diagonals::OCTILE);
    let steps: Vec<(Pos, u32)> = octile.steps(p(5, 5), |_| true).collect();
    let expected: Vec<(Pos, u32)> = Dir8::ALL
        .iter()
        .map(|&d| (p(5, 5).step8(d), if d.is_diagonal() { 14 } else { 10 }))
        .collect();
    assert_eq!(steps, expected);
    let closed: Vec<(Pos, u32)> = octile.steps(p(5, 5), |q| q != p(6, 5)).collect();
    assert_eq!(
        closed.len(),
        5,
        "no step onto (6, 5), and no diagonal past it"
    );
}

#[test]
fn a_weight_of_zero_counts_as_one() {
    let zero = Topology::Square8(Diagonals::KING.with_straight(0).with_diagonal(0));
    assert!(zero.steps(p(0, 0), |_| true).all(|(_, w)| w == 1));
    assert_eq!(zero.distance(p(0, 0), p(3, 1)), 3);
    assert_eq!(zero.step_weight(p(0, 0), p(1, 1), |_| true), Some(1));
}

/// A diagonal from (0, 0) to (1, 1), its corners (1, 0) and (0, 1).
#[test]
fn each_corner_rule_on_two_walls_one_wall_and_none() {
    let from = p(0, 0);
    let to = p(1, 1);
    let between_two = |q: Pos| q != p(1, 0) && q != p(0, 1);
    let beside_one = |q: Pos| q != p(1, 0);
    let in_the_open = |_: Pos| true;
    let cases = [
        (Corners::BothOpen, [None, None, Some(1)]),
        (Corners::OneOpen, [None, Some(1), Some(1)]),
        (Corners::Always, [Some(1), Some(1), Some(1)]),
    ];
    for (rule, [two, one, none]) in cases {
        let topology = eight(rule);
        assert_eq!(
            topology.step_weight(from, to, between_two),
            two,
            "{rule:?}, two walls"
        );
        assert_eq!(
            topology.step_weight(from, to, beside_one),
            one,
            "{rule:?}, one wall"
        );
        assert_eq!(
            topology.step_weight(from, to, in_the_open),
            none,
            "{rule:?}, none"
        );
        // The straight steps never mind the corners.
        assert_eq!(topology.step_weight(from, p(0, 1), beside_one), Some(1));
    }
    // A closed tile is never stepped onto, whatever the rule.
    assert_eq!(
        eight(Corners::Always).step_weight(from, to, |q| q != to),
        None
    );
    assert_eq!(Topology::Square4.step_weight(from, to, in_the_open), None);
}

#[test]
fn step_weight_is_none_beyond_one_step() {
    let king = Topology::Square8(Diagonals::KING);
    assert_eq!(king.step_weight(p(0, 0), p(0, 0), |_| true), None);
    assert_eq!(king.step_weight(p(0, 0), p(2, 0), |_| true), None);
    assert_eq!(king.step_weight(p(0, 0), p(2, 1), |_| true), None);
    assert_eq!(
        king.step_weight(p(i32::MAX, 0), p(i32::MIN, 0), |_| true),
        None
    );
    assert_eq!(
        king.step_weight(p(i32::MAX, 0), p(i32::MAX, 1), |_| true),
        Some(1)
    );
}

// ----------------------------------------------------------------- distance

#[test]
fn distance_per_topology() {
    let (a, b) = (p(0, 0), p(5, -2));
    assert_eq!(Topology::Square4.distance(a, b), 7);
    assert_eq!(Topology::Square8(Diagonals::KING).distance(a, b), 5);
    assert_eq!(
        Topology::Square8(Diagonals::OCTILE).distance(a, b),
        10 * 3 + 14 * 2
    );
    assert_eq!(Topology::Square8(Diagonals::OCTILE).distance(b, a), 58);
    // A diagonal over twice a straight step: two straight steps instead.
    let dear = Topology::Square8(Diagonals::KING.with_straight(2).with_diagonal(9));
    assert_eq!(dear.distance(a, b), 2 * 3 + 4 * 2);
    // A diagonal under a straight step: two diagonals instead.
    let cheap = Topology::Square8(Diagonals::KING.with_straight(7).with_diagonal(2));
    assert_eq!(cheap.distance(a, b), 2 * 3 + 2 * 2);
    for topology in [Topology::Square4, dear] {
        assert_eq!(topology.distance(a, a), 0);
    }
    // It saturates.
    let far = (p(i32::MIN, i32::MIN), p(i32::MAX, i32::MAX));
    assert_eq!(Topology::Square4.distance(far.0, far.1), u32::MAX);
    assert_eq!(
        Topology::Square8(Diagonals::OCTILE).distance(far.0, far.1),
        u32::MAX
    );
}

#[test]
fn eight_way_reach_round_a_wall() {
    let costs = Costs::parse(&["1#1", "1#1", "111"]);
    let king = Topology::Square8(Diagonals::KING);
    // No diagonal passes the wall's foot at (1, 1): round by the bottom row.
    let reach = costs.reach_on(king, p(0, 0), 9);
    assert_eq!(picture(&costs, &reach), ["0.6", "1.5", "234"]);
    // Cutting corners, two diagonals pass it.
    let always = costs.reach_on(eight(Corners::Always), p(0, 0), 9);
    assert_eq!(picture(&costs, &always), ["0.4", "1.3", "223"]);
    let one = costs.reach_on(eight(Corners::OneOpen), p(0, 0), 9);
    assert_eq!(picture(&costs, &one), ["0.4", "1.3", "223"]);
    let flow = costs.flow_on(king, &[p(2, 0)]);
    assert_eq!(flow_picture(&costs, &flow), ["6.0", "5.1", "432"]);
}

// --------------------------------------------------------------- properties

/// A map of costs 1 and walls.
fn arb_walls() -> impl Strategy<Value = Costs> {
    (1u16..=8, 1u16..=8).prop_flat_map(|(width, height)| {
        let cell = prop_oneof![4 => Just(Some(1)), 1 => Just(None)];
        let n = usize::from(width) * usize::from(height);
        prop::collection::vec(cell, n).prop_map(move |cells| Costs {
            width,
            height,
            cells,
        })
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(300))]

    #[test]
    fn costs_on_equal_brute_force(
        costs in arb_costs(0),
        topology in arb_topology(),
        start in arb_pos(),
        budget in 0u32..200,
    ) {
        let reach = costs.reach_on(topology, start, budget);
        let brute = costs.brute_reach_on(topology, start, budget);
        for pos in costs.positions() {
            prop_assert_eq!(reach.cost(pos), brute.get(&pos).copied(), "{:?}", pos);
        }
    }

    #[test]
    fn flow_on_equals_brute_force(
        costs in arb_costs(0),
        topology in arb_topology(),
        goals in prop::collection::vec(arb_pos(), 0..4),
    ) {
        let flow = costs.flow_on(topology, &goals);
        let brute = costs.brute_flow_on(topology, &goals);
        for pos in costs.positions() {
            prop_assert_eq!(flow.get(pos).copied().flatten(), brute.get(&pos).copied(), "{:?}", pos);
        }
    }

    /// Four-way, the `_on` forms are the old functions.
    #[test]
    fn square4_is_reachable_and_flow_field(costs in arb_costs(0), start in arb_pos(), budget in 0u32..16) {
        prop_assert_eq!(costs.reach_on(Topology::Square4, start, budget), costs.reach(start, budget));
        prop_assert_eq!(costs.flow_on(Topology::Square4, &[start]), costs.flow(&[start]));
    }

    /// Every path is steps of its topology, adding up to its cost, and with
    /// `BothOpen` no diagonal step passes a closed corner.
    #[test]
    fn paths_on_are_steps_and_cut_no_corner(
        costs in arb_costs(0),
        topology in arb_topology(),
        start in arb_pos(),
    ) {
        let reach = costs.reach_on(topology, start, u32::MAX);
        for pos in costs.positions() {
            let Some(path) = reach.path_to(pos) else { continue };
            prop_assert_eq!(path.first(), Some(&start));
            let mut total = 0;
            for pair in path.windows(2) {
                let weight = topology.step_weight(pair[0], pair[1], |q| costs.open(q));
                prop_assert!(weight.is_some(), "{:?}", pair);
                total += weight.unwrap_or(0) * costs.cost(pair[1]).unwrap_or(0);
                assert_no_cut_corner(topology, &costs, pair[0], pair[1]);
            }
            prop_assert_eq!(Some(total), reach.cost(pos));
        }
    }

    #[test]
    fn step_weight_agrees_with_steps(costs in arb_costs(0), topology in arb_topology(), from in arb_pos()) {
        let open = |q: Pos| costs.open(q);
        let steps: Vec<(Pos, u32)> = topology.steps(from, open).collect();
        for dy in -2..=2 {
            for dx in -2..=2 {
                let to = p(from.x + dx, from.y + dy);
                let listed = steps.iter().find(|&&(q, _)| q == to).map(|&(_, w)| w);
                prop_assert_eq!(topology.step_weight(from, to, open), listed, "{:?}", to);
            }
        }
    }

    /// With every tile costing 1, `distance` never passes the cheapest
    /// path's cost, and on an open map it is that cost when a diagonal
    /// weighs at least a straight step.
    #[test]
    fn distance_is_a_lower_bound(costs in arb_walls(), topology in arb_topology(), start in arb_pos()) {
        let reach = costs.reach_on(topology, start, u32::MAX);
        let open_map = Costs { cells: vec![Some(1); costs.cells.len()], ..costs.clone() };
        let open_reach = open_map.reach_on(topology, start, u32::MAX);
        let exact = match topology {
            Topology::Square8(rule) => rule.diagonal.max(1) >= rule.straight.max(1),
            _ => true,
        };
        for pos in costs.positions() {
            if let Some(c) = reach.cost(pos) {
                prop_assert!(topology.distance(start, pos) <= c, "{:?}", pos);
            }
            if let Some(c) = open_reach.cost(pos) {
                prop_assert!(topology.distance(start, pos) <= c, "{:?}", pos);
                if exact {
                    prop_assert_eq!(c, topology.distance(start, pos), "{:?}", pos);
                }
            }
            prop_assert_eq!(open_reach.contains(pos), costs.in_bounds(start));
        }
    }
}

/// Panics when the diagonal step `a → b` passes a closed corner under
/// [`Corners::BothOpen`].
pub(super) fn assert_no_cut_corner(topology: Topology, costs: &Costs, a: Pos, b: Pos) {
    if let Topology::Square8(rule) = topology
        && rule.corners == Corners::BothOpen
        && a.x != b.x
        && a.y != b.y
    {
        assert!(
            costs.open(p(b.x, a.y)),
            "{a:?} → {b:?} cuts ({}, {})",
            b.x,
            a.y
        );
        assert!(
            costs.open(p(a.x, b.y)),
            "{a:?} → {b:?} cuts ({}, {})",
            a.x,
            b.y
        );
    }
}
