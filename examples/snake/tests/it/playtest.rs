//! Snake's playtest through the tool contract's `playtest`: the engine's
//! pilots ([`snake::tools::ENTRANTS`]) play 20 runs of a minute each,
//! judged by `playtest.ron`, on any number of threads, and each run's
//! record replays.

use std::fs;

use shuyi::prelude::test::{Found, MedianVerdict, PlaytestReport, RateVerdict};
use shuyi_cli::prelude::{PlaytestInput, PlaytestOutput, ReplayInput, playtest, replay};

use crate::{scratch, tools};

/// The playtest of `input`'s tries, which passed.
fn played(input: &PlaytestInput) -> PlaytestOutput {
    let answer = playtest(&tools(), input);
    assert!(answer.ok, "{answer:?}");
    let mut stages = answer.result.unwrap_or_else(|| panic!("no answer"));
    assert_eq!(stages.len(), 1);
    stages.remove(0)
}

/// `count` tries on `threads` threads.
fn tries(count: u32, threads: u32) -> PlaytestInput {
    let mut input = PlaytestInput::default();
    input.tries = Some(count);
    input.threads = Some(threads);
    input
}

#[test]
fn looking_ahead_eats_more_than_tapping_at_random_in_20_tries() {
    let out = played(&PlaytestInput::default());
    let report: &PlaytestReport = &out.report;
    assert_eq!(report.entrants[0].tries.len(), 20);
    let found: Vec<&Found> = report.checks.iter().map(|j| &j.found).collect();
    // The numbers `playtest.ron`'s comment gives.
    assert_eq!(
        found,
        [
            &Found::Median {
                median: Some(15),
                than: Some(1),
                verdict: MedianVerdict::Pass,
            },
            &Found::Rate {
                successes: 20,
                count: 20,
                verdict: RateVerdict::Within,
                blocked: false,
                interval: Some((84, 100)),
            },
        ]
    );
    assert_eq!(out.entrants[1].summary, ["score median 15", "score max 21"]);
}

#[test]
fn the_report_is_the_same_on_any_number_of_threads() {
    let one = played(&tries(6, 1));
    let three = played(&tries(6, 3));
    assert_eq!(one.report, three.report);
    for (a, b) in one.entrants.iter().zip(&three.entrants) {
        assert_eq!(a.tries, b.tries, "{}", a.name);
    }
}

#[test]
fn each_runs_record_replays_with_no_difference() {
    let out = played(&tries(2, 2));
    let dir = scratch("playtest-replay");
    for (played, judged) in out.entrants.iter().zip(&out.report.entrants) {
        for (kept, tried) in played.tries.iter().zip(&judged.tries) {
            assert_eq!(kept.commands, tried.turns);
            let file = format!("{}-{}.ron", played.name, kept.seed);
            let text = kept
                .record
                .as_deref()
                .unwrap_or_else(|| panic!("no record"));
            fs::write(dir.join(&file), text).unwrap_or_else(|e| panic!("{e}"));
            let answer = replay(&tools(), &dir, &ReplayInput::new(&file));
            assert!(answer.ok, "{file}: {answer:?}");
            let run = &answer.result.unwrap_or_else(|| panic!("no answer")).runs[0];
            assert_eq!(run.outcome, tried.outcome, "{file}");
            assert_eq!(run.steps.len() as u64, u64::from(tried.turns) + 1);
        }
    }
}
