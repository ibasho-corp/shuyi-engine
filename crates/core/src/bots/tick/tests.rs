use alloc::vec;
use alloc::vec::Vec;

use super::{LookaheadPilot, Pilot, RandomPilot};
use crate::bots::playtest::bot_seed;
use crate::hash::{HashError, StateHash, state_hash};
use crate::tick::{ActionId, Move, SeatInput, TickInput, TickSim};
use crate::toy::{Dot, LEFT, RIGHT, UP};

/// Holding `action` for `steps` steps.
fn hold(action: ActionId, steps: u32) -> Move {
    Move::new(SeatInput::new(vec![action], vec![action], vec![]), steps)
}

/// The moves the fixture's pilots try: left, right, or nothing.
fn moves() -> Vec<Move> {
    vec![
        hold(LEFT, 4),
        hold(RIGHT, 4),
        Move::new(SeatInput::default(), 1),
    ]
}

/// How near the dot is to x 40: the closer, the higher.
fn near_forty(dot: &Dot) -> i64 {
    -i64::from((dot.x - 40).abs())
}

/// `pilot`'s inputs over `steps` steps of a dot from the origin, which
/// they move.
fn inputs(pilot: &mut dyn Pilot<Dot>, steps: u32) -> (Vec<SeatInput>, Dot) {
    let mut dot = Dot::default();
    let given = (0..steps)
        .map(|_| {
            let input = pilot.input(&dot);
            dot.step(&TickInput::one(input.clone()));
            input
        })
        .collect();
    (given, dot)
}

#[test]
fn a_move_presses_once_then_holds_and_a_step_after_it_releases() {
    let right = hold(RIGHT, 3);
    let held = SeatInput::new(vec![], vec![RIGHT], vec![]);
    assert_eq!(right.input_at(0), right.input);
    assert_eq!(right.input_at(2), held);
    assert_eq!(right.input_at(3), SeatInput::default());
    assert_eq!(Move::new(SeatInput::default(), 0).steps, 1);
    let next = SeatInput::new(vec![UP], vec![UP], vec![]).releasing(&[RIGHT, UP]);
    assert_eq!(next.released, vec![RIGHT]);
}

#[test]
fn a_random_pilot_taps_every_few_steps_and_releases_the_tap() {
    let mut pilot = RandomPilot::new(vec![LEFT, RIGHT], 7).with_every(3);
    let (given, _) = inputs(&mut pilot, 7);
    for (step, input) in given.iter().enumerate() {
        assert_eq!(input.pressed.len(), usize::from(step % 3 == 0), "{step}");
        assert_eq!(input.held, Vec::<ActionId>::new());
        assert_eq!(input.released.len(), usize::from(step % 3 == 1), "{step}");
    }
    assert!(
        inputs(&mut RandomPilot::new(vec![], 7), 4)
            .0
            .iter()
            .all(SeatInput::is_empty)
    );
}

#[test]
fn a_pilot_seeded_the_same_gives_the_same_inputs_and_another_seed_others() {
    let taps = |seed| inputs(&mut RandomPilot::new(vec![LEFT, RIGHT, UP], seed), 40).0;
    assert_eq!(taps(bot_seed(1)), taps(bot_seed(1)));
    assert_ne!(taps(bot_seed(1)), taps(bot_seed(2)));
    let look = |seed| {
        let mut pilot = LookaheadPilot::new(moves(), |_: &Dot| 0, seed).with_horizon(4);
        inputs(&mut pilot, 40).0
    };
    // Every move ties, so each decision is drawn with the seed.
    assert_eq!(look(bot_seed(1)), look(bot_seed(1)));
    assert_ne!(look(bot_seed(1)), look(bot_seed(2)));
}

#[test]
fn a_lookahead_pilot_plays_the_best_move_and_reaches_its_goal() {
    let mut pilot = LookaheadPilot::new(moves(), near_forty, 1)
        .with_every(4)
        .with_horizon(12);
    let (given, dot) = inputs(&mut pilot, 120);
    assert_eq!(given[0], hold(RIGHT, 4).input);
    assert!((dot.x - 40).abs() <= 4, "the dot ended at {}", dot.x);
    // A decision every 4 steps, each of 3 moves rolled 12 steps.
    assert_eq!(pilot.units(), 30 * 3 * 12);
}

#[test]
fn a_lookahead_pilot_of_another_seat_steps_its_clones_there() {
    /// The steps seat 1 held an action.
    #[derive(Clone)]
    struct Second(i64);
    impl TickSim for Second {
        type Event = ();
        fn step(&mut self, input: &TickInput) -> Vec<()> {
            self.0 += i64::from(input.seat(1).is_some_and(|s| !s.held.is_empty()));
            Vec::new()
        }
        fn hash(&self) -> Result<StateHash, HashError> {
            state_hash(&self.0)
        }
    }
    let mut pilot = LookaheadPilot::new(moves(), |s: &Second| s.0, 1).with_seat(1);
    assert_eq!(pilot.input(&Second(0)).held.len(), 1);
    // A seat no input holds steps its clones with nothing, and allocates
    // no seats for it.
    let mut far = LookaheadPilot::new(moves(), |s: &Second| s.0, 1).with_seat(usize::MAX);
    far.input(&Second(0));
    assert_eq!(far.units(), 3 * 60);
}
