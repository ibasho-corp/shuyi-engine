//! The screens as they declare themselves and as the scene and the state
//! show them: the title and the pause menu as text, the arena's scene of
//! the round, the line of wins and the end of a round over the arena, and
//! what a frame's hash holds.

use shuyi::core::prelude::{Pos, TickSim};
use shuyi::prelude::UiAction;
use trails::rules::Cell;
use trails::screens::{SEAT_COLORS, Stage, scene};

use crate::{at_title, playthrough, stage};

#[test]
fn the_title_and_the_pause_menu_as_text() {
    let mut h = at_title(1);
    insta::assert_snapshot!("title", h.snapshot());
    h.act(UiAction::Confirm);
    h.act(UiAction::Cancel);
    insta::assert_snapshot!("pause", h.snapshot());
}

#[test]
fn every_screen_is_listed_and_declares_its_actions() {
    use UiAction::{Cancel, Confirm, Down, Left, Right, Up};

    let game = trails::game();
    let mut ctx = game.ctx().unwrap_or_else(|e| panic!("{e}"));
    let screens = trails::screens::every(&mut ctx);
    let declared: Vec<(&str, Option<Vec<UiAction>>)> =
        screens.iter().map(|s| (s.name(), s.actions())).collect();
    assert_eq!(
        declared,
        [
            ("title", Some(vec![Confirm, Cancel, Up, Down])),
            ("arena", Some(vec![Up, Down, Left, Right, Cancel])),
            ("online", Some(vec![Up, Down, Left, Right, Confirm, Cancel])),
            ("pause", Some(vec![Up, Down, Confirm, Cancel])),
        ]
    );
}

#[test]
fn the_scene_of_a_new_round_has_the_walls_the_riders_and_their_colours() {
    let mut h = at_title(1);
    h.act(UiAction::Confirm);
    let shown = stage(&h).scene();
    assert_eq!((shown.cells.width(), shown.cells.height()), (64, 36));
    assert_eq!(shown.cells.get(Pos::new(0, 0)), Some(&Cell::Wall));
    assert_eq!(shown.riders.len(), 8);
    assert!(shown.riders.iter().all(|r| r.riding));
    assert_eq!(shown.colors, SEAT_COLORS);
    // As text: walls, floor, and the player's head as `A`, on its spawn.
    let text = shown.to_text();
    let rows: Vec<&str> = text.lines().collect();
    assert_eq!(rows.len(), 36);
    assert_eq!(rows[0], "#".repeat(64));
    let player = shown.riders[0].pos;
    let row = rows[usize::try_from(player.y).unwrap_or(0)];
    let at = usize::try_from(player.x).unwrap_or(0);
    assert_eq!(player, Pos::new(14, 18));
    assert_eq!(&row[at - 1..=at + 1], ".A.", "{row}");
}

#[test]
fn the_scene_follows_the_round_trails_and_crashes() {
    let (h, _) = playthrough();
    let offline = &stage(&h).offline;
    let shown = scene(offline.round());
    let riding: Vec<u8> = (shown.riders.iter().filter(|r| r.riding))
        .map(|r| r.seat)
        .collect();
    let winner = offline.round().winner().flatten();
    assert_eq!(riding, winner.into_iter().collect::<Vec<_>>());
    // The trails cleared on a crash: only the winner's are left.
    let trails: Vec<u8> = (shown.cells.cells().iter())
        .filter_map(|c| match c {
            Cell::Trail(seat) => Some(*seat),
            _ => None,
        })
        .collect();
    assert!(
        trails.iter().all(|&seat| Some(seat) == winner),
        "{trails:?}"
    );
}

#[test]
fn the_end_of_a_round_shows_over_the_arena_and_the_line_holds_the_wins() {
    let (h, _) = playthrough();
    let shot = h.snapshot();
    let offline = &stage(&h).offline;
    let title = match offline.round().winner().flatten() {
        Some(0) => "You win the round!".to_owned(),
        Some(seat) => format!("Seat {seat} wins the round"),
        None => "Nobody wins the round".to_owned(),
    };
    assert!(shot.contains(&title), "{shot}");
    assert!(shot.contains("next round soon"), "{shot}");
    let first = shot.lines().next().unwrap_or_default();
    let you = format!("you {}", offline.wins()[0]);
    assert!(first.contains(&you), "{first}");
    assert!(first.contains("Round 1"), "{first}");
}

#[test]
fn a_frames_hash_is_the_games() {
    let mut h = at_title(1);
    h.act(UiAction::Confirm);
    h.wait(0.5);
    let game = &stage(&h).offline;
    assert_eq!(h.game().state_hash(), game.hash().ok());
    // A test may reach the game to change it (`Screen::as_any_mut`).
    let app = h.app_mut().game_mut().unwrap_or_else(|| panic!("no game"));
    let found = app.screen_mut::<Stage>().map(|stage| stage.seed);
    assert_eq!(found, Some(1));
}

#[test]
fn a_turn_pressed_before_a_step_ran_is_dropped_by_the_pause() {
    let mut h = at_title(1);
    h.act(UiAction::Confirm);
    // Down and Cancel in a frame with no step: the turn waits in the
    // driver, and the pause covers the arena.
    let game = h.app_mut().game_mut().unwrap_or_else(|| panic!("no game"));
    game.act(UiAction::Down);
    game.act(UiAction::Cancel);
    h.frame(&[], 0.0);
    assert_eq!(h.screens(), ["title", "arena", "pause"]);
    h.act(UiAction::Cancel);
    h.wait(0.5);
    let rider = stage(&h).offline.round().riders()[0];
    assert_eq!(rider.heading, shuyi::core::prelude::Dir::Right);
}

#[test]
fn a_round_a_bot_wins_says_its_seat_over_the_arena() {
    // Left alone, the player rides into a wall, and the bots ride on.
    let mut h = at_title(1);
    h.act(UiAction::Confirm);
    for _ in 0..60 * 180 {
        if stage(&h).between_rounds() {
            break;
        }
        h.wait(crate::FRAME);
    }
    let offline = &stage(&h).offline;
    let winner = offline.round().winner().flatten();
    let seat = winner.filter(|&s| s > 0);
    let seat = seat.unwrap_or_else(|| panic!("no bot won: {winner:?}"));
    let shot = h.snapshot();
    assert!(
        shot.contains(&format!("Seat {seat} wins the round")),
        "{shot}"
    );
    assert!(!shot.contains("You win"), "{shot}");
    assert_eq!(offline.wins()[usize::from(seat)], 1);
}
