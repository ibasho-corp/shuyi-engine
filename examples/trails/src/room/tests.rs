use shuyi::core::prelude::{TickInput, TickSim};

use super::*;
use crate::rules::tests::{arena, crash, tuning};

/// The room of the game's files.
fn trails() -> Trails {
    Trails::load().unwrap_or_else(|e| panic!("{e}"))
}

/// Two riders facing each other across one free cell.
const FACING: &str = "#####\n#0.1#\n#####";

#[test]
fn the_rooms_timings_are_the_tunings() {
    let room = trails();
    // Each const is the file's number: `drift` names any that isn't.
    assert_eq!(drift(room.tuning()), Vec::<String>::new());
    assert_eq!(Trails::SEATS, room.arena().seats());
}

/// A change of one of the tuning's numbers.
type Change = fn(&mut Tuning);

#[test]
fn a_drifted_timing_is_named() {
    let files = *trails().tuning();
    let cases: [(&str, Change); 3] = [
        ("moves_per_second", |t| t.moves_per_second = 20),
        ("max_round_steps", |t| t.max_round_steps += 1),
        ("pause_steps", |t| t.pause_steps -= 1),
    ];
    for (field, change) in cases {
        let mut drifted = files;
        change(&mut drifted);
        let named = drift(&drifted);
        assert_eq!(named.len(), 1, "{field}: {named:?}");
        assert!(named[0].contains(field), "{field}: {named:?}");
        let error = Trails::new(trails().arena().clone(), drifted)
            .expect_err("a room refuses a drifted tuning");
        assert!(error.contains(field), "{error}");
    }
}

#[test]
fn a_room_needs_a_seat_for_each_of_its_seats() {
    let error = Trails::new(arena(FACING), tuning(true)).expect_err("two seats of eight");
    assert!(error.contains("2 seats"), "{error}");
}

#[test]
fn a_round_from_a_seed_is_round_new_from_it() {
    let room = trails();
    for (round, seed) in (1..).zip([0, 1, 7, u64::MAX]) {
        assert_eq!(
            room.new_round(seed, round),
            Round::new(room.arena(), room.tuning(), seed),
            "seed {seed}"
        );
    }
}

#[test]
fn the_bot_through_the_trait_is_the_games_bot() {
    let room = trails();
    let mut round = room.new_round(3, 1);
    let mut rng = SimRng::new(11);
    while Trails::round_winner(&round) == RoundEnd::Going {
        let mut inputs = Vec::new();
        for seat in 0..Trails::SEATS {
            let mut theirs = rng.clone();
            let through = Trails::bot_input(&round, seat, &mut rng);
            assert_eq!(through, bots::bot_input(&round, seat, &mut theirs));
            assert_eq!(rng, theirs, "the same draws");
            inputs.push(through);
        }
        round.step(&TickInput::new(inputs));
        assert!(round.steps() <= Trails::MAX_ROUND_STEPS);
    }
}

#[test]
fn a_round_is_going_then_won_or_drawn() {
    let room = Trails {
        arena: arena(FACING),
        tuning: tuning(true),
    };
    // Both riders take the middle cell: a draw.
    let mut drawn = room.new_round(1, 1);
    assert_eq!(Trails::round_winner(&drawn), RoundEnd::Going);
    assert!(Trails::seat_alive(&drawn, 0) && Trails::seat_alive(&drawn, 1));
    drawn.step(&TickInput::default());
    assert_eq!(Trails::round_winner(&drawn), RoundEnd::Draw);
    assert!(!Trails::seat_alive(&drawn, 0) && !Trails::seat_alive(&drawn, 1));
    // With seat 1 out, seat 0 rides on alone and wins.
    let mut won = room.new_round(1, 1);
    crash(&mut won, 1);
    assert!(!Trails::seat_alive(&won, 1));
    won.step(&TickInput::default());
    assert_eq!(Trails::round_winner(&won), RoundEnd::Won(0));
    // A seat the arena hasn't is never alive.
    assert!(!Trails::seat_alive(&won, 7));
}

#[test]
fn the_rooms_build_is_the_games() {
    assert_eq!(trails().made(), crate::made());
}
