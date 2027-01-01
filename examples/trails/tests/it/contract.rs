//! The tool contract on Trails: `check` and `check --target all` on its
//! files, `scene` with the data an agent asks for, and `replay` on the
//! playthrough's record, as `cargo shuyi <op>` runs them in its tool
//! program.

use std::fs;

use shuyi::core::prelude::TickSim;
use shuyi_cli::prelude::serde_json::json;
use shuyi_cli::prelude::{
    CheckInput, Project, ReplayInput, RunInput, check, keys, replay, scene, targets,
};

use crate::{playthrough, root, scratch, tools};

#[test]
fn check_finds_no_error_and_checks_the_text_against_the_font() {
    let answer = check(&tools(), &CheckInput::default());
    assert!(answer.ok, "{answer:?}");
    assert!(answer.limits.is_empty(), "{:?}", answer.limits);
    // Every screen it lists was drawn, and none panicked.
    let warnings = &answer.result.as_ref().unwrap().warnings;
    assert!(warnings.is_empty(), "{warnings:?}");
}

#[test]
fn every_target_it_lists_fits_its_controls_and_its_one_bit_look() {
    let project = Project::load(root()).unwrap_or_else(|e| panic!("{e}"));
    let mut input = CheckInput::default();
    input.target = Some("all".to_owned());
    let answer = targets(&project.config, &project.root, &input, Some(&tools()));
    assert!(answer.ok, "{answer:?}");
    let limits = answer.limits.join("\n");
    assert!(!limits.contains("controls aren't"), "{limits}");
    assert!(!limits.contains("patterns weren't"), "{limits}");
    let ids = (project.config.targets.keys()).map(String::as_str);
    assert_eq!(
        ids.collect::<Vec<_>>(),
        ["desktop", "playdate", "steam-deck", "web"]
    );
}

#[test]
fn the_scene_has_the_round_the_wins_and_the_riders() {
    let mut input = RunInput::default();
    input.script = keys("Enter");
    let answer = scene(&tools(), &input);
    assert!(answer.ok, "{answer:?}");
    let out = answer.result.unwrap_or_else(|| panic!("no answer"));
    let shown = out.scene.unwrap_or_else(|| panic!("no scene"));
    let data = &shown.data;
    assert_eq!(
        (&data["round"], &data["over"], &data["wins"]),
        (&json!(1), &json!(false), &json!([0, 0, 0, 0, 0, 0, 0, 0]))
    );
    assert_eq!(data["riders"].as_array().map(Vec::len), Some(8));
    assert!(shown.text.starts_with(&"#".repeat(64)), "{}", shown.text);
    assert!(shown.text.contains('A'), "{}", shown.text);
}

#[test]
fn the_playthroughs_record_replays_a_step_per_tick_with_no_difference() {
    let (h, record) = playthrough();
    let dir = scratch("replay");
    let file = dir.join("round-1.ron");
    let text = ron::to_string(&record).unwrap_or_else(|e| panic!("{e}"));
    fs::write(&file, text).unwrap_or_else(|e| panic!("{e}"));
    let answer = replay(&tools(), &dir, &ReplayInput::new("round-1.ron"));
    assert!(answer.ok, "{answer:?}");
    let out = answer.result.unwrap_or_else(|| panic!("no answer"));
    assert_eq!(out.first_difference, None);
    let run = &out.runs[0];
    // Step 0, then one per tick.
    assert_eq!(run.steps.len() as u64, record.len() + 1);
    assert_eq!(run.steps[0].command, None);
    assert!(
        run.steps.iter().any(|s| s
            .command
            .as_deref()
            .is_some_and(|c| c.starts_with("pressed"))),
        "no turn in the replay"
    );
    // The tool's replay ends where the game that made the record did: the
    // same hash, the same wins.
    let played = &crate::stage(&h).offline;
    let last = run.steps.last().map(|s| s.hash.as_str());
    assert_eq!(last, Some(played.hash().unwrap().to_string().as_str()));
    assert_eq!(
        run.outcome.as_deref(),
        Some(format!("{:?}", played.wins()).as_str())
    );
    assert_eq!(run.made.as_ref(), Some(&trails::made()));
}
