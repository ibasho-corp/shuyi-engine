//! Trails' golden tables (ticket 2116's form): `tests/golden/trails.ron`,
//! eight bots playing ten rounds of [`Offline`] from seed 1, each round's
//! end and the game's hash there; and `tests/golden/record.ron`, a
//! checked-in record replayed as `shuyi replay` replays it. CI checks it natively on x64 and ARM64
//! (`test`) and on wasm32 under wasmtime (`determinism`), so the bots and
//! the rules play the same everywhere.
//!
//! The record, `tests/records/round-1.ron`, is the playthrough's
//! (`tests/it/main.rs`): seed 1 from the title, the player riding until
//! the first round is over. `cargo test -p trails --test it -- --ignored
//! write_the_golden_record` writes it again. It and the table are read
//! with `include_str!`.

use shuyi::core::prelude::{TickInput, TickSim};
use shuyi_cli::prelude::{GameTools, Record};
use trails::rules::{Event, Offline};

/// The checked-in record.
const RECORD: &str = "tests/records/round-1.ron";

#[test]
fn golden_eight_bots_play_ten_rounds() {
    let mut golden = shuyi_assets::golden!("tests/golden/trails.ron");
    let own = trails::game()
        .data()
        .unwrap_or_else(|e| panic!("{e:?}"))
        .own;
    let mut game = Offline::new(&own.arena, &own.tuning, 1, 0).unwrap_or_else(|e| panic!("{e}"));
    let mut rounds = 0;
    while rounds < 10 {
        for event in game.step(&TickInput::default()) {
            if let Event::RoundOver { winner } = event {
                rounds += 1;
                let moves = game.round().steps();
                let line = format!("{winner:?} after {moves} moves, {}", game.hash().unwrap());
                golden.check(format!("round {rounds:02}"), line);
            }
        }
        assert!(game.steps() < 2_000_000, "ten rounds never ended");
    }
    golden.check("wins", format!("{:?}", game.wins()));
    golden.check("steps", game.steps());
    golden.assert();
}

#[test]
fn golden_the_records_steps_give_their_hashes() {
    let mut golden = shuyi_assets::golden!("tests/golden/record.ron");
    let record = Record {
        file: RECORD.to_owned(),
        text: include_str!("records/round-1.ron").to_owned(),
    };
    let run = trails::tools::tools()
        .replay(&record)
        .unwrap_or_else(|e| panic!("{e}"));
    // Every second's step, and the last.
    let last = run.steps.len().saturating_sub(1);
    for (n, step) in run.steps.iter().enumerate() {
        if n % 60 == 0 || n == last {
            golden.check(format!("record step {:04}", step.step), &step.hash);
        }
    }
    let outcome = run
        .outcome
        .unwrap_or_else(|| panic!("{RECORD}'s run has no outcome"));
    golden.check("record outcome", outcome);
    golden.assert();
}
