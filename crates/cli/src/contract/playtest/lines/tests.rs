//! A plan's own lines of the report, on the fake game.

use std::fs;
use std::sync::{Arc, Mutex};

use shuyi_core::bots::playtest::Tries;

use super::super::*;
use crate::contract::fake::{Fake, FakePlaytest};

/// The fake with `stages` and, if `note`, that note and its table.
fn fake(stages: &[&str], note: Option<&'static str>) -> Fake {
    Fake {
        playtest: Ok(FakePlaytest {
            stages: stages.iter().map(|s| (*s).to_owned()).collect(),
            note,
            ..FakePlaytest::default()
        }),
        ..Fake::default()
    }
}

/// Three tries of every entrant, on every stage.
fn input(threads: Option<u32>) -> PlaytestInput {
    PlaytestInput {
        tries: Some(3),
        threads,
        every_stage: true,
        no_history: true,
        ..PlaytestInput::default()
    }
}

/// `game`'s stages played, their times zeroed, which change with the
/// machine.
fn outputs(game: &Fake, threads: Option<u32>) -> Vec<PlaytestOutput> {
    let answer = playtest(game, &input(threads));
    let mut outputs = answer.result.unwrap();
    for output in &mut outputs {
        for played in &mut output.entrants {
            played.seconds_per_try = 0.0;
        }
    }
    outputs
}

const NOTE: &str = "set up with 2 pieces";

#[test]
fn the_note_is_under_the_title_and_the_table_under_its_entrant() {
    let lined = outputs(&fake(&[], Some(NOTE)), None);
    let plain = outputs(&fake(&[], None), None);
    assert_eq!(lined[0].notes, [NOTE]);
    assert_eq!(
        lined[0].entrants[1].lines,
        ["entrant 1 won: 3", "entrant 1 turns: 597"]
    );
    assert_eq!(plain[0].notes, Vec::<String>::new());
    assert_eq!(plain[0].entrants[0].lines, Vec::<String>::new());
    let json = serde_json::to_value(&lined).unwrap();
    assert_eq!(json[0]["notes"][0], NOTE);
    assert_eq!(json[0]["entrants"][0]["lines"][0], "entrant 0 won: 3");
    for brief_text in [false, true] {
        let render = |of| if brief_text { brief(of) } else { text(of) };
        let (lined, plain) = (render(&lined), render(&plain));
        // What the plan doesn't say is as it was.
        let under_walk = "walk · won 3/3 · turns median 200 · < 0.01 s per try\n";
        let under_run = "run  · fast · < 0.01 s per try\n";
        let want = plain
            .replacen(
                "the fake on its stage\n",
                &format!("the fake on its stage\n{NOTE}\n"),
                1,
            )
            .replacen(
                under_walk,
                &format!("{under_walk}       entrant 0 won: 3\n       entrant 0 turns: 600\n"),
                1,
            )
            .replacen(
                under_run,
                &format!(
                    "{under_run}              entrant 1 won: 3\n              \
                     entrant 1 turns: 597\n"
                ),
                1,
            );
        assert!(
            plain.contains(under_walk) && plain.contains(under_run),
            "{plain}"
        );
        assert_eq!(lined, want);
    }
}

#[test]
fn the_text_is_the_same_on_any_number_of_threads() {
    let game = fake(&["cave", "hard-cave"], Some(NOTE));
    let one = outputs(&game, Some(1));
    for threads in [None, Some(4), Some(64)] {
        assert_eq!(text(&outputs(&game, threads)), text(&one), "{threads:?}");
    }
}

/// What `.github/workflows/playtest.yml` makes a block a stage from: each
/// title a line of its own, once, in order, and the stage's lines between
/// it and the next.
#[test]
fn each_stage_s_lines_are_between_its_title_and_the_next() {
    let outputs = outputs(&fake(&["cave", "hard-cave"], Some(NOTE)), None);
    let text = text(&outputs);
    let lines: Vec<&str> = text.lines().collect();
    let at =
        |title: &str| -> Vec<usize> { (0..lines.len()).filter(|&i| lines[i] == title).collect() };
    let starts: Vec<usize> = outputs.iter().flat_map(|o| at(&o.title)).collect();
    assert_eq!(starts.len(), 2, "{text}");
    for block in [&lines[starts[0]..starts[1]], &lines[starts[1]..]] {
        assert_eq!(block[1], NOTE, "{text}");
        let table = block.iter().filter(|l| l.trim().starts_with("entrant "));
        assert_eq!(table.count(), 4, "{text}");
    }
}

#[test]
fn the_plan_hears_each_chosen_entrant_s_index_and_its_tries_in_seed_order() {
    let game = fake(&[], None);
    let mut plan = game.playtest_plan(None, &input(None)).unwrap();
    let heard = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&heard);
    plan.lines = Some(Box::new(move |entrant, tries| {
        let seeds: Vec<u64> = tries.iter().map(|t| t.seed).collect();
        kept.lock().unwrap().push((entrant, seeds));
        vec!["two\r\nlines".to_owned()]
    }));
    let tries = Tries::new(5).with_seed(7);
    let mut played = play(&plan, &[1], &tries, 4, None, &mut |_, _| {}).unwrap();
    describe(&plan, &mut played);
    assert_eq!(*heard.lock().unwrap(), [(1, vec![7, 8, 9, 10, 11])]);
    assert_eq!(played.entrants[0].lines, ["two", "lines"]);
}

#[test]
fn a_line_with_a_break_is_split_at_it() {
    let output = outputs(&fake(&[], Some("2 pieces\n\n1 goal")), None);
    assert_eq!(output[0].notes, ["2 pieces", "", "1 goal"]);
}

#[test]
fn a_line_that_is_a_stage_s_title_is_refused_by_name() {
    for stages in [&[][..], &["cave", "hard-cave"]] {
        let note = if stages.is_empty() {
            "the fake on its stage"
        } else {
            "the fake on hard-cave"
        };
        let answer = playtest(&fake(stages, Some(note)), &input(None));
        assert_eq!(answer.result, None);
        assert_eq!(answer.code.as_deref(), Some(codes::GAME_ERROR.0));
        let error = answer.error.unwrap();
        assert!(error.contains(&format!("`{note}`")), "{error}");
    }
}

#[test]
fn a_merge_makes_the_lines_again_and_refuses_other_notes() {
    let dir = std::env::temp_dir().join(format!("shuyi-4590-lines-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let part = |name: &str, seed: u64, tries: u32, note: &'static str| {
        let one = PlaytestInput {
            tries: Some(tries),
            seed: Some(seed),
            no_history: true,
            ..PlaytestInput::default()
        };
        let answer = kept(&fake(&[], Some(note)), &dir, &one);
        fs::write(dir.join(name), answer.to_json()).unwrap();
        answer.result.unwrap().remove(0)
    };
    part("a.json", 0, 2, NOTE);
    part("b.json", 2, 2, NOTE);
    part("other.json", 2, 2, "set up with 3 pieces");
    let whole = part("all.json", 0, 4, NOTE);
    let merge = |second: &str| {
        let input = PlaytestInput {
            merge: vec!["a.json".to_owned(), second.to_owned()],
            no_history: true,
            ..PlaytestInput::default()
        };
        kept(&fake(&[], Some(NOTE)), &dir, &input)
    };
    let merged = merge("b.json").result.unwrap().remove(0);
    let refused = merge("other.json").error.unwrap();
    fs::remove_dir_all(&dir).unwrap();
    assert_eq!(merged.notes, whole.notes);
    for (merged, whole) in merged.entrants.iter().zip(&whole.entrants) {
        assert_eq!(merged.lines, whole.lines);
    }
    assert_eq!(merged.entrants[0].lines[0], "entrant 0 won: 4");
    assert!(refused.contains("its list of notes differs"), "{refused}");
}

#[test]
fn a_report_from_before_the_lines_still_loads() {
    let mut json = serde_json::to_value(outputs(&fake(&[], Some(NOTE)), None)).unwrap();
    let stage = json[0].as_object_mut().unwrap();
    stage.remove("notes").unwrap();
    for played in stage["entrants"].as_array_mut().unwrap() {
        played.as_object_mut().unwrap().remove("lines").unwrap();
    }
    let old: Vec<PlaytestOutput> = serde_json::from_value(json).unwrap();
    assert_eq!(old[0].notes, Vec::<String>::new());
    assert_eq!(old[0].entrants[0].lines, Vec::<String>::new());
}
