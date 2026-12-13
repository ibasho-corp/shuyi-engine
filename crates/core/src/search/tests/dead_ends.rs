//! Tests of the dead-end check on a box pusher, a game on a small graph
//! given as data, and the counter of the solver's tests.

use alloc::collections::BTreeSet;

use super::*;

/// A box pusher: walls, the pusher, its boxes and their goals, won when
/// every box is on a goal. With `turns`, it counts its turns, which its
/// key leaves out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct Pusher {
    walls: Grid<bool>,
    at: Pos,
    boxes: BTreeSet<Pos>,
    goals: BTreeSet<Pos>,
    turns: Option<u32>,
}

impl Pusher {
    /// Whether `pos` is floor.
    fn open(&self, pos: Pos) -> bool {
        self.walls.get(pos) == Some(&false)
    }
}

impl TurnRules for Pusher {
    type Command = Dir;
    type Event = Pos;
    type Error = ();
    type Outcome = ();

    fn check(&self, dir: &Dir) -> Result<(), ()> {
        let to = self.at.step(*dir);
        let beyond = to.step(*dir);
        let pushes = self.boxes.contains(&to);
        if self.outcome().is_some()
            || !self.open(to)
            || pushes && (!self.open(beyond) || self.boxes.contains(&beyond))
        {
            Err(())
        } else {
            Ok(())
        }
    }

    fn apply(&mut self, dir: &Dir) -> Result<Vec<Pos>, ()> {
        self.check(dir)?;
        let to = self.at.step(*dir);
        if self.boxes.remove(&to) {
            self.boxes.insert(to.step(*dir));
        }
        self.at = to;
        if let Some(turns) = &mut self.turns {
            *turns += 1;
        }
        Ok(vec![to])
    }

    fn legal_commands(&self) -> Vec<Dir> {
        Dir::ALL
            .into_iter()
            .filter(|d| self.check(d).is_ok())
            .collect()
    }

    fn outcome(&self) -> Option<()> {
        self.boxes.is_subset(&self.goals).then_some(())
    }
}

impl SearchKey for Pusher {
    /// Everything but the turns, which nothing reads.
    type Key = (Grid<bool>, Pos, BTreeSet<Pos>, BTreeSet<Pos>);

    fn search_key(&self) -> Self::Key {
        (
            self.walls.clone(),
            self.at,
            self.boxes.clone(),
            self.goals.clone(),
        )
    }
}

/// A box pusher from rows: `#` a wall, `@` the pusher, `$` a box, `.` a
/// goal. It counts no turns.
fn pusher(rows: &[&str]) -> Pusher {
    let width = u16::try_from(rows[0].len()).unwrap();
    let height = u16::try_from(rows.len()).unwrap();
    let mut level = Pusher {
        walls: Grid::filled(width, height, false),
        at: Pos::new(0, 0),
        boxes: BTreeSet::new(),
        goals: BTreeSet::new(),
        turns: None,
    };
    for (y, row) in rows.iter().enumerate() {
        for (x, c) in row.chars().enumerate() {
            let pos = Pos::new(i32::try_from(x).unwrap(), i32::try_from(y).unwrap());
            match c {
                '#' => *level.walls.get_mut(pos).unwrap() = true,
                '@' => level.at = pos,
                '$' => {
                    level.boxes.insert(pos);
                }
                '.' => {
                    level.goals.insert(pos);
                }
                _ => {}
            }
        }
    }
    level
}

/// A room two rows high. The box can only move along the lower row, and
/// pushed into its left corner it can never come out: the goal is at the
/// other end. The level is still won by Down, Right, Right.
const TRAP: [&str; 4] = ["######", "#@   #", "# $ .#", "######"];

/// [`TRAP`] with a second goal in the corner: a box pushed there wins.
const OPENED: [&str; 4] = ["######", "#@   #", "#.$ .#", "######"];

/// A game on a small graph given as data: each node's next nodes, and
/// how it ends. A command names the node it moves to.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Net {
    at: u8,
    next: &'static [&'static [u8]],
    ends: &'static [Option<End>],
}

impl Net {
    /// A net at node 0.
    fn new(next: &'static [&'static [u8]], ends: &'static [Option<End>]) -> Self {
        Self { at: 0, next, ends }
    }
}

impl Serialize for Net {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_u8(self.at)
    }
}

impl TurnRules for Net {
    type Command = u8;
    type Event = u8;
    type Error = ();
    type Outcome = End;

    fn check(&self, to: &u8) -> Result<(), ()> {
        if self.outcome().is_none() && self.next[usize::from(self.at)].contains(to) {
            Ok(())
        } else {
            Err(())
        }
    }

    fn apply(&mut self, to: &u8) -> Result<Vec<u8>, ()> {
        self.check(to)?;
        self.at = *to;
        Ok(vec![*to])
    }

    fn legal_commands(&self) -> Vec<u8> {
        if self.outcome().is_some() {
            Vec::new()
        } else {
            self.next[usize::from(self.at)].to_vec()
        }
    }

    fn outcome(&self) -> Option<End> {
        self.ends[usize::from(self.at)]
    }
}

impl SearchKey for Net {
    /// The node: the graph never changes within a search.
    type Key = u8;

    fn search_key(&self) -> u8 {
        self.at
    }
}

/// Any outcome of a net or a counter.
const ENDS: fn(&End) -> bool = |_| true;

/// The answer of a dead-end check whose store gives every state one hash.
fn one_hash_check<R, G>(
    start: &R,
    goal: G,
    limits: Limits,
    same: fn(&R, &R) -> bool,
) -> Result<Liveness<R::Command>, SolveError<R::Command>>
where
    R: TurnRules + Clone,
    R::Command: Clone,
    G: Fn(&R::Outcome) -> bool,
{
    Graph::check(start, goal, limits, Store::new(|_| Ok(StateHash(0)), same))
}

/// `check_no_dead_ends`'s answer, checked equal to the keyed check's (a
/// fixture whose key tells its states apart as `Eq` does), to both with
/// every state given one hash, and to a second check from the same start.
fn checked<R, G>(
    start: &R,
    goal: G,
    limits: Limits,
) -> Result<Liveness<R::Command>, SolveError<R::Command>>
where
    R: SearchKey + Clone + Eq + Serialize,
    R::Command: Clone + fmt::Debug + PartialEq,
    G: Fn(&R::Outcome) -> bool + Copy,
{
    let answer = check_no_dead_ends(start, goal, limits);
    assert_eq!(check_no_dead_ends(start, goal, limits), answer, "again");
    assert_eq!(
        one_hash_check(start, goal, limits, same_state::<R>),
        answer,
        "one hash for every state"
    );
    assert_eq!(
        check_no_dead_ends_keyed(start, goal, limits),
        answer,
        "keyed"
    );
    assert_eq!(
        one_hash_check(start, goal, limits, same_key::<R>),
        answer,
        "keyed, one hash for every key"
    );
    answer
}

/// The state `commands` lead to from `start`.
fn replay<R: TurnRules + Clone>(start: &R, commands: &[R::Command]) -> R
where
    R::Error: fmt::Debug,
{
    let mut end = start.clone();
    for command in commands {
        end.apply(command).unwrap();
    }
    end
}

#[test]
fn a_corner_that_traps_the_box_is_a_dead_end_beside_the_winning_line() {
    let level = pusher(&TRAP);
    // The level can be won: `solve` alone sees no problem.
    let Ok(Solve::Solved { commands, .. }) = solve(&level, ANY, Limits::DEFAULT) else {
        panic!("not solved");
    };
    assert_eq!(commands, [Dir::Down, Dir::Right, Dir::Right]);
    // Round the box by the upper row, then push it into the corner. The
    // box's four places in its row, the pusher's seven places beside each
    // but the goal's: 7 + 7 + 7 + 1 states, of which the seven with the
    // box in the corner are dead.
    let answer = checked(&level, ANY, Limits::DEFAULT);
    assert_eq!(
        answer,
        Ok(Liveness::DeadEnd {
            commands: vec![Dir::Right, Dir::Right, Dir::Down, Dir::Left],
            states: 22,
            dead: 7,
            cut: 0
        })
    );
    let Ok(Liveness::DeadEnd { commands, .. }) = answer else {
        unreachable!()
    };
    let stuck = replay(&level, &commands);
    assert_eq!(stuck.outcome(), None);
    assert_eq!(
        solve(&stuck, ANY, Limits::DEFAULT),
        Ok(Solve::Exhausted { states: 7 })
    );
}

#[test]
fn a_goal_in_the_corner_leaves_no_dead_end() {
    // The trap's 22 states less the six the corner's win ends.
    assert_eq!(
        checked(&pusher(&OPENED), ANY, Limits::DEFAULT),
        Ok(Liveness::Live { states: 16 })
    );
}

#[test]
fn a_keyed_check_of_a_state_that_counts_its_turns_answers_as_a_plain_one() {
    let level = pusher(&TRAP);
    let counting = Pusher {
        turns: Some(0),
        ..level.clone()
    };
    let plain = check_no_dead_ends(&level, ANY, Limits::DEFAULT);
    assert!(matches!(plain, Ok(Liveness::DeadEnd { .. })), "{plain:?}");
    assert_eq!(
        check_no_dead_ends_keyed(&counting, ANY, Limits::DEFAULT),
        plain
    );
    // The whole state keeps a place per turn: the pusher can walk forever.
    assert_eq!(
        check_no_dead_ends(&counting, ANY, Limits::DEFAULT.with_states(1_000)),
        Ok(Liveness::LimitReached { states: 1_000 })
    );
    let opened = pusher(&OPENED);
    assert_eq!(
        check_no_dead_ends_keyed(
            &Pusher {
                turns: Some(0),
                ..opened.clone()
            },
            ANY,
            Limits::DEFAULT
        ),
        check_no_dead_ends(&opened, ANY, Limits::DEFAULT)
    );
}

#[test]
fn an_ending_the_goal_refuses_is_never_a_dead_end_and_a_state_with_no_command_is_one() {
    // From the start: node 1 is lost, node 2 has nowhere to go, node 3
    // wins.
    let net = Net::new(
        &[&[1, 2, 3], &[], &[], &[]],
        &[None, Some(End::Over), None, Some(End::Hit)],
    );
    let only_node_2 = Ok(Liveness::DeadEnd {
        commands: vec![2],
        states: 4,
        dead: 1,
        cut: 0,
    });
    assert_eq!(checked(&net, HIT, Limits::DEFAULT), only_node_2);
    // A goal of any ending finds the same softlock.
    assert_eq!(checked(&net, ENDS, Limits::DEFAULT), only_node_2);
    // A start already lost is an ending.
    assert_eq!(
        checked(&Counter::new(5, 4), HIT, Limits::DEFAULT),
        Ok(Liveness::Live { states: 1 })
    );
}

#[test]
fn a_dead_start_is_reported_with_an_empty_line() {
    // 1, 3, then 5 and 9, both over: 1 and 3 can only lose.
    assert_eq!(
        checked(&Counter::new(1, 4), HIT, Limits::DEFAULT),
        Ok(Liveness::DeadEnd {
            commands: vec![],
            states: 4,
            dead: 2,
            cut: 0
        })
    );
    // Every state can still end, though: no softlock.
    assert_eq!(
        checked(&Counter::new(1, 4), |_: &End| true, Limits::DEFAULT),
        Ok(Liveness::Live { states: 4 })
    );
}

#[test]
fn a_start_already_won_is_live() {
    for limits in [Limits::DEFAULT, Limits::DEFAULT.with_depth(0)] {
        assert_eq!(
            checked(&Counter::new(4, 4), HIT, limits),
            Ok(Liveness::Live { states: 1 })
        );
    }
}

#[test]
fn a_dead_end_whose_every_descendant_was_made_is_proven_past_a_cut() {
    // 0 to 1 or 2; 2 has nowhere to go; 1 wins at 4, three steps on.
    let net = Net::new(
        &[&[1, 2], &[3], &[], &[4], &[]],
        &[None, None, None, None, Some(End::Hit)],
    );
    let dead_end = |states, cut| {
        Ok(Liveness::DeadEnd {
            commands: vec![2],
            states,
            dead: 1,
            cut,
        })
    };
    assert_eq!(checked(&net, HIT, Limits::DEFAULT), dead_end(5, 0));
    // Node 3 is cut at depth 2, and node 1 might still win.
    assert_eq!(
        checked(&net, HIT, Limits::DEFAULT.with_depth(2)),
        dead_end(4, 1)
    );
    // Node 2 is cut too at depth 1: nothing is proven.
    assert_eq!(
        checked(&net, HIT, Limits::DEFAULT.with_depth(1)),
        Ok(Liveness::LimitReached { states: 3 })
    );
}

#[test]
fn a_cut_with_no_dead_end_proven_is_never_live() {
    // 1, 3, 5, 9, 7, 15 and 21: every one not finished reaches 9.
    let c = Counter::new(1, 9);
    assert_eq!(
        checked(&c, HIT, Limits::DEFAULT),
        Ok(Liveness::Live { states: 7 })
    );
    // 1 + 2 = 3 is cut at depth 1.
    assert_eq!(
        checked(&c, HIT, Limits::DEFAULT.with_depth(1)),
        Ok(Liveness::LimitReached { states: 2 })
    );
    assert_eq!(
        checked(&c, HIT, Limits::DEFAULT.with_depth(0)),
        Ok(Liveness::LimitReached { states: 1 })
    );
}

#[test]
fn a_state_that_reaches_only_cut_states_is_never_reported() {
    // Depth 1: node 1 leads only to 3 and 4, and 4 is cut at depth 3, so
    // node 1 is unproven, though 7, past the cut, has nowhere to go. Node 2
    // reaches 5, which only loops, and 6, which wins: 5 is a proven dead
    // end at depth 2.
    let net = Net::new(
        &[&[1, 2], &[3], &[5, 6], &[4], &[7], &[5], &[], &[]],
        &[None, None, None, None, None, None, Some(End::Hit), None],
    );
    assert_eq!(
        checked(&net, HIT, Limits::DEFAULT.with_depth(3)),
        Ok(Liveness::DeadEnd {
            commands: vec![2, 5],
            states: 7,
            dead: 1,
            cut: 1
        })
    );
    // With no limit, node 1 is a dead end too, and the first.
    assert_eq!(
        checked(&net, HIT, Limits::DEFAULT),
        Ok(Liveness::DeadEnd {
            commands: vec![1],
            states: 8,
            dead: 5,
            cut: 0
        })
    );
}

#[test]
fn a_child_the_state_limit_keeps_out_cuts_its_parent_and_the_rest_go_on() {
    // 0 to 1, with nowhere to go, or 2, which wins at 3.
    let net = Net::new(
        &[&[2, 1], &[], &[3], &[]],
        &[None, None, None, Some(End::Hit)],
    );
    assert_eq!(
        checked(&net, HIT, Limits::DEFAULT),
        Ok(Liveness::DeadEnd {
            commands: vec![1],
            states: 4,
            dead: 1,
            cut: 0
        })
    );
    // Three states: 3 is kept out, so 2 is cut, and 1, expanded after it,
    // is still proven.
    assert_eq!(
        checked(&net, HIT, Limits::DEFAULT.with_states(3)),
        Ok(Liveness::DeadEnd {
            commands: vec![1],
            states: 3,
            dead: 1,
            cut: 1
        })
    );
    // One state: the start is cut, and nothing is proven.
    assert_eq!(
        checked(&net, HIT, Limits::DEFAULT.with_states(0)),
        Ok(Liveness::LimitReached { states: 1 })
    );
}

#[test]
fn a_listed_command_the_game_refuses_is_an_error_with_its_line() {
    let c = Counter {
        refuse_at: Some(3),
        ..Counter::new(1, 20)
    };
    assert_eq!(
        checked(&c, HIT, Limits::DEFAULT),
        Err(SolveError::Refused {
            line: vec![Op::Add2, Op::Add2]
        })
    );
    // `solve` makes 9, the goal, before it expands 5, and stops; the check
    // makes every state, so it finds the refusal at 5.
    let past = Counter {
        refuse_at: Some(5),
        ..Counter::new(1, 9)
    };
    assert!(matches!(
        solve(&past, HIT, Limits::DEFAULT),
        Ok(Solve::Solved { .. })
    ));
    assert_eq!(
        checked(&past, HIT, Limits::DEFAULT),
        Err(SolveError::Refused {
            line: vec![Op::Add2, Op::Add2, Op::Add2]
        })
    );
}

#[test]
fn a_state_that_fails_to_serialize_is_a_hash_error() {
    let c = Counter {
        poison: Some(9),
        ..Counter::new(1, 20)
    };
    assert_eq!(
        check_no_dead_ends(&c, HIT, Limits::DEFAULT),
        Err(SolveError::Hash(HashError("poisoned".to_string())))
    );
}

#[test]
fn every_liveness_counts_its_states() {
    let answers: [Liveness<Op>; 3] = [
        Liveness::Live { states: 1 },
        Liveness::DeadEnd {
            commands: vec![],
            states: 2,
            dead: 1,
            cut: 0,
        },
        Liveness::LimitReached { states: 3 },
    ];
    let states: Vec<u32> = answers.iter().map(Liveness::states).collect();
    assert_eq!(states, [1, 2, 3]);
}

/// A random walled room from 2 × 1 to 4 × 3 inside, with one or two
/// boxes, as many goals and the pusher.
fn random_pusher() -> impl Strategy<Value = Pusher> {
    (4u16..=6, 3u16..=5, 1usize..=2)
        .prop_flat_map(|(w, h, boxes)| {
            let cells = usize::from((w - 2) * (h - 2));
            let order: Vec<usize> = (0..cells).collect();
            (
                Just((w, h, boxes)),
                Just(order.clone()).prop_shuffle(),
                Just(order).prop_shuffle(),
                proptest::collection::vec(proptest::bool::weighted(0.2), cells),
            )
        })
        .prop_map(|((w, h, boxes), places, goals, walls)| {
            let inner = usize::from(w - 2);
            let pos = |i: usize| {
                Pos::new(
                    i32::try_from(i % inner + 1).unwrap(),
                    i32::try_from(i / inner + 1).unwrap(),
                )
            };
            let boxes = boxes.min(places.len() - 1);
            let mut level = Pusher {
                walls: Grid::filled(w, h, true),
                at: pos(places[0]),
                boxes: places[1..=boxes].iter().map(|&i| pos(i)).collect(),
                goals: goals[..boxes].iter().map(|&i| pos(i)).collect(),
                turns: None,
            };
            for (i, wall) in walls.into_iter().enumerate() {
                let p = pos(i);
                let kept = level.at == p || level.boxes.contains(&p) || level.goals.contains(&p);
                *level.walls.get_mut(p).unwrap() = wall && !kept;
            }
            level
        })
}

/// Every state reachable from `start`, breadth first: each with its
/// distance from the start and its children's indexes.
fn every_state(start: &Pusher) -> Vec<(Pusher, u32, Vec<usize>)> {
    let mut states = vec![(start.clone(), 0, Vec::new())];
    let mut i = 0;
    while i < states.len() {
        let (state, distance) = (states[i].0.clone(), states[i].1);
        let mut children = Vec::new();
        for dir in state.legal_commands() {
            let child = replay(&state, &[dir]);
            let at = states.iter().position(|(s, ..)| *s == child);
            children.push(at.unwrap_or_else(|| {
                states.push((child, distance + 1, Vec::new()));
                states.len() - 1
            }));
        }
        states[i].2 = children;
        i += 1;
    }
    states
}

/// Whether every state reachable from `states[from]` is fewer than `depth`
/// commands from the start.
fn all_within(states: &[(Pusher, u32, Vec<usize>)], from: usize, depth: u32) -> bool {
    let mut seen = vec![false; states.len()];
    let mut work = vec![from];
    seen[from] = true;
    while let Some(at) = work.pop() {
        if states[at].1 >= depth {
            return false;
        }
        for &child in &states[at].2 {
            if !seen[child] {
                seen[child] = true;
                work.push(child);
            }
        }
    }
    true
}

/// A depth limit: none, or a few commands.
fn random_depth() -> impl Strategy<Value = u32> {
    prop_oneof![Just(u32::MAX), 0u32..8]
}

proptest! {
    #[test]
    fn a_check_agrees_with_solving_from_every_state(m in random_pusher(), depth in random_depth()) {
        let limits = Limits::DEFAULT.with_depth(depth);
        let answer = check_no_dead_ends(&m, ANY, limits);
        prop_assert_eq!(check_no_dead_ends_keyed(&m, ANY, limits), answer.clone());
        let states = every_state(&m);
        // The oracle: a dead end is a state not finished from which
        // `solve` finds no win. One is proven within the depth limit when
        // every state it reaches is above the limit.
        let dead: Vec<usize> = (0..states.len())
            .filter(|&i| {
                states[i].0.outcome().is_none()
                    && matches!(
                        solve(&states[i].0, ANY, Limits::DEFAULT),
                        Ok(Solve::Exhausted { .. })
                    )
            })
            .collect();
        let proven: Vec<usize> = dead
            .iter()
            .copied()
            .filter(|&i| all_within(&states, i, depth))
            .collect();
        let made = states.iter().filter(|s| s.1 <= depth).count();
        let made = u32::try_from(made).unwrap();
        let cut = states
            .iter()
            .filter(|s| s.1 == depth && s.0.outcome().is_none())
            .count();
        let cut = u32::try_from(cut).unwrap();
        match answer {
            Ok(Liveness::DeadEnd { commands, states: n, dead: d, cut: c }) => {
                prop_assert_eq!(n, made);
                prop_assert_eq!(c, cut);
                prop_assert_eq!(usize::try_from(d).unwrap(), proven.len());
                let end = replay(&m, &commands);
                let at = states.iter().position(|s| s.0 == end).unwrap();
                prop_assert!(proven.contains(&at));
                prop_assert_eq!(end.outcome(), None);
                let exhausted = matches!(solve(&end, ANY, Limits::DEFAULT), Ok(Solve::Exhausted { .. }));
                prop_assert!(exhausted);
                // No shorter line reaches a proven dead end; with nothing
                // cut, the proven ones are all of them.
                let shortest = proven.iter().map(|&i| states[i].1).min().unwrap();
                prop_assert_eq!(u32::try_from(commands.len()).unwrap(), shortest);
                if cut == 0 {
                    prop_assert_eq!(&proven, &dead);
                }
            }
            Ok(Liveness::LimitReached { states: n }) => {
                prop_assert_eq!(n, made);
                prop_assert!(proven.is_empty());
                prop_assert!(cut > 0);
            }
            Ok(Liveness::Live { states: n }) => {
                prop_assert_eq!(usize::try_from(n).unwrap(), states.len());
                prop_assert!(dead.is_empty());
                prop_assert_eq!(cut, 0);
            }
            Err(e) => prop_assert!(false, "{:?}", e),
        }
    }
}
