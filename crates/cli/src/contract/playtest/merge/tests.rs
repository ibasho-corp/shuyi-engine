//! `playtest --merge` on the fake game: parts that join, and each that
//! can't.

use std::fs;
use std::path::PathBuf;

use serde_json::{Value, json};

use super::super::history;
use super::super::{PlaytestInput, PlaytestOutput, kept, playtest};
use crate::contract::fake::{Fake, FakePlaytest};
use crate::contract::{Answer, codes};
use crate::game::GameArg;

/// An empty folder of its own, removed when dropped.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("shuyi-merge-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    /// The report `file` of `count` tries from `seed`, as `more` sets the
    /// input.
    fn part(
        &self,
        game: &Fake,
        file: &str,
        seed: u64,
        count: u32,
        more: impl FnOnce(&mut PlaytestInput),
    ) {
        let mut input = PlaytestInput {
            seed: Some(seed),
            tries: Some(count),
            no_history: true,
            ..PlaytestInput::default()
        };
        more(&mut input);
        let answer = kept(game, &self.0, &input);
        assert!(answer.error.is_none(), "{:?}", answer.error);
        fs::write(self.0.join(file), answer.to_json()).unwrap();
    }

    /// Changes the report `file` by `change`.
    fn change(&self, file: &str, change: impl FnOnce(&mut Value)) {
        let path = self.0.join(file);
        let mut value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        change(&mut value);
        fs::write(path, Value::to_string(&value)).unwrap();
    }

    fn merge(&self, game: &Fake, files: &[&str]) -> Answer<Vec<PlaytestOutput>> {
        let input = PlaytestInput {
            merge: files.iter().map(|f| (*f).to_owned()).collect(),
            no_history: true,
            ..PlaytestInput::default()
        };
        kept(game, &self.0, &input)
    }

    /// Why merging `files` is refused, with the arguments' code.
    fn refused(&self, game: &Fake, files: &[&str]) -> String {
        let answer = self.merge(game, files);
        assert_eq!(answer.result, None);
        assert_eq!(answer.code.as_deref(), Some(codes::WRONG_ARGUMENTS.0));
        answer.error.unwrap()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn whole_run(answer: Answer<Vec<PlaytestOutput>>) -> PlaytestOutput {
    assert!(answer.error.is_none(), "{:?}", answer.error);
    answer.result.unwrap().remove(0)
}

#[test]
fn two_halves_merged_are_one_run_of_both() {
    let dir = Scratch::new("halves");
    let game = Fake::default();
    dir.part(&game, "a.json", 0, 50, |_| {});
    dir.part(&game, "b.json", 50, 50, |_| {});
    dir.part(&game, "all.json", 0, 100, |_| {});
    let all = fs::read_to_string(dir.0.join("all.json")).unwrap();
    let all = whole_run(serde_json::from_str(&all).unwrap());
    // In either order.
    for files in [["a.json", "b.json"], ["b.json", "a.json"]] {
        let answer = dir.merge(&game, &files);
        assert!(answer.ok);
        assert_eq!(answer.limits, Vec::<String>::new());
        let merged = whole_run(answer);
        assert_eq!(merged.report, all.report);
        assert_eq!(merged.tries_played, 100);
        assert_eq!(merged.stage, all.stage);
        assert_eq!(merged.title, all.title);
        for (one, other) in merged.entrants.iter().zip(&all.entrants) {
            let mut one = one.clone();
            one.seconds_per_try = other.seconds_per_try;
            assert_eq!(&one, other);
        }
        let asked = merged.asked.unwrap();
        assert_eq!((asked.seed, asked.tries, asked.turns), (0, 100, 200));
    }
    // A merged report merges again.
    dir.part(&game, "c.json", 100, 10, |_| {});
    let answer = dir.merge(&game, &["a.json", "b.json"]);
    fs::write(dir.0.join("ab.json"), answer.to_json()).unwrap();
    let merged = whole_run(dir.merge(&game, &["ab.json", "c.json"]));
    assert_eq!(merged.tries_played, 110);
    assert_eq!(merged.entrants[0].tries.len(), 110);
}

#[test]
fn a_report_says_how_it_was_run_with_no_history() {
    let dir = Scratch::new("asked");
    let start = GameArg {
        flag: "--seed".to_owned(),
        value: Some("3".to_owned()),
    };
    dir.part(&Fake::default(), "a.json", 7, 2, |i| {
        i.turns = Some(9);
        i.start = vec![start.clone()];
    });
    let text = fs::read_to_string(dir.0.join("a.json")).unwrap();
    let asked = whole_run(serde_json::from_str(&text).unwrap())
        .asked
        .unwrap();
    assert_eq!((asked.turns, asked.seed, asked.tries), (9, 7, 2));
    assert_eq!(asked.start, [start]);
    assert!(asked.date.ends_with(" UTC"), "{}", asked.date);
    // The scratch folder is in no repository.
    assert_eq!(asked.commit, "unknown");
    assert!(!dir.0.join("target").exists());
}

#[test]
fn the_merged_run_takes_the_first_parts_date_and_is_kept_once() {
    let dir = Scratch::new("kept");
    let game = Fake::default();
    dir.part(&game, "a.json", 0, 2, |_| {});
    dir.part(&game, "b.json", 2, 2, |_| {});
    dir.change("a.json", |v| {
        v["result"][0]["asked"]["date"] = json!("2001-02-03 04:05 UTC");
    });
    let input = PlaytestInput {
        merge: vec!["a.json".to_owned(), "b.json".to_owned()],
        history: Some("kept".to_owned()),
        ..PlaytestInput::default()
    };
    let merged = whole_run(kept(&game, &dir.0, &input));
    assert_eq!(merged.asked.unwrap().date, "2001-02-03 04:05 UTC");
    let file = dir.0.join("kept").join("stage-walk+run.jsonl");
    assert_eq!(fs::read_to_string(&file).unwrap().lines().count(), 1);
    assert_eq!(history::last(&file).unwrap().date, "2001-02-03 04:05 UTC");
    let again = whole_run(kept(&game, &dir.0, &input));
    assert_eq!(again.entrants[0].was.as_deref(), Some("was 4/4 succeed"));
}

#[test]
fn a_part_that_cant_be_read_is_refused() {
    let dir = Scratch::new("unread");
    let game = Fake::default();
    dir.part(&game, "a.json", 0, 2, |_| {});
    dir.part(&game, "b.json", 2, 2, |_| {});
    let answer = dir.merge(&game, &["a.json", "none.json"]);
    assert_eq!(answer.code.as_deref(), Some(codes::FILE.0));
    let error = answer.error.unwrap();
    assert!(error.starts_with("part 2 (none.json): "), "{error}");

    fs::write(dir.0.join("no.json"), "nonsense").unwrap();
    let error = dir.refused(&game, &["no.json"]);
    assert!(error.starts_with("part 1 (no.json): not a playtest report: "));
    fs::write(dir.0.join("other.json"), r#"{"contract":1}"#).unwrap();
    let error = dir.refused(&game, &["other.json"]);
    assert!(error.starts_with("part 1 (other.json): not a playtest report: "));

    let again = |change: fn(&mut Value)| {
        dir.part(&game, "b.json", 2, 2, |_| {});
        dir.change("b.json", change);
        dir.refused(&game, &["a.json", "b.json"])
    };
    assert_eq!(
        again(|v| v["contract"] = json!(999)),
        "part 2 (b.json): its contract version differs from part 1's"
    );
    assert_eq!(
        again(|v| {
            v["result"] = Value::Null;
            v["error"] = json!("no stage");
        }),
        "part 2 (b.json): it has no result: no stage"
    );
    assert_eq!(
        again(|v| {
            v["result"][0].as_object_mut().unwrap().remove("asked");
        }),
        "part 2 (b.json): it doesn't say how it was run (an older shuyi wrote it): run it again"
    );
    assert_eq!(
        again(|v| {
            let one = v["result"][0].clone();
            v["result"].as_array_mut().unwrap().push(one);
        }),
        "part 2 (b.json): it holds its stage twice"
    );
    assert_eq!(
        again(|v| v["result"] = json!([])),
        "part 2 (b.json): it holds no stage"
    );
    let not_its_run = "part 2 (b.json): its tries aren't the run it says it was: run it again";
    assert_eq!(
        again(|v| v["result"][0]["report"]["entrants"][1]["tries"][0]["seed"] = json!(0)),
        not_its_run
    );
    assert_eq!(
        again(|v| v["result"][0]["tries_played"] = json!(3)),
        not_its_run
    );
    assert_eq!(
        again(|v| v["result"][0]["entrants"][0]["name"] = json!("other")),
        not_its_run
    );
}

#[test]
fn parts_that_differ_are_refused_naming_what() {
    let dir = Scratch::new("differ");
    let stages = |stages: &[&str]| Fake {
        playtest: Ok(FakePlaytest {
            stages: stages.iter().map(|s| (*s).to_owned()).collect(),
            ..FakePlaytest::default()
        }),
        ..Fake::default()
    };
    let game = stages(&["cave", "hill"]);
    dir.part(&game, "a.json", 0, 2, |i| i.stage = Some("cave".to_owned()));
    let says = |what: &str| {
        format!("part 2 (b.json): its {what} differs from part 1's: they aren't one run")
    };
    let differs = |more: fn(&mut PlaytestInput)| {
        dir.part(&game, "b.json", 2, 2, |i| {
            i.stage = Some("cave".to_owned());
            more(i);
        });
        dir.refused(&game, &["a.json", "b.json"])
    };
    assert_eq!(
        differs(|i| i.stage = Some("hill".to_owned())),
        says("stage")
    );
    assert_eq!(
        differs(|i| i.entrants = vec!["walk".to_owned()]),
        says("entrants")
    );
    assert_eq!(differs(|i| i.turns = Some(9)), says("turn cap"));
    assert_eq!(
        differs(|i| {
            i.start = vec![GameArg {
                flag: "--seed".to_owned(),
                value: Some("1".to_owned()),
            }];
        }),
        says("start options")
    );
    let changed = |change: fn(&mut Value)| {
        dir.part(&game, "b.json", 2, 2, |i| i.stage = Some("cave".to_owned()));
        dir.change("b.json", change);
        dir.refused(&game, &["a.json", "b.json"])
    };
    assert_eq!(
        changed(|v| v["result"][0]["report"]["checks"] = json!([])),
        says("checks")
    );
    assert_eq!(
        changed(|v| v["result"][0]["asked"]["commit"] = json!("abc1234")),
        says("commit")
    );
}

#[test]
fn seeds_twice_or_missing_are_refused_naming_them() {
    let dir = Scratch::new("seeds");
    let game = Fake::default();
    dir.part(&game, "a.json", 0, 50, |_| {});
    assert_eq!(
        dir.refused(&game, &["a.json", "a.json"]),
        "part 2 (a.json): seed 0 is in part 1 (a.json) too"
    );
    dir.part(&game, "b.json", 49, 5, |_| {});
    assert_eq!(
        dir.refused(&game, &["b.json", "a.json"]),
        "part 1 (b.json): seed 49 is in part 2 (a.json) too"
    );
    dir.part(&game, "b.json", 60, 40, |_| {});
    assert_eq!(
        dir.refused(&game, &["a.json", "b.json"]),
        "part 2 (b.json): seeds 50–59 are in no part, after part 1 (a.json)"
    );
    dir.part(&game, "b.json", 51, 5, |_| {});
    assert_eq!(
        dir.refused(&game, &["a.json", "b.json"]),
        "part 2 (b.json): seed 50 is in no part, after part 1 (a.json)"
    );
}

/// Cuts the report `file` to its first `played` tries, as `--time` does.
fn cut(dir: &Scratch, file: &str, played: usize) {
    dir.change(file, |v| {
        let output = &mut v["result"][0];
        output["tries_played"] = json!(played);
        for entrant in output["report"]["entrants"].as_array_mut().unwrap() {
            entrant["tries"].as_array_mut().unwrap().truncate(played);
        }
    });
}

#[test]
fn a_part_the_time_cut_leaves_a_hole_or_a_limit() {
    let dir = Scratch::new("cut");
    let game = Fake::default();
    dir.part(&game, "a.json", 0, 10, |_| {});
    dir.part(&game, "b.json", 10, 10, |_| {});
    cut(&dir, "a.json", 7);
    assert_eq!(
        dir.refused(&game, &["a.json", "b.json"]),
        "part 2 (b.json): seeds 7–9 are in no part, after part 1 (a.json), \
         which --time cut: it played 7 of its 10 tries"
    );
    // A part that played nothing is the one blamed.
    dir.part(&game, "z.json", 10, 10, |_| {});
    cut(&dir, "z.json", 0);
    dir.part(&game, "c.json", 20, 10, |_| {});
    dir.part(&game, "a.json", 0, 10, |_| {});
    let error = dir.refused(&game, &["a.json", "z.json", "c.json"]);
    assert!(
        error.ends_with("after part 2 (z.json), which --time cut: it played 0 of its 10 tries"),
        "{error}"
    );
    // A part that played nothing inside another's seeds repeats none.
    dir.part(&game, "y.json", 5, 2, |_| {});
    cut(&dir, "y.json", 0);
    dir.part(&game, "b.json", 10, 10, |_| {});
    let answer = dir.merge(&game, &["a.json", "y.json", "b.json"]);
    assert_eq!(whole_run(answer).tries_played, 20);
    // Cut at the end: the merged run says what it lacks, and merges again
    // with the rest.
    cut(&dir, "b.json", 4);
    let answer = dir.merge(&game, &["a.json", "b.json"]);
    assert_eq!(
        answer.limits,
        ["the time limit cut part 2 (b.json): the run lacks 6 of its 20 tries, from seed 14"]
    );
    fs::write(dir.0.join("ab.json"), answer.to_json()).unwrap();
    let merged = whole_run(answer);
    assert_eq!(merged.tries_played, 14);
    assert_eq!(merged.asked.unwrap().tries, 20);
    dir.part(&game, "rest.json", 14, 6, |_| {});
    let answer = dir.merge(&game, &["ab.json", "rest.json"]);
    assert_eq!(answer.limits, Vec::<String>::new());
    assert_eq!(whole_run(answer).tries_played, 20);
}

#[test]
fn the_time_of_a_try_is_weighted_by_each_parts_tries() {
    let dir = Scratch::new("weighted");
    let game = Fake::default();
    dir.part(&game, "a.json", 0, 10, |_| {});
    dir.part(&game, "b.json", 10, 90, |_| {});
    for (file, seconds, stage) in [("a.json", 1.0, 2.5), ("b.json", 2.0, 4.0)] {
        dir.change(file, |v| {
            for entrant in v["result"][0]["entrants"].as_array_mut().unwrap() {
                entrant["seconds_per_try"] = json!(seconds);
            }
            v["result"][0]["seconds"] = json!(stage);
        });
    }
    let merged = whole_run(dir.merge(&game, &["a.json", "b.json"]));
    for entrant in &merged.entrants {
        assert!((entrant.seconds_per_try - 1.9).abs() < 1e-9, "{entrant:?}");
    }
    assert!((merged.seconds - 6.5).abs() < 1e-9, "{}", merged.seconds);
}

#[test]
fn a_blocked_run_fails_and_unfinished_tries_are_a_limit() {
    let dir = Scratch::new("blocked");
    let game = Fake {
        playtest: Ok(FakePlaytest {
            stages: vec!["hard".to_owned()],
            outcome: None,
            ..FakePlaytest::default()
        }),
        ..Fake::default()
    };
    dir.part(&game, "a.json", 0, 2, |_| {});
    dir.part(&game, "b.json", 2, 2, |_| {});
    let answer = dir.merge(&game, &["a.json", "b.json"]);
    assert!(!answer.ok);
    assert_eq!(answer.exit_code(), 1);
    assert_eq!(
        answer.limits,
        ["hard: 8 of the tries reached turn 200 without an end: their outcome is unknown"]
    );
    assert!(whole_run(answer).report.blocked);
}

#[test]
fn a_merge_takes_nothing_that_says_how_to_play() {
    let dir = Scratch::new("alone");
    let game = Fake::default();
    let input = PlaytestInput {
        merge: vec!["a.json".to_owned()],
        stage: Some("cave".to_owned()),
        every_stage: true,
        entrants: vec!["walk".to_owned()],
        tries: Some(1),
        seed: Some(1),
        turns: Some(1),
        threads: Some(1),
        time: Some(1),
        part: Some("1/2".parse().unwrap()),
        start: vec![GameArg {
            flag: "--seed".to_owned(),
            value: None,
        }],
        ..PlaytestInput::default()
    };
    let answer = kept(&game, &dir.0, &input);
    assert_eq!(answer.exit_code(), 2);
    assert_eq!(
        answer.error.unwrap(),
        "merge plays nothing, so leave out stage, every_stage, entrants, tries, seed, turns, \
         threads, time, part, the game's options: each part says how it was run"
    );
    // Without the project's folder there is nothing to read.
    let answer = playtest(&game, &input);
    assert_eq!(answer.exit_code(), 2);
    assert!(answer.error.unwrap().starts_with("merge: reads files"));
}

/// A game of an easy stage and one under its floor.
fn two_stages() -> Fake {
    Fake {
        playtest: Ok(FakePlaytest {
            stages: vec!["cave".to_owned(), "hard hill".to_owned()],
            ..FakePlaytest::default()
        }),
        ..Fake::default()
    }
}

impl Scratch {
    /// The reports of every part of `of` of every stage's ten tries from
    /// seed 5, and their names.
    fn cut_into(&self, game: &Fake, of: u32) -> Vec<String> {
        (1..=of)
            .map(|nth| {
                let file = format!("part-{nth}.json");
                self.part(game, &file, 5, 10, |i| {
                    i.every_stage = true;
                    i.part = Some(format!("{nth}/{of}").parse().unwrap());
                });
                file
            })
            .collect()
    }
}

#[test]
fn parts_of_every_stage_merged_are_one_run_of_them_all() {
    let dir = Scratch::new("parts");
    let game = two_stages();
    let whole = kept(
        &game,
        &dir.0,
        &PlaytestInput {
            every_stage: true,
            seed: Some(5),
            tries: Some(10),
            no_history: true,
            ..PlaytestInput::default()
        },
    );
    let files = dir.cut_into(&game, 3);
    // A part of a stage under its floor passes by itself.
    let part = fs::read_to_string(dir.0.join(&files[2])).unwrap();
    let part: Answer<Vec<PlaytestOutput>> = serde_json::from_str(&part).unwrap();
    assert_eq!(part.exit_code(), 0);
    assert!(part.result.unwrap()[1].report.blocked);

    // In any order.
    for order in [[0, 1, 2], [2, 0, 1]] {
        let files = order.map(|at| files[at].as_str());
        let merged = dir.merge(&game, &files);
        assert_eq!(merged.exit_code(), 1);
        assert_eq!(merged.exit_code(), whole.exit_code());
        assert_eq!(merged.limits, whole.limits);
        let (merged, whole) = (merged.result.unwrap(), whole.result.as_ref().unwrap());
        assert_eq!(merged.len(), 2);
        for (one, all) in merged.iter().zip(whole) {
            assert_eq!(one.stage, all.stage);
            assert_eq!(one.title, all.title);
            assert_eq!(one.report, all.report);
            assert_eq!(one.tries_played, 10);
            for (one, all) in one.entrants.iter().zip(&all.entrants) {
                // Alike but for the wall time and the records, which a
                // part leaves out.
                let mut all = all.clone();
                all.seconds_per_try = one.seconds_per_try;
                for kept in &mut all.tries {
                    kept.record = None;
                }
                assert_eq!(*one, all);
            }
            let (one, all) = (one.asked.as_ref().unwrap(), all.asked.as_ref().unwrap());
            assert_eq!((one.seed, one.tries), (all.seed, all.tries));
            assert_eq!(one.part, None);
        }
    }
}

#[test]
fn a_part_missing_is_named_wherever_it_is() {
    let dir = Scratch::new("missing");
    let game = two_stages();
    dir.cut_into(&game, 3);
    // The last one too, which no seed after it shows.
    for (files, missing) in [
        (&["part-1.json", "part-2.json"][..], "3/3"),
        (&["part-1.json", "part-3.json"], "2/3"),
        (&["part-3.json"], "1/3, 2/3"),
    ] {
        assert_eq!(
            dir.refused(&game, files),
            format!("no report is of --part {missing}")
        );
    }
    // One twice, one of another cut, and one that is no part.
    assert_eq!(
        dir.refused(
            &game,
            &["part-1.json", "part-2.json", "part-3.json", "part-3.json"]
        ),
        "part 4 (part-3.json): seed 12 is in part 3 (part-3.json) too"
    );
    dir.part(&game, "other.json", 5, 10, |i| {
        i.every_stage = true;
        i.part = Some("2/2".parse().unwrap());
    });
    dir.part(&game, "none.json", 15, 2, |i| i.every_stage = true);
    for other in ["other.json", "none.json"] {
        assert_eq!(
            dir.refused(&game, &["part-1.json", other]),
            format!(
                "part 2 ({other}): it isn't cut into the parts that part 1 is: they aren't one run"
            )
        );
    }
}

#[test]
fn a_stage_one_part_lacks_is_refused_and_one_no_part_has_is_a_limit() {
    let dir = Scratch::new("stages");
    let game = two_stages();
    let halves = || {
        dir.part(&game, "a.json", 0, 2, |i| i.every_stage = true);
        dir.part(&game, "b.json", 2, 2, |i| i.every_stage = true);
    };
    let lose = |file: &str, at: usize| {
        dir.change(file, |v| {
            v["result"].as_array_mut().unwrap().remove(at);
        });
    };
    halves();
    lose("b.json", 1);
    assert_eq!(
        dir.refused(&game, &["a.json", "b.json"]),
        "part 2 (b.json): the stage hard hill wasn't played, as in others"
    );
    halves();
    lose("a.json", 0);
    assert_eq!(
        dir.refused(&game, &["a.json", "b.json"]),
        "part 1 (a.json): the stage cave wasn't played, as in others"
    );
    halves();
    dir.change("b.json", |v| {
        v["result"][1] = v["result"][0].clone();
    });
    assert_eq!(
        dir.refused(&game, &["a.json", "b.json"]),
        "part 2 (b.json): it holds the stage cave twice"
    );
    // The game has a third stage now, which neither part reached.
    halves();
    let more = Fake {
        playtest: Ok(FakePlaytest {
            stages: ["cave", "hard hill", "lake"].map(str::to_owned).to_vec(),
            ..FakePlaytest::default()
        }),
        ..Fake::default()
    };
    assert_eq!(dir.merge(&game, &["a.json", "b.json"]).limits, [""; 0]);
    assert_eq!(
        dir.merge(&more, &["a.json", "b.json"]).limits,
        ["no part played the stages lake"]
    );
}

#[test]
fn parts_that_all_failed_alike_fail_with_their_code() {
    let dir = Scratch::new("alike");
    let game = Fake::default();
    let failed = |file: &str, code: codes::Code| {
        dir.part(&game, file, 0, 2, |_| {});
        dir.change(file, |v| {
            v["result"] = Value::Null;
            v["ok"] = json!(false);
            v["error"] = json!("why");
            v["code"] = json!(code.0);
        });
    };
    failed("a.json", codes::NOT_OFFERED);
    failed("b.json", codes::NOT_OFFERED);
    let answer = dir.merge(&game, &["a.json", "b.json"]);
    assert_eq!(answer.code.as_deref(), Some(codes::NOT_OFFERED.0));
    assert_eq!(
        answer.error.as_deref(),
        Some("part 1 (a.json): it has no result: why")
    );
    // Not all, or not alike: the merge's own refusal.
    failed("b.json", codes::GAME_ERROR);
    dir.refused(&game, &["a.json", "b.json"]);
    dir.part(&game, "b.json", 0, 2, |_| {});
    dir.refused(&game, &["a.json", "b.json"]);
}
