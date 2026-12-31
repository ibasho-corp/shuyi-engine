use std::fmt::Write as _;

use shuyi::core::prelude::SeatInput;

use super::*;

/// No event.
const NOTHING: [Event; 0] = [];

/// A test arena's header, up to its features.
const LEGEND: &str = "(name: \"t\", legend: { '.': \"floor\", '#': \"wall\" }, features: { ";

/// The map of `rows`, a digit the spawn of that seat.
pub(crate) fn map(rows: &str) -> ArenaMap {
    let mut spawns = String::new();
    let mut tiles = String::new();
    for (y, row) in rows.lines().enumerate() {
        for (x, c) in row.chars().enumerate() {
            if let Some(seat) = c.to_digit(10) {
                let _ = write!(spawns, "({x}, {y}): Spawn({seat}), ");
            }
            tiles.push(if c.is_ascii_digit() { '.' } else { c });
        }
        tiles.push('\n');
    }
    let source = format!("{LEGEND}{spawns} }})\n---\n{tiles}");
    grid_map::parse("t.map", &source, &FORMAT, terrain_named).unwrap_or_else(|e| panic!("{e:?}"))
}

/// The arena of `rows`.
pub(crate) fn arena(rows: &str) -> Arena {
    Arena::new(&map(rows)).unwrap_or_else(|e| panic!("{e}"))
}

/// The files' numbers, with trails that stay when `clear` is false.
pub(crate) fn tuning(clear: bool) -> Tuning {
    Tuning {
        moves_per_second: 15,
        max_round_steps: 2700,
        pause_steps: 45,
        clear_on_crash: clear,
        bot_look: 128,
        bot_mistake_per_mille: 30,
    }
}

/// A round of `rows`, trails staying.
pub(crate) fn round(rows: &str) -> Round {
    Round::new(&arena(rows), &tuning(false), 1)
}

/// Puts seat `seat`'s rider on `pos`, heading `heading`.
pub(crate) fn place(round: &mut Round, seat: usize, pos: Pos, heading: Dir) {
    round.riders[seat].pos = pos;
    round.riders[seat].heading = heading;
}

/// Seat `seat`'s rider crashed.
pub(crate) fn crash(round: &mut Round, seat: usize) {
    round.riders[seat].riding = false;
}

/// Lays `cell` on `pos`.
pub(crate) fn lay(round: &mut Round, pos: Pos, cell: Cell) {
    if let Some(at) = round.cells.get_mut(pos) {
        *at = cell;
    }
}

/// The round's bots never err.
pub(crate) fn never_err(round: &mut Round) {
    round.tuning.bot_mistake_per_mille = 0;
}

/// A move's input: each seat's direction pressed, or nothing.
fn presses(seats: &[Option<Dir>]) -> TickInput {
    let seats = seats.iter().map(|dir| dir.map_or_default(press)).collect();
    TickInput::new(seats)
}

/// A move with nothing pressed.
fn idle() -> TickInput {
    TickInput::default()
}

/// Seat `seat`'s rider in `round`.
fn rider(round: &Round, seat: usize) -> Rider {
    *round
        .rider(seat)
        .unwrap_or_else(|| panic!("no seat {seat}"))
}

/// Two riders on one row, facing each other three cells apart.
const FACING: &str = "\
#######
#0...1#
#######";

/// Two riders on one row of a room, facing each other.
const ROOM: &str = "\
##########
#........#
#0......1#
#........#
#........#
##########";

#[test]
fn riders_start_on_their_spawns_facing_the_middle() {
    let round = round(ROOM);
    let [a, b] = [rider(&round, 0), rider(&round, 1)];
    assert_eq!(
        (a.pos, a.heading, a.riding),
        (Pos::new(1, 2), Dir::Right, true)
    );
    assert_eq!(
        (b.pos, b.heading, b.riding),
        (Pos::new(8, 2), Dir::Left, true)
    );
    assert_eq!(round.winner(), None);
    // Towards the middle along the axis it is further from it on.
    let tall = arena("#####\n#0..#\n#...#\n#...#\n#...#\n#..1#\n#####");
    let headings: Vec<Dir> = tall.spawns().iter().map(|s| s.heading).collect();
    assert_eq!(headings, [Dir::Down, Dir::Up]);
}

#[test]
fn each_move_moves_every_rider_one_cell_and_leaves_a_trail() {
    let mut round = round(ROOM);
    let events = round.step(&idle());
    assert!(events.is_empty(), "{events:?}");
    assert_eq!(rider(&round, 0).pos, Pos::new(2, 2));
    assert_eq!(rider(&round, 1).pos, Pos::new(7, 2));
    assert_eq!(round.cell(Pos::new(1, 2)), Cell::Trail(0));
    assert_eq!(round.cell(Pos::new(8, 2)), Cell::Trail(1));
    assert_eq!(round.steps(), 1);
}

#[test]
fn a_press_turns_the_rider_and_a_press_straight_back_is_ignored() {
    let mut round = round(ROOM);
    round.step(&presses(&[Some(Dir::Down), Some(Dir::Right)]));
    // Seat 0 turned down; seat 1, heading left, kept on.
    assert_eq!(
        (rider(&round, 0).pos, rider(&round, 0).heading),
        (Pos::new(1, 3), Dir::Down)
    );
    assert_eq!(
        (rider(&round, 1).pos, rider(&round, 1).heading),
        (Pos::new(7, 2), Dir::Left)
    );
}

#[test]
fn of_two_presses_in_a_move_the_last_wins_unless_it_is_straight_back() {
    let mut round = round(ROOM);
    let both = |a: Dir, b: Dir| {
        let seat = SeatInput::new(vec![action_of(a), action_of(b)], Vec::new(), Vec::new());
        TickInput::new(vec![seat])
    };
    round.step(&both(Dir::Up, Dir::Down));
    assert_eq!(rider(&round, 0).heading, Dir::Down);
    // Heading down: up is straight back, so right stands.
    round.step(&both(Dir::Right, Dir::Up));
    assert_eq!(rider(&round, 0).heading, Dir::Right);
}

#[test]
fn a_rider_crashes_on_a_wall() {
    let mut round = round(ROOM);
    round.step(&presses(&[Some(Dir::Up)]));
    let events = round.step(&presses(&[Some(Dir::Up)]));
    assert_eq!(events[0], Event::Crashed { seat: 0 });
    let crashed = rider(&round, 0);
    // It stays where it was.
    assert_eq!((crashed.pos, crashed.riding), (Pos::new(1, 1), false));
    // One rider is left: it wins.
    assert_eq!(events[1], Event::RoundOver { winner: Some(1) });
    assert_eq!(round.winner(), Some(Some(1)));
    assert_eq!(
        (round.riding(0), round.riding(1), round.riding(2)),
        (false, true, false)
    );
}

#[test]
fn a_rider_crashes_on_another_riders_trail() {
    let mut round = round(ROOM);
    // Seat 1's trail across seat 0's way.
    if let Some(cell) = round.cells.get_mut(Pos::new(2, 2)) {
        *cell = Cell::Trail(1);
    }
    let events = round.step(&idle());
    assert_eq!(
        events,
        [
            Event::Crashed { seat: 0 },
            Event::RoundOver { winner: Some(1) }
        ]
    );
}

#[test]
fn a_rider_crashes_on_its_own_trail() {
    let mut round = round(ROOM);
    for dir in [None, Some(Dir::Down), Some(Dir::Left)] {
        assert_eq!(round.step(&presses(&[dir])), NOTHING);
    }
    // Up, onto the cell it came from.
    let events = round.step(&presses(&[Some(Dir::Up)]));
    assert_eq!(events[0], Event::Crashed { seat: 0 });
    assert_eq!(round.cell(Pos::new(1, 2)), Cell::Trail(0));
}

#[test]
fn a_rider_crashes_on_another_riders_head() {
    let mut round = round(ROOM);
    // Seat 1's head just ahead of seat 0, heading the same way: seat 0
    // rides onto where it was.
    round.riders[1].pos = Pos::new(2, 2);
    round.riders[1].heading = Dir::Right;
    let events = round.step(&idle());
    assert_eq!(
        events,
        [
            Event::Crashed { seat: 0 },
            Event::RoundOver { winner: Some(1) }
        ]
    );
    assert_eq!(rider(&round, 1).pos, Pos::new(3, 2));
}

#[test]
fn two_riders_into_one_cell_both_crash_and_nobody_wins() {
    let mut round = round(FACING);
    assert_eq!(round.step(&idle()), NOTHING);
    // On (2, 1) and (4, 1), both heading for (3, 1).
    let events = round.step(&idle());
    assert_eq!(
        events,
        [
            Event::Crashed { seat: 0 },
            Event::Crashed { seat: 1 },
            Event::RoundOver { winner: None },
        ]
    );
    assert_eq!(round.winner(), Some(None));
}

#[test]
fn two_riders_that_swap_cells_head_on_both_crash() {
    let mut round = round("######\n#0..1#\n######");
    assert_eq!(round.step(&idle()), NOTHING);
    // On (2, 1) and (3, 1): each heads for the other's cell.
    let events = round.step(&idle());
    assert_eq!(
        events,
        [
            Event::Crashed { seat: 0 },
            Event::Crashed { seat: 1 },
            Event::RoundOver { winner: None },
        ]
    );
    assert_eq!(rider(&round, 0).pos, Pos::new(2, 1));
    assert_eq!(rider(&round, 1).pos, Pos::new(3, 1));
}

#[test]
fn a_crashed_riders_trail_vanishes_when_the_tuning_says_so() {
    let rows = "##########\n#0.......#\n#........#\n#.......1#\n#....2...#\n##########";
    for clear in [true, false] {
        let mut round = Round::new(&arena(rows), &tuning(clear), 1);
        round.step(&idle());
        round.step(&presses(&[Some(Dir::Up)]));
        assert!(!round.riding(0));
        let trail = round.cell(Pos::new(1, 1));
        let want = if clear { Cell::Floor } else { Cell::Trail(0) };
        assert_eq!(trail, want, "clear_on_crash: {clear}");
        // The others' trails stay.
        assert_eq!(round.cell(Pos::new(8, 3)), Cell::Trail(1));
        // Two still ride: the round goes on.
        assert_eq!(round.winner(), None);
    }
}

#[test]
fn a_round_ends_in_a_draw_at_its_most_moves() {
    let mut tuning = tuning(true);
    tuning.max_round_steps = 3;
    let mut round = Round::new(&arena(ROOM), &tuning, 1);
    // Two moves towards each other, and a third side by side.
    assert_eq!(round.step(&idle()), NOTHING);
    assert_eq!(round.step(&idle()), NOTHING);
    let events = round.step(&idle());
    assert_eq!(events, [Event::RoundOver { winner: None }]);
    assert_eq!(round.winner(), Some(None));
    // Over, it moves no more.
    let at = round.hash();
    assert_eq!(round.step(&idle()), NOTHING);
    assert_eq!(round.hash(), at);
}

#[test]
fn the_hash_follows_the_cells_the_riders_and_the_moves() {
    let a = round(ROOM);
    let mut b = round(ROOM);
    assert_eq!(a.hash(), b.hash());
    b.step(&idle());
    assert_ne!(a.hash(), b.hash());
    let mut c = round(ROOM);
    if let Some(cell) = c.cells.get_mut(Pos::new(4, 4)) {
        *cell = Cell::Trail(0);
    }
    assert_ne!(a.hash(), c.hash());
    assert_ne!(a.hash(), Round::new(&arena(ROOM), &tuning(false), 2).hash());
}

#[test]
fn a_tuning_must_move_a_divisor_of_60_times_a_second() {
    for mps in [5, 6, 10, 12, 15, 20, 30, 60] {
        let mut t = tuning(true);
        t.moves_per_second = mps;
        assert_eq!(t.check(), Ok(()), "{mps}");
        assert_eq!(t.steps_per_move() * mps, 60);
    }
    for mps in [0, 7, 45, 120] {
        let mut t = tuning(true);
        t.moves_per_second = mps;
        let error = t.check().unwrap_err();
        assert!(
            error.starts_with(&format!("moves_per_second is {mps}")),
            "{error}"
        );
        let refused = Offline::new(&arena(ROOM), &t, 1, 1).unwrap_err();
        assert_eq!(refused, error);
    }
    let mut t = tuning(true);
    t.max_round_steps = 0;
    assert!(t.check().is_err());
    t.max_round_steps = 1;
    // A bot may err every move, and no more.
    t.bot_mistake_per_mille = 1000;
    assert_eq!(t.check(), Ok(()));
    t.bot_mistake_per_mille = 1001;
    assert!(t.check().is_err());
}

#[test]
fn a_spawn_faces_the_middle_along_its_further_axis_across_on_a_tie() {
    // On the middle column of 5, one row above the middle of 4: down.
    assert_eq!(inwards(Pos::new(2, 1), 5, 4), Dir::Down);
    // One column left of the middle of 4, one row above that of 6: as far
    // either way, so across.
    assert_eq!(inwards(Pos::new(1, 2), 4, 6), Dir::Right);
    assert_eq!(inwards(Pos::new(2, 3), 4, 6), Dir::Left);
    assert_eq!(inwards(Pos::new(1, 4), 3, 6), Dir::Up);
}

#[test]
fn a_round_keeps_the_seed_it_was_made_with() {
    let made = Round::new(&arena(ROOM), &tuning(true), 0x5eed_0123_4567);
    assert_eq!(made.seed(), 0x5eed_0123_4567);
}

#[test]
fn an_arena_needs_a_spawn_for_each_seat_on_floor_and_to_fit() {
    let error = |rows: &str| Arena::new(&map(rows)).unwrap_err();
    assert!(error("#####\n#0..#\n#####").contains("1 spawns"));
    assert!(error("######\n#0..2#\n######").contains("seat 1 has none"));
    // Facing the wall next to it.
    assert!(error("#####\n#0#1#\n#####").contains("needs floor"));
    // Too tall for the screen.
    let tall = format!("#####\n#0..#\n{}#..1#\n#####", "#...#\n".repeat(33));
    assert!(error(&tall).contains("fit the screen"), "{}", error(&tall));
    // Too wide for the format itself.
    let wide = format!(
        "{}\n#0{}1#\n{}",
        "#".repeat(66),
        ".".repeat(62),
        "#".repeat(66)
    );
    let refused: Result<ArenaMap, _> = grid_map::parse(
        "t.map",
        &format!("{LEGEND} }})\n---\n{wide}\n"),
        &FORMAT,
        terrain_named,
    );
    assert!(refused.is_err());
    let nine = "############\n#0.2.4.6.8.#\n#1.3.5.7...#\n############";
    assert!(error(nine).contains("9 spawns"));
}

#[test]
fn the_direction_actions_map_both_ways() {
    for dir in Dir::ALL {
        assert_eq!(dir_of(action_of(dir)), Some(dir));
    }
    assert_eq!(dir_of(UiAction::Confirm.id()), None);
}

/// Offline rounds of `rows` with one player, seeded 1.
fn offline(rows: &str) -> Offline {
    Offline::new(&arena(rows), &tuning(true), 1, 1).unwrap_or_else(|e| panic!("{e}"))
}

/// A platform step's input: seat 0 pressing `dir`, or nothing.
fn seat0(dir: Option<Dir>) -> TickInput {
    TickInput::one(dir.map_or_default(press))
}

#[test]
fn offline_moves_every_fourth_step_at_15_moves_a_second_and_says_the_round_started() {
    let mut game = offline(ROOM);
    assert_eq!(game.step(&idle()), [Event::RoundStart { round: 1 }]);
    for _ in 0..2 {
        assert_eq!(game.step(&idle()), NOTHING);
    }
    assert_eq!(game.round().steps(), 0);
    game.step(&idle());
    assert_eq!(game.round().steps(), 1);
    for _ in 0..4 {
        game.step(&idle());
    }
    assert_eq!((game.round().steps(), game.steps()), (2, 8));
}

#[test]
fn a_press_between_two_moves_turns_at_the_next_never_lost_and_never_twice() {
    let mut game = offline(ROOM);
    game.step(&idle());
    // Pressed on the second step, a move's wait.
    game.step(&seat0(Some(Dir::Down)));
    assert_eq!(game.latched(0), Some(Dir::Down));
    game.step(&idle());
    assert_eq!(rider(game.round(), 0).heading, Dir::Right);
    game.step(&idle());
    // The move took it, once.
    assert_eq!(rider(game.round(), 0).heading, Dir::Down);
    assert_eq!(game.latched(0), None);
    assert_eq!(rider(game.round(), 0).pos, Pos::new(1, 3));
    // Pressed on the step of a move itself: that move takes it.
    for _ in 0..3 {
        game.step(&idle());
    }
    game.step(&seat0(Some(Dir::Right)));
    assert_eq!(rider(game.round(), 0).pos, Pos::new(2, 3));
}

#[test]
fn offline_holds_the_last_turn_pressed_but_never_one_straight_back() {
    let mut game = offline(ROOM);
    game.step(&seat0(Some(Dir::Up)));
    game.step(&seat0(Some(Dir::Down)));
    // Left is straight back from right: it doesn't replace down.
    game.step(&seat0(Some(Dir::Left)));
    assert_eq!(game.latched(0), Some(Dir::Down));
    game.step(&idle());
    assert_eq!(rider(game.round(), 0).heading, Dir::Down);
}

#[test]
fn offline_counts_a_win_pauses_then_starts_the_next_round() {
    // Seat 0, the player, rides into the wall at its second move.
    let mut game = offline(ROOM);
    let mut events = Vec::new();
    let mut steps = 0;
    while game.pause().is_none() {
        events.extend(game.step(&seat0(Some(Dir::Up))));
        steps += 1;
    }
    assert_eq!(steps, 8);
    assert!(
        events.contains(&Event::RoundOver { winner: Some(1) }),
        "{events:?}"
    );
    assert_eq!(game.wins(), [0, 1]);
    assert_eq!(game.pause(), Some(45));
    // 45 moves of pause, then the next round on the move after.
    for _ in 0..45 * 4 {
        assert_eq!(game.step(&seat0(Some(Dir::Up))), NOTHING);
    }
    assert_eq!((game.number(), game.round().steps()), (1, 2));
    for _ in 0..3 {
        game.step(&idle());
    }
    assert_eq!(game.step(&idle()), [Event::RoundStart { round: 2 }]);
    assert_eq!((game.number(), game.pause()), (2, None));
    let first = rider(game.round(), 0);
    assert_eq!((first.pos, first.riding), (Pos::new(1, 2), true));
    // Its seed was drawn from the game's luck: not the first round's.
    assert_eq!(game.wins(), [0, 1]);
}

#[test]
fn offline_with_no_players_is_all_bots_and_the_same_seed_plays_the_same() {
    let play = |seed| {
        let mut game =
            Offline::new(&arena(ROOM), &tuning(true), seed, 0).unwrap_or_else(|e| panic!("{e}"));
        let hashes: Vec<_> = (0..400)
            .map(|_| {
                // A press of seat 0 does nothing: it is a bot.
                game.step(&seat0(Some(Dir::Up)));
                game.hash().unwrap()
            })
            .collect();
        (hashes, game.players(), game.wins().to_vec())
    };
    let (a, players, _) = play(3);
    assert_eq!(players, 0);
    assert_eq!(a, play(3).0);
    assert_ne!(a, play(4).0);
}
