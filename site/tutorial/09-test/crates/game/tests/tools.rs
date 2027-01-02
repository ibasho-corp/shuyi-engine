//! The game through its tools (the tool contract): a bot that solves level
//! 1, a replay, what a program reads of the scene and a frame kept in the
//! repository. Key names here are the Harness's test-script names, input
//! to a test, not game code.

use std::path::Path;

use game::level;
use game::rules::{Command, Puzzle};
use game::tools::{LevelRecord, LineBot};
use shuyi::core::Dir;
use shuyi::core::bots::play;
use shuyi_cli::contract::playtest::{PlaytestInput, playtest};
use shuyi_cli::contract::replay::replay_text;
use shuyi_cli::contract::run::{RunInput, keys, scene};

// ANCHOR: test_bot
/// The level solver proves every level winnable, and the line it finds
/// wins it.
#[test]
fn every_level_is_proved_winnable_and_its_line_wins_it() {
    let bundle = game::game().bundle();
    for (n, file) in level::read_all(&bundle).unwrap().iter().enumerate() {
        let mut puzzle = Puzzle::new(file).unwrap();
        let mut bot = LineBot::new(&puzzle).unwrap_or_else(|e| panic!("level {}: {e}", n + 1));
        let report = play(&mut puzzle, &mut [((), &mut bot)], 500).unwrap();
        assert!(report.outcome.is_some(), "level {}", n + 1);
    }
}

#[test]
fn the_playtest_tool_wins_level_one() {
    let mut input = PlaytestInput::default();
    input.tries = Some(3);
    let answer = playtest(&game::stages::tools(), &input);
    assert!(answer.ok, "{answer:?}");
    let line = &answer.result.as_ref().unwrap()[0].entrants[0];
    assert_eq!(line.outcomes.get("Won"), Some(&3), "{line:?}");
}
// ANCHOR_END: test_bot

// ANCHOR: test_replay
#[test]
fn a_record_replays_with_a_hash_at_every_step() {
    let record = LevelRecord {
        level: 0,
        commands: vec![Command::Step(Dir::Right), Command::Step(Dir::Right)],
        made: Some(game::made()),
    };
    let text = ron::to_string(&record).unwrap();
    let answer = replay_text(&game::stages::tools(), "one.ron", &text);
    assert!(answer.ok, "{answer:?}");
}
// ANCHOR_END: test_replay

// ANCHOR: test_scene
#[test]
fn the_scene_says_the_moves_and_whether_it_is_won() {
    let tools = game::stages::tools();
    let mut input = RunInput::default();
    input.script = keys("Enter Enter Right");
    let answer = scene(&tools, &input);
    let data = &answer.result.as_ref().unwrap().scene.as_ref().unwrap().data;
    assert_eq!(data["moves"], 1, "{data}");
    assert_eq!(data["won"], false, "{data}");
    input.script = keys("Enter Enter Right Right");
    let answer = scene(&tools, &input);
    let data = &answer.result.as_ref().unwrap().scene.as_ref().unwrap().data;
    assert_eq!(data["moves"], 2, "{data}");
    assert_eq!(data["won"], true, "{data}");
}
// ANCHOR_END: test_scene

// ANCHOR: test_frame
/// Compares the first level's frame with the file kept beside this test;
/// `UPDATE_FRAMES=1` writes it, to read before keeping it.
#[test]
fn the_first_level_looks_as_it_did() {
    let mut h = game::game().harness();
    h.keys("Enter Enter");
    let frame = h.snapshot();
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/frames/level1.txt");
    if std::env::var_os("UPDATE_FRAMES").is_some() {
        std::fs::write(&file, &frame).unwrap();
    }
    let kept = std::fs::read_to_string(&file).unwrap().replace('\r', "");
    assert_eq!(frame, kept);
}
// ANCHOR_END: test_frame
