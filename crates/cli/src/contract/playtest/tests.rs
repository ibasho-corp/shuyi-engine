//! `playtest`'s arguments, its choice of stages and entrants, the tries on
//! threads, and its answer, on the fake game.

use shuyi_core::ContentHash;
use shuyi_core::bots::playtest::{Check, Found, Tried};

use super::*;
use crate::contract::fake::{Fake, FakePlaytest, fake_checks, stamp};

mod workflow;

fn args(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).into()).collect()
}

/// The fake with `playtest`.
fn fake(playtest: FakePlaytest) -> Fake {
    Fake {
        playtest: Ok(playtest),
        ..Fake::default()
    }
}

/// The fake with stages `stages`.
fn staged(stages: &[&str]) -> Fake {
    fake(FakePlaytest {
        stages: stages.iter().map(|s| (*s).to_owned()).collect(),
        ..FakePlaytest::default()
    })
}

/// An input of `tries` tries and the rest as `more` sets it.
fn input(tries: u32, more: impl FnOnce(&mut PlaytestInput)) -> PlaytestInput {
    let mut input = PlaytestInput {
        tries: Some(tries),
        ..PlaytestInput::default()
    };
    more(&mut input);
    input
}

#[test]
fn the_arguments_name_the_stage_the_entrants_the_tries_and_the_threads() {
    let options = [GameOption {
        flag: "--hard",
        value: None,
        help: "harder",
    }];
    let parsed = parse_args(
        &args(&[
            "--stage",
            "cave",
            "--entrant",
            "walk",
            "--entrant",
            "all",
            "--tries",
            "5",
            "--seed",
            "9",
            "--turns",
            "50",
            "--threads",
            "3",
            "--time",
            "60",
            "--report",
            "out.json",
            "--history",
            "kept",
            "--brief",
            "--hard",
        ]),
        &options,
    )
    .unwrap();
    let want = PlaytestInput {
        stage: Some("cave".to_owned()),
        every_stage: false,
        entrants: args(&["walk", "all"]),
        tries: Some(5),
        seed: Some(9),
        turns: Some(50),
        threads: Some(3),
        time: Some(60),
        start: vec![GameArg {
            flag: "--hard".to_owned(),
            value: None,
        }],
        history: Some("kept".to_owned()),
        no_history: false,
        merge: Vec::new(),
        part: None,
    };
    assert_eq!(parsed.input, want);
    assert_eq!(parsed.report, Some(PathBuf::from("out.json")));
    assert!(parsed.brief);
    assert!(
        parse_args(&args(&["--no-history"]), &[])
            .unwrap()
            .input
            .no_history
    );
    assert!(
        parse_args(&args(&["--every-stage"]), &[])
            .unwrap()
            .input
            .every_stage
    );
    // `--merge` takes the files up to the next flag, and needs one.
    let parsed = parse_args(&args(&["--merge", "a.json", "b.json", "--brief"]), &[]).unwrap();
    assert_eq!(parsed.input.merge, args(&["a.json", "b.json"]));
    assert!(parsed.brief);
    for bad in [&["--merge"][..], &["--merge", "--brief"]] {
        assert_eq!(
            parse_args(&args(bad), &[]).unwrap_err(),
            "--merge needs a value"
        );
    }
    // Nothing given: every number is the game's.
    assert_eq!(parse_args(&[], &[]).unwrap(), PlaytestArgs::default());
    assert_eq!(
        parse_args(&args(&["3"]), &options).unwrap_err(),
        "no <games> here, only flags: 3"
    );
    assert_eq!(
        parse_args(&args(&["--threads", "x"]), &[]).unwrap_err(),
        "--threads: not a whole number: x"
    );
    for bad in [
        &["3"][..],
        &["--tries"],
        &["--stage"],
        &["--entrant"],
        &["--report"],
        &["--history"],
        &["--seed", "-1"],
        &["--tries", "9999999999"],
        &["--threads", "9999999999"],
        &["--hard"],
    ] {
        assert!(parse_args(&args(bad), &[]).is_err(), "{bad:?}");
    }
}

#[test]
fn playtest_checks_the_tries_the_seeds_and_the_threads_then_asks_the_game() {
    let game = Fake::default();
    let answer = playtest(&game, &input(1, |_| {}));
    assert!(answer.ok, "{:?}", answer.error);
    assert_eq!(answer.op, Op::Playtest);
    assert!(answer.limits.is_empty(), "{:?}", answer.limits);
    assert!(playtest(&game, &input(MAX_TRIES, |_| {})).ok);
    for tries in [0, MAX_TRIES + 1] {
        let answer = playtest(&game, &input(tries, |_| {}));
        assert_eq!(answer.exit_code(), 2);
        let error = answer.error.unwrap();
        assert!(error.starts_with("tries: 1 to 10000"), "{error}");
    }
    assert_eq!(
        playtest(&game, &input(2, |i| i.seed = Some(u64::MAX - 1)))
            .error
            .as_deref(),
        Some("seed: too big for that many tries")
    );
    let none = playtest(&game, &input(2, |i| i.threads = Some(0)));
    assert_eq!(none.error.as_deref(), Some("threads: at least 1"));
    assert_eq!(none.exit_code(), 2);
    // The game's plan doesn't load, or the game doesn't offer one.
    let broken = Fake {
        playtest: Err("no stage".into()),
        ..Fake::default()
    };
    let answer = playtest(&broken, &input(1, |_| {}));
    assert_eq!(answer.error.as_deref(), Some("no stage"));
    assert_eq!(answer.code.as_deref(), Some("SH3002"));
    let left_out = Fake {
        playtest: Err(crate::game::unsupported("playtest", "playtest_plan")),
        ..Fake::default()
    };
    let answer = playtest(&left_out, &input(1, |_| {}));
    assert_eq!(answer.code.as_deref(), Some("SH3001"));
}

#[test]
fn a_number_not_given_is_the_games_default() {
    let game = fake(FakePlaytest {
        defaults: Tries::new(3).with_seed(1).with_turns(60),
        ..FakePlaytest::default()
    });
    let answer = playtest(&game, &PlaytestInput::default());
    let report = &answer.result.unwrap()[0].report;
    for entrant in &report.entrants {
        let seeds: Vec<u64> = entrant.tries.iter().map(|t| t.seed).collect();
        assert_eq!(seeds, [1, 2, 3], "{}", entrant.name);
    }
    // The fake's walker stops at the turn limit.
    assert_eq!(report.entrants[0].tries[0].turns, 60);
    // The game's plan is asked for with the numbers filled in, the rest as
    // given.
    let planned = game.planned.lock().unwrap().clone();
    let want = PlaytestInput {
        tries: Some(3),
        seed: Some(1),
        turns: Some(60),
        ..PlaytestInput::default()
    };
    assert_eq!(planned, [want]);
    // A number given wins over the game's.
    let answer = playtest(&game, &input(2, |i| i.turns = Some(9)));
    let report = &answer.result.unwrap()[0].report;
    assert_eq!(report.entrants[0].tries.len(), 2);
    assert_eq!(report.entrants[0].tries[1].seed, 2);
    assert_eq!(report.entrants[0].tries[0].turns, 9);
    // And the engine's, when the game has none of its own.
    assert_eq!(
        PlaytestInput::default().tries(&Fake::default().playtest_defaults()),
        DEFAULT_TRIES
    );
}

#[test]
fn the_entrants_asked_for_play_with_only_their_checks() {
    let game = Fake::default();
    let played = |entrants: &[&str]| {
        let answer = playtest(&game, &input(2, |i| i.entrants = args(entrants)));
        answer.result.unwrap().remove(0)
    };
    let names = |output: &PlaytestOutput| -> Vec<String> {
        output
            .report
            .entrants
            .iter()
            .map(|e| e.name.clone())
            .collect()
    };
    let walk = played(&["walk"]);
    assert_eq!(names(&walk), ["walk"]);
    let checks: Vec<&Check> = walk.report.checks.iter().map(|j| &j.check).collect();
    assert_eq!(checks, fake_checks(&["walk"]).iter().collect::<Vec<_>>());
    assert_eq!(walk.entrants.len(), 1);
    // A group, a name twice, and names out of order: the plan's order.
    for asked in [&["all"][..], &["run", "walk"], &["run", "all", "run"]] {
        let output = played(asked);
        assert_eq!(names(&output), ["walk", "run"], "{asked:?}");
        assert_eq!(output.report.checks.len(), 3, "{asked:?}");
    }
    assert_eq!(names(&played(&[])), ["walk", "run"]);
    // An entrant who isn't there.
    let answer = playtest(&game, &input(2, |i| i.entrants = args(&["nobody"])));
    assert_eq!(answer.exit_code(), 2);
    assert_eq!(
        answer.error.as_deref(),
        Some("entrant: no nobody; the entrants: walk, run; the groups: all")
    );
    // The game's default entrants, when none is asked for.
    let game = fake(FakePlaytest {
        default_entrants: args(&["run"]),
        ..FakePlaytest::default()
    });
    let answer = playtest(&game, &input(2, |_| {}));
    assert_eq!(names(&answer.result.unwrap()[0]), ["run"]);
    let wrong = fake(FakePlaytest {
        default_entrants: args(&["ghost"]),
        ..FakePlaytest::default()
    });
    let answer = playtest(&wrong, &input(2, |_| {}));
    assert_eq!(answer.code.as_deref(), Some("SH3002"));
    assert!(answer.error.unwrap().starts_with("entrant: no ghost;"));
}

#[test]
fn a_game_of_several_stages_plays_the_one_named_or_every_one() {
    let game = staged(&["cave", "hard hill"]);
    let answer = playtest(&game, &input(2, |_| {}));
    assert_eq!(answer.exit_code(), 2);
    assert_eq!(
        answer.error.as_deref(),
        Some("stage: the game has 2 stages, name one or play every stage: cave, hard hill")
    );
    let cave = playtest(&game, &input(2, |i| i.stage = Some("cave".into())));
    assert!(cave.ok);
    let outputs = cave.result.unwrap();
    assert_eq!(outputs.len(), 1);
    assert_eq!(outputs[0].stage.as_deref(), Some("cave"));
    assert_eq!(outputs[0].title, "the fake on cave");
    let hill = playtest(&game, &input(2, |i| i.stage = Some("hard hill".into())));
    assert!(!hill.ok);
    assert_eq!(hill.exit_code(), 1);
    assert!(hill.result.unwrap()[0].report.blocked);
    // Every stage: a report each, failing if either is blocked.
    let every = playtest(&game, &input(2, |i| i.every_stage = true));
    assert_eq!(every.exit_code(), 1);
    let outputs = every.result.unwrap();
    let stages: Vec<Option<&str>> = outputs.iter().map(|o| o.stage.as_deref()).collect();
    assert_eq!(stages, [Some("cave"), Some("hard hill")]);
    let blocked: Vec<bool> = outputs.iter().map(|o| o.report.blocked).collect();
    assert_eq!(blocked, [false, true]);
    assert!(
        playtest(
            &staged(&["cave", "lake"]),
            &input(2, |i| i.every_stage = true)
        )
        .ok
    );
    // Wrong stages.
    let error = |game: &Fake, more: fn(&mut PlaytestInput)| {
        let answer = playtest(game, &input(2, more));
        assert_eq!(answer.exit_code(), 2);
        answer.error.unwrap()
    };
    assert_eq!(
        error(&game, |i| i.stage = Some("moon".into())),
        "stage: no moon; the stages: cave, hard hill"
    );
    assert_eq!(
        error(&game, |i| {
            i.stage = Some("cave".into());
            i.every_stage = true;
        }),
        "stage or every stage, not both"
    );
    assert_eq!(
        error(&Fake::default(), |i| i.stage = Some("cave".into())),
        "stage: the game has no stages, not cave"
    );
    // One stage is played without naming it; no stages, the unnamed one.
    let one = playtest(&staged(&["cave"]), &input(2, |_| {}));
    assert_eq!(one.result.unwrap()[0].stage.as_deref(), Some("cave"));
    let unnamed = playtest(&Fake::default(), &input(2, |i| i.every_stage = true));
    let outputs = unnamed.result.unwrap();
    assert_eq!(outputs.len(), 1);
    assert_eq!(outputs[0].stage, None);
}

#[test]
fn the_report_is_the_same_on_any_number_of_threads() {
    let game = Fake::default();
    let report = |threads: u32| {
        let answer = playtest(&game, &input(25, |i| i.threads = Some(threads)));
        answer.result.unwrap().remove(0)
    };
    // What is made of each entrant's tries, but for the time they took.
    let tallies = |of: &PlaytestOutput| {
        let timeless = |mut p: Played| {
            p.seconds_per_try = 0.0;
            format!("{p:?}")
        };
        of.entrants
            .iter()
            .cloned()
            .map(timeless)
            .collect::<Vec<_>>()
    };
    let one = report(1);
    for threads in [2, 4, 7, 64] {
        let many = report(threads);
        assert_eq!(many.report, one.report, "{threads} threads");
        assert_eq!(tallies(&many), tallies(&one), "{threads} threads");
    }
    assert!(!one.report.blocked);
    assert!(matches!(
        one.report.checks[2].found,
        Found::Median {
            median: Some(199),
            than: Some(200),
            ..
        }
    ));
    // Every entrant is timed, with its label.
    let played: Vec<(&str, Option<&str>)> = one
        .entrants
        .iter()
        .map(|p| (p.name.as_str(), p.label.as_deref()))
        .collect();
    assert_eq!(played, [("walk", None), ("run", Some("fast"))]);
    assert!(one.entrants.iter().all(|p| p.seconds_per_try >= 0.0));
}

#[test]
fn an_entrants_time_is_the_mean_of_its_tries() {
    // Four tries of 10 ms each, on one thread: a try takes 10 ms or more
    // (a sleep overshoots by as much as the machine is busy), and four of
    // them one after another fit in the playtest's own time. Their sum,
    // 40 ms or more, wouldn't four times over.
    let game = fake(FakePlaytest {
        sleep: Duration::from_millis(10),
        ..FakePlaytest::default()
    });
    let started = std::time::Instant::now();
    let answer = playtest(
        &game,
        &input(4, |i| {
            i.entrants = args(&["walk"]);
            i.threads = Some(1);
        }),
    );
    let wall = started.elapsed().as_secs_f64();
    let seconds = answer.result.unwrap()[0].entrants[0].seconds_per_try;
    assert!(seconds >= 0.01, "{seconds}");
    assert!(seconds * 4.0 <= wall, "{seconds} a try, {wall} in all");
    // To the microsecond.
    let micros = seconds * 1e6;
    assert!((micros - micros.round()).abs() < 1e-6, "{seconds}");
}

#[test]
fn a_time_rounds_to_its_decimals_half_away_from_zero() {
    assert!(rounded(0.0, 3).abs() < f64::EPSILON);
    assert!((rounded(2.279_912_099_999_999_8, 3) - 2.28).abs() < f64::EPSILON);
    assert!((rounded(1.000_499, 3) - 1.0).abs() < f64::EPSILON);
    assert!((rounded(1.000_501, 3) - 1.001).abs() < f64::EPSILON);
    assert!((rounded(0.000_000_4, 6)).abs() < f64::EPSILON);
    assert!((rounded(0.000_000_6, 6) - 0.000_001).abs() < f64::EPSILON);
}

/// Every whole number of thousandths (`decimals` 3) or millionths (6) up
/// to `count`, each measured with noise under half a unit, rounds to a
/// time that reads back from JSON as itself (3411: the autobalance
/// answer's round trip failed on `2.2799120999999998`).
fn round_trips(decimals: i32, count: u32) {
    let unit = 10_f64.powi(-decimals);
    for n in 0..=count {
        // -0.4 to 0.4 of a unit.
        let noise = (f64::from(n % 9) - 4.0) / 10.0 * unit;
        let time = rounded(f64::from(n) * unit + noise, decimals);
        let json = serde_json::to_string(&time).unwrap();
        let back: f64 = serde_json::from_str(&json).unwrap();
        assert_eq!(back.to_bits(), time.to_bits(), "{n}: {json}");
    }
}

#[test]
fn rounded_times_read_back_from_json_as_themselves() {
    // Every millisecond to 1,000 s, every microsecond to 1 s.
    round_trips(3, 1_000_000);
    round_trips(6, 1_000_000);
    // And a day and more, to the millisecond.
    for time in [86_400.123, 100_000.999, 2.279_912_099_999_999_8] {
        let time = rounded(time, 3);
        let back: f64 = serde_json::from_str(&serde_json::to_string(&time).unwrap()).unwrap();
        assert_eq!(back.to_bits(), time.to_bits(), "{time}");
    }
}

#[test]
fn a_try_that_fails_stops_the_playtest_naming_it() {
    let game = fake(FakePlaytest {
        fail: Some(3),
        ..FakePlaytest::default()
    });
    for threads in [1, 4] {
        let answer = playtest(&game, &input(10, |i| i.threads = Some(threads)));
        assert_eq!(answer.error.as_deref(), Some("walk: try 3: refused"));
        assert_eq!(answer.code.as_deref(), Some("SH3002"));
    }
}

#[test]
fn unfinished_tries_are_a_limit() {
    let game = fake(FakePlaytest {
        outcome: None,
        stages: vec!["cave".to_owned()],
        ..FakePlaytest::default()
    });
    let answer = playtest(&game, &input(1, |_| {}));
    assert_eq!(
        answer.limits,
        ["cave: 2 of the tries reached turn 200 without an end: their outcome is unknown"]
    );
    let game = fake(FakePlaytest {
        outcome: None,
        ..FakePlaytest::default()
    });
    let answer = playtest(&game, &input(1, |_| {}));
    assert_eq!(
        answer.limits,
        ["2 of the tries reached turn 200 without an end: their outcome is unknown"]
    );
}

#[test]
fn what_the_playtest_found_reads_for_people() {
    let answer = playtest(
        &staged(&["cave", "lake"]),
        &input(1, |i| i.every_stage = true),
    );
    let mut outputs = answer.result.unwrap();
    outputs[0].entrants[0].seconds_per_try = 2.5;
    outputs[0].entrants[1].seconds_per_try = 0.001;
    assert_eq!(seconds(0.01), "0.01");
    assert_eq!(seconds(0.009), "< 0.01");
    let text = text(&outputs);
    let cave = format!(
        "the fake on cave\n\n{}\nwalk · won 1/1 · turns median 200 · 2.50 s per try\n\
         run  · fast · < 0.01 s per try\n",
        outputs[0].report
    );
    assert!(text.starts_with(&cave), "{text}");
    assert!(
        text[cave.len()..].starts_with("\nthe fake on lake\n\n"),
        "{text}"
    );
    let usage = usage(
        "tools",
        &[GameOption {
            flag: "--hard",
            value: None,
            help: "harder\nstill",
        }],
    );
    assert!(usage.starts_with("usage: tools playtest [--stage ID | --every-stage]"));
    assert!(usage.contains("\n  --threads N          the threads to play on"));
    assert!(
        usage.ends_with("\n  --hard               harder\n"),
        "{usage}"
    );
}

#[test]
fn each_try_keeps_its_commands_and_its_record_if_the_game_keeps_one() {
    let answer = playtest(&Fake::default(), &input(2, |i| i.seed = Some(5)));
    let output = answer.result.unwrap().remove(0);
    let [walk, run] = &output.entrants[..] else {
        panic!("{:?}", output.entrants);
    };
    // Two commands a turn; `walk` keeps a record of each try, `run` none.
    let want = |seed: u64, turns: u32, record: Option<String>| TryKept {
        seed,
        commands: turns * 2,
        record,
    };
    assert_eq!(
        walk.tries,
        [
            want(5, 200, Some("(seed: 5)".to_owned())),
            want(6, 200, Some("(seed: 6)".to_owned()))
        ]
    );
    assert_eq!(run.tries, [want(5, 199, None), want(6, 199, None)]);
    // A record the game doesn't keep is left out of the JSON.
    let json = serde_json::to_value(&output).unwrap();
    assert_eq!(json["entrants"][0]["tries"][0]["record"], "(seed: 5)");
    let kept = json["entrants"][1]["tries"][0].as_object().unwrap();
    assert!(!kept.contains_key("record"), "{kept:?}");
}

#[test]
fn each_entrant_counts_its_outcomes_and_spreads_its_numbers() {
    let answer = playtest(&Fake::default(), &input(3, |_| {}));
    let walk = &answer.result.unwrap()[0].entrants[0];
    assert_eq!(walk.outcomes, BTreeMap::from([("Won".to_owned(), 3)]));
    let turns = walk.turns.clone().unwrap();
    assert_eq!((turns.min, turns.max, turns.total), (200, 200, 600));
    assert!((turns.mean - 200.0).abs() < f64::EPSILON);
    assert_eq!(walk.measures["won"].total, 3);
    let unfinished = fake(FakePlaytest {
        outcome: None,
        ..FakePlaytest::default()
    });
    let answer = playtest(&unfinished, &input(2, |_| {}));
    let walk = &answer.result.unwrap()[0].entrants[0];
    assert_eq!(walk.outcomes, BTreeMap::from([(UNFINISHED.to_owned(), 2)]));
    // An outcome is counted by its name, without its fields.
    for (outcome, name) in [
        (Some("Won { turn: 12 }"), "Won"),
        (Some("Caught(3)"), "Caught"),
        (Some("Draw"), "Draw"),
        (None, UNFINISHED),
    ] {
        assert_eq!(outcome_name(outcome), name);
    }
    let three = Spread::of(&[3, 5, 7]).unwrap();
    assert_eq!((three.min, three.max, three.total), (3, 7, 15));
    assert!((three.mean - 5.0).abs() < f64::EPSILON);
    assert!(Spread::of(&[]).is_none());
}

#[test]
fn a_plan_with_no_checks_judges_nothing_and_passes_when_every_try_played() {
    let unchecked = FakePlaytest {
        unchecked: true,
        ..FakePlaytest::default()
    };
    let answer = playtest(
        &fake(unchecked.clone()),
        &input(2, |i| {
            i.entrants = vec!["walk".to_owned()];
        }),
    );
    assert!(answer.ok, "{:?}", answer.error);
    let mut outputs = answer.result.unwrap();
    assert_eq!(outputs[0].report.checks, Vec::new());
    assert!(!outputs[0].report.blocked);
    outputs[0].entrants[0].seconds_per_try = 0.5;
    // The line per try, the entrant's line, then its tally, as `bots` had.
    assert_eq!(
        text(&outputs),
        format!(
            "the fake on its stage\n\n{}\nwalk · won 2/2 · turns median 200 · 0.50 s per try\n\
             outcomes: Won 2\nturns: 200–200, mean 200.00\n\
             turns: 200–200, mean 200.00, total 400, p10 200 p50 200 p90 200\n\
             won: 1–1, mean 1.00, total 2, p10 1 p50 1 p90 1\n",
            outputs[0].report
        )
    );
    assert!(
        outputs[0]
            .report
            .to_string()
            .contains("\ntry 0 · walk · Won")
    );
    // Several entrants: each tally line names its entrant.
    let answer = playtest(&fake(unchecked.clone()), &input(1, |_| {}));
    let text = text(&answer.result.unwrap());
    assert!(text.contains("\nwalk · outcomes: Won 1\n"), "{text}");
    assert!(
        text.contains("\nrun  · turns: 199–199, mean 199.00\n"),
        "{text}"
    );
    // A try that fails still fails it.
    let failing = fake(FakePlaytest {
        fail: Some(0),
        ..unchecked
    });
    let answer = playtest(&failing, &input(1, |_| {}));
    assert!(!answer.ok);
    assert_eq!(answer.code.as_deref(), Some("SH3002"));
}

/// A try of seed `seed` with `measures`.
fn tried(seed: u64, measures: &[(&str, i64)]) -> Tried {
    Tried {
        seed,
        outcome: Some("Won".to_owned()),
        turns: 1,
        measures: measures.iter().map(|&(n, v)| (n.to_owned(), v)).collect(),
    }
}

/// Four tries: `won` in two (and missing in one), `deaths` 0, 1, 5 and
/// 0, `items` 1, 3, 0 and 2, archer and scout each fallen in two, the
/// knight in none, and `fell archer turn` in three.
fn four_tries() -> Vec<Tried> {
    vec![
        tried(
            0,
            &[
                ("won", 1),
                ("deaths", 0),
                ("items", 1),
                ("fell archer turn", 1),
            ],
        ),
        tried(
            1,
            &[
                ("won", 1),
                ("deaths", 1),
                ("items", 3),
                ("fell archer", 1),
                ("fell archer turn", 4),
            ],
        ),
        tried(
            2,
            &[
                ("won", 0),
                ("deaths", 5),
                ("items", 0),
                ("fell scout", 1),
                ("fell archer", 1),
                ("fell archer turn", 6),
            ],
        ),
        tried(
            3,
            &[
                ("deaths", 0),
                ("items", 2),
                ("fell scout", 1),
                ("fell knight", 0),
            ],
        ),
    ]
}

#[test]
fn each_summary_item_reads_as_its_doc_comment_says() {
    let tries = four_tries();
    let text = |item: Summary| item.text(&tries);
    assert_eq!(text(Summary::sum("won")), "won 2/4");
    assert_eq!(
        text(Summary::sum("won").with_label(Some("wins".to_owned()))),
        "wins 2/4"
    );
    assert_eq!(
        text(Summary::spread("deaths", 3)),
        "deaths per try 0: 2  1: 1  2: 0  3+: 1"
    );
    assert_eq!(
        text(Summary::spread("deaths", 1).with_label(Some("died".to_owned()))),
        "died per try 0: 2  1+: 2"
    );
    assert_eq!(text(Summary::median("items")), "items median 1");
    assert_eq!(text(Summary::max("items")), "items max 3");
    // A missing measure is 0, and no tries give 0.
    assert_eq!(text(Summary::median("lost")), "lost median 0");
    assert_eq!(Summary::max("items").text(&[]), "items max 0");
    assert_eq!(Summary::median("items").text(&[]), "items median 0");
    assert_eq!(Summary::sum("won").text(&[]), "won 0/0");
    assert_eq!(text(Summary::most("lost ")), "most: nobody");
    // A suffix only a `Most` takes.
    assert_eq!(
        Summary::sum("won").with_skip_suffix(Some("x".to_owned())),
        Summary::sum("won")
    );
}

#[test]
fn most_leaves_out_the_suffix_and_breaks_ties_by_name() {
    let tries = four_tries();
    // `fell archer turn`, in three tries, would be the most.
    assert_eq!(Summary::most("fell ").text(&tries), "most: archer turn 3×");
    // Without it, archer and scout fell in two tries each, the knight's 0
    // isn't a fall, and archer comes first by name.
    let most = Summary::most("fell ")
        .with_skip_suffix(Some(" turn".to_owned()))
        .with_label(Some("fell most".to_owned()));
    assert_eq!(most.text(&tries), "fell most: archer 2×");
    let scout_more = [tries.clone(), vec![tried(4, &[("fell scout", 2)])]].concat();
    assert_eq!(most.text(&scout_more), "fell most: scout 3×");
}

#[test]
fn summary_items_read_from_data() {
    let items: Vec<Summary> = ron::from_str(
        r#"[
            Sum(measure: "won"),
            Spread(measure: "deaths", up_to: 3, label: Some("died")),
            Most(prefix: "fell ", skip_suffix: Some(" turn")),
            Median(measure: "items"),
            Max(measure: "items"),
        ]"#,
    )
    .unwrap();
    assert_eq!(
        items,
        [
            Summary::sum("won"),
            Summary::spread("deaths", 3).with_label(Some("died".to_owned())),
            Summary::most("fell ").with_skip_suffix(Some(" turn".to_owned())),
            Summary::median("items"),
            Summary::max("items"),
        ]
    );
    assert!(ron::from_str::<Summary>("Sum(measure: \"won\", bogus: 1)").is_err());
}

/// An entrant named `name` that played with `summary`, at 0.5 s a try.
fn played(name: &str, summary: &[&str]) -> Played {
    Played {
        name: name.to_owned(),
        label: None,
        seconds_per_try: 0.5,
        summary: summary.iter().map(|s| (*s).to_owned()).collect(),
        lines: Vec::new(),
        was: None,
        outcomes: BTreeMap::new(),
        turns: None,
        measures: BTreeMap::new(),
        quantiles: BTreeMap::new(),
        tries: Vec::new(),
    }
}

#[test]
fn a_long_line_wraps_under_its_first_item() {
    let mut long = played(
        "hardcore",
        &[
            "won 83/100",
            "deaths per try 0: 30  1: 21  2: 25  3+: 24",
            "most: scout 41×",
            "items median 1",
            "turns median 14",
        ],
    );
    long.label = Some("Classic".to_owned());
    long.was = Some("was 47/100 succeed".to_owned());
    assert_eq!(
        entrant_line(&long, 9),
        "hardcore  · Classic · won 83/100 · deaths per try 0: 30  1: 21  2: 25  3+: 24 · most: scout 41×\n\
         \x20                     items median 1 · turns median 14 · 0.50 s per try · was 47/100 succeed\n"
    );
    assert!(
        entrant_line(&long, 9)
            .lines()
            .all(|l| l.chars().count() <= 100)
    );
    assert_eq!(
        entrant_line(&played("walk", &[]), 4),
        "walk · 0.50 s per try\n"
    );
}

#[test]
fn the_history_file_is_named_by_stage_entrants_and_options() {
    let names = |list: &[&str]| -> Vec<String> { list.iter().map(|s| (*s).to_owned()).collect() };
    assert_eq!(
        history::file_name(None, &names(&["random", "walk"]), &[]),
        "stage-random+walk.jsonl"
    );
    let options: Vec<String> = [
        GameArg {
            flag: "--mode".to_owned(),
            value: Some("ca sual/2".to_owned()),
        },
        GameArg {
            flag: "--hard".to_owned(),
            value: None,
        },
    ]
    .iter()
    .map(history::option)
    .collect();
    assert_eq!(options, ["mode=ca sual/2", "hard"]);
    assert_eq!(
        history::file_name(Some("cave 2"), &names(&["a/b", "c.d"]), &options),
        "cave_2-a_b+c.d-mode=ca_sual_2-hard.jsonl"
    );
}

#[test]
fn the_utc_stamp_gives_the_date_and_time() {
    let day = 86_400;
    let stamp = history::utc_stamp;
    assert_eq!(stamp(0), "1970-01-01 00:00 UTC");
    assert_eq!(stamp(59), "1970-01-01 00:00 UTC");
    assert_eq!(stamp(60), "1970-01-01 00:01 UTC");
    assert_eq!(stamp(day - 1), "1970-01-01 23:59 UTC");
    assert_eq!(stamp(day), "1970-01-02 00:00 UTC");
    assert_eq!(stamp(30 * day), "1970-01-31 00:00 UTC");
    assert_eq!(stamp(31 * day), "1970-02-01 00:00 UTC");
    assert_eq!(stamp(364 * day), "1970-12-31 00:00 UTC");
    assert_eq!(stamp(365 * day), "1971-01-01 00:00 UTC");
    // 1972 is a leap year.
    assert_eq!(stamp(789 * day), "1972-02-29 00:00 UTC");
    assert_eq!(stamp(790 * day), "1972-03-01 00:00 UTC");
    assert_eq!(stamp(1095 * day), "1972-12-31 00:00 UTC");
    assert_eq!(stamp(1096 * day), "1973-01-01 00:00 UTC");
    // 2000 is one (by 400), 2100 isn't (by 100).
    assert_eq!(stamp(951_782_400), "2000-02-29 00:00 UTC");
    assert_eq!(stamp(4_107_456_000), "2100-02-28 00:00 UTC");
    assert_eq!(stamp(4_107_542_400), "2100-03-01 00:00 UTC");
    assert_eq!(stamp(1_790_863_500), "2026-10-01 14:05 UTC");
    assert_eq!(stamp(1_798_761_540), "2026-12-31 23:59 UTC");
    assert_eq!(stamp(1_798_761_600), "2027-01-01 00:00 UTC");
    assert!(history::now() > 1_700_000_000);
}

#[test]
fn the_commit_is_the_short_hash_or_unknown() {
    let here = history::git_commit(Path::new(env!("CARGO_MANIFEST_DIR")));
    assert!(
        here.len() >= 7 && here.chars().all(|c| c.is_ascii_hexdigit()),
        "{here}"
    );
    assert_eq!(
        history::git_commit(Path::new("no/such/folder/anywhere")),
        "unknown"
    );
}

/// An empty folder for `name`'s files.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("shuyi-playtest-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn the_history_keeps_every_run_and_the_next_says_what_it_was() {
    let root = scratch("kept");
    let game = fake(FakePlaytest::default());
    let both = input(2, |i| i.history = Some("kept".to_owned()));
    let first = kept(&game, &root, &both);
    assert!(first.ok, "{:?}", first.error);
    let first = first.result.unwrap();
    assert_eq!(first[0].previous, None);
    assert!(first[0].entrants.iter().all(|p| p.was.is_none()));
    let file = root.join("kept").join("stage-walk+run.jsonl");
    assert!(file.is_file());

    let second = kept(&game, &root, &both).result.unwrap();
    let previous = second[0].previous.clone().unwrap();
    let last = history::last(&file).unwrap();
    assert_eq!(std::fs::read_to_string(&file).unwrap().lines().count(), 2);
    assert_eq!(last.output.previous.as_ref(), Some(&previous));
    assert_eq!(last.entrants, ["walk", "run"]);
    assert_eq!(last.title, "the fake on its stage");
    // The history keeps no try's commands or record, only the tally.
    assert!(last.output.entrants.iter().all(|p| p.tries.is_empty()));
    assert_eq!(last.output.entrants[0].outcomes["Won"], 2);
    assert!(first[0].entrants.iter().all(|p| p.tries.len() == 2));
    assert!(previous.date.ends_with(" UTC"), "{}", previous.date);
    // Each has a rate check: its successes then.
    let was: Vec<Option<&str>> = second[0]
        .entrants
        .iter()
        .map(|p| p.was.as_deref())
        .collect();
    assert_eq!(was, [Some("was 2/2 succeed"), Some("was 2/2 succeed")]);
    let mut outputs = second.clone();
    for p in &mut outputs[0].entrants {
        p.seconds_per_try = 0.5;
    }
    let text = text(&outputs);
    assert!(
        text.contains(
            "\nwalk · won 2/2 · turns median 200 · 0.50 s per try · was 2/2 succeed\n\
             run  · fast · 0.50 s per try · was 2/2 succeed\n\
             previous "
        ),
        "{text}"
    );
    assert!(
        text.ends_with(&format!(
            "previous {} · commit {}\n",
            previous.date, previous.commit
        )),
        "{text}"
    );
    // Brief: no line per try, and the rest.
    let brief = brief(&outputs);
    assert!(text.contains("\ntry 0 · walk"), "{text}");
    assert!(!brief.contains("try 0"), "{brief}");
    assert!(brief.contains("walk · won 2/2"), "{brief}");
    assert!(brief.contains("\nprevious "), "{brief}");

    // Other entrants: another file, and nothing to compare with.
    let walk = input(2, |i| {
        i.history = Some("kept".to_owned());
        i.entrants = vec!["walk".to_owned()];
    });
    let alone = kept(&game, &root, &walk).result.unwrap();
    assert_eq!(alone[0].previous, None);
    assert_eq!(alone[0].entrants[0].was, None);
    assert!(root.join("kept").join("stage-walk.jsonl").is_file());
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn each_run_kept_carries_the_builds_stamp_and_older_lines_still_read() {
    let root = scratch("stamped");
    let made = stamp("0.1.0", "demo", ContentHash(3));
    let mut game = fake(FakePlaytest::default());
    game.made = Some(made.clone());
    let both = input(2, |i| i.history = Some("kept".to_owned()));
    assert!(kept(&game, &root, &both).ok);
    let file = root.join("kept").join("stage-walk+run.jsonl");
    let last = history::last(&file).unwrap();
    assert_eq!(last.made, Some(made));
    // A line with no stamp, as kept before stamps, still reads.
    let mut line: serde_json::Value =
        serde_json::from_str(std::fs::read_to_string(&file).unwrap().trim()).unwrap();
    line.as_object_mut().unwrap().remove("made");
    std::fs::write(&file, format!("{line}\n")).unwrap();
    assert_eq!(history::last(&file).unwrap().made, None);
    // A game that gives no stamp keeps none.
    game.made = None;
    assert!(kept(&game, &root, &both).ok);
    assert_eq!(history::last(&file).unwrap().made, None);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_run_kept_before_the_interval_still_reads_and_says_what_it_was() {
    let root = scratch("unsure");
    let game = fake(FakePlaytest::default());
    let both = input(2, |i| i.history = Some("kept".to_owned()));
    assert!(kept(&game, &root, &both).ok);
    let file = root.join("kept").join("stage-walk+run.jsonl");
    // The line as a run kept it before rates had an interval.
    let mut line: serde_json::Value =
        serde_json::from_str(std::fs::read_to_string(&file).unwrap().trim()).unwrap();
    let mut stripped = 0;
    for check in line["output"]["report"]["checks"].as_array_mut().unwrap() {
        // `get_mut`, not indexing, which would add a `Rate` to a median.
        let rate = check.get_mut("found").and_then(|f| f.get_mut("Rate"));
        if let Some(rate) = rate.and_then(serde_json::Value::as_object_mut) {
            stripped += usize::from(rate.remove("interval").is_some());
        }
    }
    assert_eq!(stripped, 2, "{line}");
    std::fs::write(&file, format!("{line}\n")).unwrap();
    let last = history::last(&file).unwrap();
    assert!(
        last.output.report.checks.iter().all(|j| !matches!(
            j.found,
            Found::Rate {
                interval: Some(_),
                ..
            }
        )),
        "{:?}",
        last.output.report.checks
    );
    let next = kept(&game, &root, &both).result.unwrap();
    assert_eq!(next[0].entrants[0].was.as_deref(), Some("was 2/2 succeed"));
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn an_entrant_with_no_rate_check_was_its_first_summary_item() {
    let game = fake(FakePlaytest::default());
    let mut now = playtest(&game, &input(3, |_| {})).result.unwrap().remove(0);
    let mut before = now.clone();
    before.entrants[0].summary = vec!["won 2/3".to_owned()];
    // With rate checks now, the rate then.
    assert_eq!(
        was(&now, &before, "walk").as_deref(),
        Some("was 3/3 succeed")
    );
    // With none, the first summary item then; none for an entrant with
    // none, or who didn't play then.
    now.report.checks.clear();
    assert_eq!(was(&now, &before, "walk").as_deref(), Some("was won 2/3"));
    assert_eq!(was(&now, &before, "run"), None);
    before.entrants.remove(0);
    assert_eq!(was(&now, &before, "walk"), None);
    // A rate check now and none then: nothing to say.
    let rated = playtest(&game, &input(3, |_| {})).result.unwrap().remove(0);
    let mut unrated = rated.clone();
    unrated.report.checks.clear();
    assert_eq!(was(&rated, &unrated, "walk"), None);
}

#[test]
fn no_history_writes_nothing_and_a_history_that_cant_be_written_fails() {
    let root = scratch("unkept");
    let game = fake(FakePlaytest::default());
    let none = kept(&game, &root, &input(1, |i| i.no_history = true));
    assert!(none.ok);
    assert!(std::fs::read_dir(&root).unwrap().next().is_none());
    // The history's folder is a file.
    std::fs::write(root.join("blocked"), "").unwrap();
    let answer = kept(
        &game,
        &root,
        &input(1, |i| i.history = Some("blocked".to_owned())),
    );
    assert!(!answer.ok);
    assert_eq!(answer.code.as_deref(), Some(codes::FILE.0));
    let error = answer.error.unwrap();
    let file = root.join("blocked").join("stage-walk+run.jsonl");
    assert!(
        error.starts_with(&format!("history {}: ", file.display())),
        "{error}"
    );
    assert!(answer.result.is_some());
    // A failed playtest keeps nothing.
    let failed = kept(&game, &root, &input(0, |_| {}));
    assert!(failed.result.is_none());
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_time_limit_stops_with_the_seeds_every_entrant_finished() {
    // Two entrants' 40 tries of 20 ms each, on one thread: 1.6 seconds in
    // all, cut at 1.
    let game = fake(FakePlaytest {
        sleep: Duration::from_millis(20),
        ..FakePlaytest::default()
    });
    let timed = playtest(
        &game,
        &input(40, |i| {
            i.threads = Some(1);
            i.time = Some(1);
        }),
    );
    let output = &timed.result.as_ref().unwrap()[0];
    let played = output.tries_played;
    assert!(played < 40, "{played} tries in a second");
    assert!(output.seconds >= 1.0, "{}", output.seconds);
    for entrant in &output.report.entrants {
        assert_eq!(entrant.tries.len(), played as usize, "{}", entrant.name);
    }
    assert!(
        timed.limits[0].starts_with("the time limit of 1 seconds ran out: each entrant played"),
        "{:?}",
        timed.limits
    );
    // Its report is the one that many tries give.
    if played > 0 {
        let fast = fake(FakePlaytest::default());
        let untimed = playtest(&fast, &input(played, |i| i.threads = Some(1)));
        assert_eq!(untimed.result.unwrap()[0].report, output.report);
    }
}

#[test]
fn a_time_too_long_to_count_is_refused() {
    let answer = playtest(&Fake::default(), &input(5, |i| i.time = Some(u64::MAX)));
    assert_eq!(answer.code.as_deref(), Some("SH0001"), "{answer:?}");
    assert_eq!(answer.error.as_deref(), Some("time: too long a limit"));
}

#[test]
fn a_time_already_out_plays_nothing_and_a_long_one_changes_nothing() {
    let game = staged(&["cave", "lake"]);
    let none = playtest(
        &game,
        &input(5, |i| {
            i.every_stage = true;
            i.time = Some(0);
        }),
    );
    let outputs = none.result.as_ref().unwrap();
    // The first stage is started, with no try; the next isn't reached.
    assert_eq!(outputs.len(), 1);
    assert_eq!(outputs[0].tries_played, 0);
    assert!(
        none.limits.iter().any(|l| l.contains("the stages lake")),
        "{:?}",
        none.limits
    );
    let long = playtest(
        &game,
        &input(5, |i| {
            i.every_stage = true;
            i.time = Some(3600);
        }),
    );
    let free = playtest(&game, &input(5, |i| i.every_stage = true));
    let reports = |answer: &Answer<Vec<PlaytestOutput>>| -> Vec<PlaytestReport> {
        let outputs = answer.result.as_ref().unwrap();
        outputs.iter().map(|o| o.report.clone()).collect()
    };
    assert_eq!(reports(&long), reports(&free));
    assert_eq!(long.limits, free.limits);
    assert!(long.result.unwrap().iter().all(|o| o.tries_played == 5));
}

#[test]
fn a_playtest_says_how_many_tries_have_ended_as_they_do() {
    let heard = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let into = std::rc::Rc::clone(&heard);
    crate::progress::reporting(
        move |step| into.borrow_mut().push(step.clone()),
        || playtest(&Fake::default(), &input(3, |i| i.threads = Some(2))),
    );
    let heard = heard.borrow();
    // Two entrants of three tries: from none of the six to all.
    let counts: Vec<(u64, Option<u64>)> = heard.iter().map(|s| (s.done, s.total)).collect();
    assert_eq!(counts.first(), Some(&(0, Some(6))));
    assert_eq!(counts.last(), Some(&(6, Some(6))));
    assert_eq!(heard.last().unwrap().message, "tries 6/6");
}

#[test]
fn each_entrant_reports_its_measures_quantiles() {
    let answer = playtest(&Fake::default(), &input(10, |_| {}));
    let output = answer.result.unwrap().remove(0);
    let walk = &output.entrants[0];
    // The fake's `walk` takes 200 turns a try, and wins every one.
    assert_eq!(walk.quantiles["turns"], [200, 200, 200]);
    assert_eq!(walk.quantiles["won"], [1, 1, 1]);
    let json = serde_json::to_value(&output).unwrap();
    assert_eq!(
        json["entrants"][0]["quantiles"]["turns"],
        serde_json::json!([200, 200, 200])
    );
    assert!(
        tally_lines(walk, None)
            .contains("turns: 200–200, mean 200.00, total 2000, p10 200 p50 200 p90 200"),
        "{}",
        tally_lines(walk, None)
    );
}

#[test]
fn a_changed_quantile_is_named_in_the_was_line() {
    let band = shuyi_core::bots::playtest::Band { min: 0, max: 1000 };
    let with = |value: i64| {
        let mut output = playtest(&Fake::default(), &input(3, |_| {}))
            .result
            .unwrap()
            .remove(0);
        let check = Check::quantile("walk", "turns", 90, band);
        let tries: Vec<Tried> = (0..3)
            .map(|seed| tried(seed, &[("turns", value)]))
            .collect();
        output.report = judge(vec![("walk".to_owned(), tries)], &[check]).unwrap();
        output.entrants[0].summary.clear();
        output
    };
    let (now, before) = (with(120), with(150));
    assert_eq!(
        was(&now, &before, "walk").as_deref(),
        Some("was p90 of turns 150")
    );
    // Unchanged: nothing to say.
    assert_eq!(was(&now, &with(120), "walk"), None);
}

#[test]
fn a_plan_that_keeps_no_commands_keeps_no_record() {
    let make = |keep: bool| {
        let each: crate::game::PlayTry = Box::new(|_, seed, turns| {
            let tried = tried(seed, &[]);
            let mut one = PlayedTry::new(Tried { turns, ..tried }, 5);
            one.record = Some(format!("(seed: {seed})"));
            Ok(one)
        });
        let mut plan = PlaytestPlan::new(
            "p",
            vec![("a".to_owned(), None)],
            Box::new(|_| Vec::new()),
            each,
        );
        plan.keep_commands = keep;
        plan
    };
    let tries = Tries::new(2);
    let kept = |keep: bool| {
        let mut heard = |_: usize, _: usize| {};
        play(&make(keep), &[0], &tries, 1, None, &mut heard)
            .unwrap()
            .entrants
            .remove(0)
            .tries
    };
    assert_eq!(kept(true)[0].record.as_deref(), Some("(seed: 0)"));
    let lean = kept(false);
    assert_eq!(lean[0].record, None);
    // The count of commands stays.
    assert_eq!(lean[0].commands, 5);
}
