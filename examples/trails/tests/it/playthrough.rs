//! A round of seed 1 through actions only: from the title, the player
//! riding until the round is over, its record replayed through
//! [`Offline`], the end of the round over the arena, and the next round
//! starting on its own.

use shuyi::core::prelude::{TickSim, tick::replay};
use shuyi::prelude::UiAction;
use trails::rules::{Event, Offline};
use trails::screens::{CRASH, PLAYERS, START};

use crate::{FRAME, playthrough, stage};

#[test]
fn a_round_is_ridden_to_its_end_and_the_next_starts_on_its_own() {
    let (mut h, record) = playthrough();
    let run = stage(&h);
    let game = &run.offline;
    assert_eq!((run.seed, game.number()), (1, 1));
    let winner = game.round().winner().unwrap_or_else(|| panic!("not over"));
    // Seven crashed, or all eight.
    let crashed = run
        .events
        .iter()
        .filter(|e| matches!(e, Event::Crashed { .. }))
        .count();
    assert_eq!(
        crashed,
        if winner.is_some() { 7 } else { 8 },
        "{:?}",
        run.events
    );
    assert_eq!(
        run.events.last(),
        Some(&Event::RoundOver { winner }),
        "{:?}",
        run.events
    );
    let total: u32 = game.wins().iter().sum();
    assert_eq!(total, u32::from(winner.is_some()));
    // One step of the record for each step of the rules.
    assert_eq!(record.len(), game.steps());
    assert_eq!(record.seed(), 1);
    // Each crash was heard, and the round's start.
    let sounds = h.sounds();
    let count = |id: &str| sounds.iter().filter(|s| s.as_str() == id).count();
    assert_eq!((count(CRASH), count(START)), (crashed, 1), "{sounds:?}");

    // The pause: three seconds, then round 2 on its own.
    h.wait(2.9);
    assert!(stage(&h).between_rounds());
    h.wait(0.2);
    let next = &stage(&h).offline;
    assert_eq!((next.number(), next.pause()), (2, None));
    assert_eq!(stage(&h).events, [Event::RoundStart { round: 2 }]);
    assert!(next.round().riders().iter().all(|r| r.riding));
    assert_eq!(h.screens(), ["title", "arena"]);
}

#[test]
fn the_record_of_a_played_round_replays_to_the_same_hash_through_offline() {
    let (h, record) = playthrough();
    let own = trails::game()
        .data()
        .unwrap_or_else(|e| panic!("{e:?}"))
        .own;
    let mut offline = Offline::new(&own.arena, &own.tuning, record.seed(), PLAYERS)
        .unwrap_or_else(|e| panic!("{e}"));
    let hashes = replay(&mut offline, &record, &trails::made()).unwrap_or_else(|e| panic!("{e}"));
    let played = &stage(&h).offline;
    assert_eq!(hashes.last().copied(), Some(played.hash()));
    assert_eq!(offline.wins(), played.wins());
}

/// Writes the golden test's record (`tests/golden.rs`) from the
/// playthrough.
#[test]
#[ignore = "writes tests/records/round-1.ron"]
fn write_the_golden_record() {
    let (_, record) = playthrough();
    // One run of steps a line.
    let config = shuyi_assets::ron::pretty_config().depth_limit(2);
    let text =
        shuyi_assets::ron::to_string_pretty(&record, config).unwrap_or_else(|e| panic!("{e}"));
    let path = crate::root().join("tests/records/round-1.ron");
    std::fs::write(&path, text + "\n").unwrap_or_else(|e| panic!("{}: {e}", path.display()));
}

#[test]
fn the_golden_record_is_the_playthroughs() {
    let (_, record) = playthrough();
    let text = include_str!("../records/round-1.ron");
    let checked_in: shuyi::core::prelude::TickRecord =
        ron::from_str(text).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        checked_in.runs(),
        record.runs(),
        "run `cargo test -p trails --test it -- --ignored write_the_golden_record`"
    );
}

#[test]
fn cancel_pauses_the_game_and_the_menu_resumes_it_or_goes_back_to_the_title() {
    let mut h = crate::at_title(1);
    h.act(UiAction::Confirm);
    h.wait(0.5);
    h.act(UiAction::Cancel);
    assert_eq!(h.screens(), ["title", "arena", "pause"]);
    // Paused, the riders wait.
    let steps = stage(&h).offline.steps();
    h.wait(1.0);
    assert_eq!(stage(&h).offline.steps(), steps);
    // A turn pressed in the menu moves its focus, not the rider.
    h.act(UiAction::Down);
    h.act(UiAction::Up);
    h.act(UiAction::Confirm);
    assert_eq!(h.screens(), ["title", "arena"]);
    assert_eq!(stage(&h).offline.latched(0), None);
    h.wait(0.1);
    assert!(stage(&h).offline.steps() > steps);
    // Down to "Back to the title".
    h.act(UiAction::Cancel);
    h.act(UiAction::Down);
    h.act(UiAction::Confirm);
    assert_eq!(h.screens(), ["title"]);
}

#[test]
fn cancel_between_two_rounds_goes_back_to_the_title() {
    let (mut h, _) = playthrough();
    h.wait(FRAME);
    h.act(UiAction::Cancel);
    assert_eq!(h.screens(), ["title"]);
    // A new game from the title: the next seed's, round 1.
    h.act(UiAction::Confirm);
    let again = stage(&h);
    assert_eq!((again.seed, again.offline.number()), (2, 1));
    assert_eq!(again.offline.wins(), [0; 8]);
}

#[test]
fn cancel_in_the_frame_that_starts_the_next_round_still_leaves_for_the_title() {
    // The frames from the end of round 1 to the start of round 2.
    let (mut h, _) = playthrough();
    let mut frames = 0;
    while stage(&h).offline.number() == 1 {
        h.wait(FRAME);
        frames += 1;
        assert!(frames < 60 * 10, "round 2 never started");
    }
    // Again, Cancel pressed in the frame whose step starts round 2: the
    // end of round 1 was on screen, so it leaves for the title.
    let (mut h, _) = playthrough();
    for _ in 1..frames {
        h.wait(FRAME);
    }
    assert!(stage(&h).between_rounds());
    h.keys("Backspace");
    assert_eq!(h.screens(), ["title"]);
}

#[test]
fn a_game_back_from_a_suspend_waits_in_the_pause_menu() {
    use shuyi::prelude::SystemEvent;

    let mut h = crate::at_title(1);
    h.act(UiAction::Confirm);
    h.wait(0.2);
    h.system(SystemEvent::Suspend);
    h.system(SystemEvent::Resume);
    h.wait(0.1);
    assert_eq!(h.screens(), ["title", "arena", "pause"]);
}
