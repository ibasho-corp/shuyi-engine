use proptest::prelude::*;
use shuyi::core::prelude::{TickInput, TickSim};
use shuyi::prelude::UiAction;
use shuyi::ui::tick::ActionIds;

use super::*;
use crate::rules::tests::{crash, lay, never_err, place, round, tuning};
use crate::rules::{Cell, Offline};

/// The way seat `seat`'s bot rides this move of `round`, seeded `seed`.
fn chosen(round: &Round, seat: usize, seed: u64) -> Dir {
    let input = bot_input(round, seat, &mut SimRng::new(seed));
    let heading = round.rider(seat).map_or(Dir::Right, |r| r.heading);
    match input.pressed[..] {
        [] => heading,
        [action] => (UiAction::from_id(action).and_then(UiAction::dir))
            .unwrap_or_else(|| panic!("{input:?}")),
        _ => panic!("more than one press: {input:?}"),
    }
}

#[test]
fn a_riders_moves_are_on_then_a_turn_either_way_never_back() {
    assert_eq!(moves(Dir::Right), [Dir::Right, Dir::Down, Dir::Up]);
    assert_eq!(moves(Dir::Up), [Dir::Up, Dir::Right, Dir::Left]);
    for dir in Dir::ALL {
        assert!(!moves(dir).contains(&dir.opposite()));
    }
}

#[test]
fn in_open_floor_a_bot_keeps_on_and_presses_nothing() {
    let round = round("##########\n#........#\n#0......1#\n#........#\n##########");
    let mut round = round;
    never_err(&mut round);
    for seed in 0..20 {
        assert!(bot_input(&round, 0, &mut SimRng::new(seed)).is_empty());
    }
}

/// A round of `rows` whose bots never err.
fn sure(rows: &str) -> Round {
    let mut round = round(rows);
    never_err(&mut round);
    round
}

/// Two riders in a room of 5 × 3.
const ROOM: &str = "\
#######
#.....#
#0...1#
#.....#
#######";

#[test]
fn a_bot_turns_from_a_wall_ahead() {
    let mut round = sure(ROOM);
    // Seat 1 heads right, into the wall beside it.
    place(&mut round, 1, Pos::new(5, 2), Dir::Right);
    for seed in 0..20 {
        let way = chosen(&round, 1, seed);
        assert!(matches!(way, Dir::Up | Dir::Down), "{way:?}");
    }
}

#[test]
fn a_bot_picks_the_move_with_more_room() {
    // Seat 0 heads up at a corridor's end: up is a wall, left a pocket of
    // two cells, right the open room.
    let rows = "\
##########
####.....#
#..0.....#
######...#
#1.......#
##########";
    let mut round = sure(rows);
    place(&mut round, 0, Pos::new(3, 2), Dir::Up);
    for seed in 0..50 {
        assert_eq!(chosen(&round, 0, seed), Dir::Right, "seed {seed}");
    }
    // The room counted, up to the look.
    assert_eq!(room(&round, Pos::new(2, 2), 128), 2);
    assert_eq!(room(&round, Pos::new(4, 2), 5), 5);
    // A cell not free has none.
    assert_eq!(room(&round, Pos::new(3, 2), 128), 0);
}

#[test]
fn ties_between_two_turns_are_the_seeds_to_pick() {
    // Heading right at the wall, with as much room up as down.
    let rows = "#######\n#.....#\n#.....#\n#1...0#\n#.....#\n#.....#\n#######";
    let mut round = sure(rows);
    place(&mut round, 0, Pos::new(5, 3), Dir::Right);
    let picks: Vec<Dir> = (0..40).map(|seed| chosen(&round, 0, seed)).collect();
    assert!(
        picks.contains(&Dir::Up) && picks.contains(&Dir::Down),
        "{picks:?}"
    );
    assert!(picks.iter().all(|d| matches!(d, Dir::Up | Dir::Down)));
    // The same seed, the same pick.
    for (seed, &pick) in (0..).zip(&picks) {
        assert_eq!(chosen(&round, 0, seed), pick);
    }
}

#[test]
fn a_bot_never_takes_a_cell_another_head_could_take_too() {
    let mut round = sure(ROOM);
    // Seat 0 heading up from (2, 2); seat 1's head on (3, 1), heading
    // left: it could take (2, 1) or (3, 2), so only left is safe.
    place(&mut round, 0, Pos::new(2, 2), Dir::Up);
    place(&mut round, 1, Pos::new(3, 1), Dir::Left);
    let rider = round.riders()[0];
    assert!(round.is_free(Pos::new(2, 1)));
    assert!(!is_safe(&round, &rider, Pos::new(2, 1)));
    assert!(!is_safe(&round, &rider, Pos::new(3, 2)));
    assert!(is_safe(&round, &rider, Pos::new(1, 2)));
    for seed in 0..20 {
        assert_eq!(chosen(&round, 0, seed), Dir::Left, "seed {seed}");
    }
}

#[test]
fn a_bot_with_no_safe_move_keeps_on_and_a_crashed_one_presses_nothing() {
    let mut round = sure(ROOM);
    for pos in [Pos::new(2, 2), Pos::new(1, 1), Pos::new(1, 3)] {
        lay(&mut round, pos, Cell::Trail(1));
    }
    assert!(bot_input(&round, 0, &mut SimRng::new(1)).is_empty());
    crash(&mut round, 0);
    assert!(bot_input(&round, 0, &mut SimRng::new(1)).is_empty());
    assert!(bot_input(&round, 9, &mut SimRng::new(1)).is_empty());
}

/// The arena of the game's files.
fn files_arena() -> crate::rules::Arena {
    crate::game()
        .data()
        .unwrap_or_else(|e| panic!("{e:?}"))
        .own
        .arena
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    /// Seeded arenas: the game's, ridden by bots for a while from a seed,
    /// then each living bot's choice checked: when any of its moves is
    /// safe, the one it takes is.
    #[test]
    fn a_bot_never_rides_into_a_crash_when_a_safe_move_exists(
        seed in any::<u64>(),
        moves_before in 0u32..300,
    ) {
        let arena = files_arena();
        let mut game = Offline::new(&arena, &tuning(true), seed, 0)
            .unwrap_or_else(|e| panic!("{e}"));
        for _ in 0..moves_before * 4 {
            game.step(&TickInput::default());
        }
        let round = game.round();
        // Between two rounds nobody rides.
        prop_assume!(round.winner().is_none());
        let mut rng = SimRng::new(seed ^ 0x5eed);
        for rider in round.riders().iter().filter(|r| r.riding) {
            let seat = usize::from(rider.seat);
            let any_safe = moves(rider.heading)
                .iter()
                .any(|&d| is_safe(round, rider, rider.pos.step(d)));
            let input = bot_input(round, seat, &mut rng);
            let way = (input.pressed.first().and_then(|&a| UiAction::from_id(a)?.dir())).unwrap_or(rider.heading);
            if any_safe {
                prop_assert!(is_safe(round, rider, rider.pos.step(way)), "seat {seat} rode {way:?}");
            }
        }
    }
}
