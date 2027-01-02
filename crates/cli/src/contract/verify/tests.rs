use std::path::{Path, PathBuf};

use super::*;
use crate::contract::check::{CheckInput, check};
use crate::contract::fake::Fake;
use crate::project::{Config, Project};

/// A fresh folder named after `name`, holding `play` as its `play.ron`
/// if given.
fn game_folder(name: &str, play: Option<&str>) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("shuyi-verify-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    if let Some(play) = play {
        fs::write(dir.join(FILE), play).unwrap();
    }
    dir
}

/// The fake game's guide: it opens on `stage`, its scene's data
/// `{"turn": 1}`, its frame `AB`.
const PLAY: &str = r#"// The fake's play guide.
(
    about: "Take turns.",
    win: [Is("/scene/data/turn", "1")],
    lose: [Is("/top_screen", "over")],
    scenarios: [
        (name: "opens on the stage", steps: [act("Confirm")],
         expect: [Is("/top_screen", "stage"), Has("/scene")]),
        (name: "starts on turn one", start: [(flag: "--seed", value: "3")],
         steps: [keys("Enter Up"), wait(0.5)],
         expect: [Is("/scene/data/turn", "1"), Holds("/frame", "AB"), Is("/frames", "34")]),
    ],
)
"#;

#[test]
fn a_play_file_reads_with_its_steps_and_expectations() {
    let file = parse(PLAY).unwrap();
    assert_eq!(file.about, "Take turns.");
    assert_eq!(
        file.win,
        [Expect::Is("/scene/data/turn".into(), "1".into())]
    );
    assert_eq!(file.scenarios.len(), 2);
    let second = &file.scenarios[1];
    assert_eq!(
        second.steps,
        [Step::Keys("Enter Up".into()), Step::Wait(0.5)]
    );
    assert_eq!(second.start[0].value.as_deref(), Some("3"));
    assert!(!second.has_until());
    // The least a file holds: what the game is.
    let bare = parse(r#"(about: "A toy.")"#).unwrap();
    assert!(bare.win.is_empty() && bare.lose.is_empty() && bare.scenarios.is_empty());
}

#[test]
fn a_broken_play_file_names_its_line() {
    let unknown = parse("(\n    about: \"x\",\n    goal: [],\n)").unwrap_err();
    assert_eq!(unknown.file, FILE);
    assert_eq!(unknown.line, Some(3), "{unknown:?}");
    assert!(unknown.message.contains("goal"), "{unknown:?}");
    assert_eq!(unknown.code, Some(shuyi_assets::error::codes::PARSE));
    let misspelled = parse("(about: \"x\", lose: [Was(\"/a\", \"1\")])").unwrap_err();
    assert!(misspelled.message.contains("Was"), "{misspelled:?}");
    let twice = parse(
        "(about: \"x\", scenarios: [\n  (name: \"a\"),\n  (name: \"b\"),\n  (name: \"a\", steps: []),\n])",
    )
    .unwrap_err();
    assert_eq!(twice.message, "scenario \"a\" is named twice");
    // The second one's line: the one to rename.
    assert_eq!(twice.line, Some(4));
    let nameless = parse("(about: \"x\", scenarios: [(name: \" \")])").unwrap_err();
    assert_eq!(nameless.message, "a scenario has no name");
    let bad_key =
        parse("(about: \"k\",\n scenarios: [(name: \"k\", steps: [keys(\"Nope\")])])").unwrap_err();
    assert!(
        bad_key.message.starts_with("scenario \"k\": step 1: keys:"),
        "{bad_key:?}"
    );
    assert_eq!(bad_key.line, Some(2));
}

#[test]
fn a_game_with_no_play_file_passes_with_a_limit() {
    let dir = game_folder("none", None);
    let answer = verify(&Fake::default(), &dir, &VerifyInput::default());
    assert!(answer.ok);
    assert_eq!(answer.limits, [NO_FILE]);
    assert_eq!(answer.result.unwrap().scenarios, []);
    assert_eq!(read(&dir).unwrap(), None);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn every_scenario_plays_in_a_fresh_game_and_passes_when_its_expectations_hold() {
    let dir = game_folder("pass", Some(PLAY));
    let answer = verify(&Fake::default(), &dir, &VerifyInput::default());
    assert!(answer.ok, "{answer:?}");
    let output = answer.result.unwrap();
    let names: Vec<&str> = output.scenarios.iter().map(|v| v.name.as_str()).collect();
    assert_eq!(names, ["opens on the stage", "starts on turn one"]);
    assert!(
        output
            .scenarios
            .iter()
            .all(|v| v.passed && v.failure.is_none())
    );
    // The file's win held at the end of each.
    assert_eq!(output.scenarios[0].outcome.as_deref(), Some("won"));
    assert!(text(&output).ends_with("2 of 2 scenario(s) passed\n"));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_failed_expectation_names_the_scenario_the_pointer_the_value_and_the_frame() {
    let play = PLAY.replace(
        r#"Is("/scene/data/turn", "1"), Holds"#,
        r#"Is("/scene/data/turn", "4"), Holds"#,
    );
    let dir = game_folder("fail", Some(&play));
    let answer = verify(&Fake::default(), &dir, &VerifyInput::default());
    assert!(!answer.ok);
    assert_eq!(answer.code, None, "a failure, not an error");
    let output = answer.result.unwrap();
    let failed = &output.scenarios[1];
    assert_eq!(failed.name, "starts on turn one");
    assert!(!failed.passed);
    let failure = failed.failure.as_ref().unwrap();
    assert_eq!(
        failure.expectation.as_deref(),
        Some(r#"Is("/scene/data/turn", "4")"#)
    );
    assert_eq!(failure.why, "/scene/data/turn is 1, not 4");
    assert_eq!(failure.found, Some(serde_json::json!(1)));
    // The frame's characters, without its colours.
    assert_eq!(failure.frame.as_deref(), Some("AB"));
    let shown = text(&output);
    assert!(shown.contains("FAIL  starts on turn one"), "{shown}");
    assert!(
        shown.contains(r#"expected Is("/scene/data/turn", "4")"#),
        "{shown}"
    );
    assert!(shown.contains("      | AB\n"), "{shown}");
    assert!(shown.ends_with("1 of 2 scenario(s) passed\n"), "{shown}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn scenarios_are_picked_by_name_and_an_unknown_name_is_refused() {
    let dir = game_folder("pick", Some(PLAY));
    let mut input = VerifyInput {
        scenarios: vec!["starts on turn one".to_owned()],
        ..VerifyInput::default()
    };
    let answer = verify(&Fake::default(), &dir, &input);
    let names: Vec<String> = answer
        .result
        .unwrap()
        .scenarios
        .into_iter()
        .map(|v| v.name)
        .collect();
    assert_eq!(names, ["starts on turn one"]);
    input.scenarios = vec!["flies".to_owned()];
    let refused = verify(&Fake::default(), &dir, &input);
    assert_eq!(refused.code.as_deref(), Some("SH0001"));
    assert_eq!(
        refused.error.as_deref(),
        Some(
            "no scenario \"flies\" in play.ron; its scenarios are \"opens on the stage\", \
             \"starts on turn one\""
        )
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_scenario_that_cant_play_fails_saying_why() {
    let play = r#"(about: "x", lose: [Is("/scene/data/turn", "1")], scenarios: [
        (name: "jumps", steps: [act("Jump")]),
        (name: "waits for its end", steps: [], until: ("/over", "true", 30.0)),
        (name: "starts oddly", start: [(flag: "--bogus")]),
    ])"#;
    let dir = game_folder("stopped", Some(play));
    let answer = verify(&Fake::default(), &dir, &VerifyInput::default());
    assert!(!answer.ok);
    let output = answer.result.unwrap();
    let why: Vec<&str> = (output.scenarios.iter())
        .map(|v| v.failure.as_ref().unwrap().why.as_str())
        .collect();
    assert!(
        why[0].starts_with("step 1: act: no action `Jump`"),
        "{why:?}"
    );
    assert_eq!(why[1], format!("until: {NEEDS_UNTIL}"));
    assert!(why[2].starts_with("start: "), "{why:?}");
    assert!(
        output
            .scenarios
            .iter()
            .all(|v| v.outcome.is_none() && v.failure.as_ref().unwrap().expectation.is_none())
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_lose_side_is_the_outcome_when_it_holds_and_the_win_doesnt() {
    let play = r#"(about: "x", win: [Is("/top_screen", "won")],
        lose: [Is("/scene/data/turn", "1")], scenarios: [(name: "a")])"#;
    let dir = game_folder("lost", Some(play));
    let answer = verify(&Fake::default(), &dir, &VerifyInput::default());
    let output = answer.result.unwrap();
    assert_eq!(output.scenarios[0].outcome.as_deref(), Some("lost"));
    assert!(text(&output).starts_with("pass  a (lost)\n"));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_game_that_offers_no_session_fails_the_answer() {
    let dir = game_folder("unsupported", Some(PLAY));
    let game = Fake {
        session: Err(crate::game::unsupported("run and scene", "session")),
        ..Fake::default()
    };
    let answer = verify(&game, &dir, &VerifyInput::default());
    assert_eq!(answer.code.as_deref(), Some("SH3001"));
    let broken = Fake {
        session: Err("the map doesn't load".to_owned()),
        ..Fake::default()
    };
    let answer = verify(&broken, &dir, &VerifyInput::default());
    let output = answer.result.unwrap();
    assert_eq!(
        output.scenarios[0].failure.as_ref().unwrap().why,
        "the map doesn't load"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_broken_play_file_fails_verify_and_check_with_its_line() {
    let dir = game_folder("broken", Some("(\n  about: \"x\",\n  goal: [],\n)"));
    let answer = verify(&Fake::default(), &dir, &VerifyInput::default());
    assert_eq!(answer.code.as_deref(), Some("SH2001"));
    let error = answer.error.unwrap();
    assert!(error.starts_with("play.ron:3:"), "{error}");
    let input = CheckInput {
        project: Some(Project {
            root: dir.clone(),
            config: Config::default(),
        }),
        ..CheckInput::default()
    };
    let checked = check(&Fake::default(), &input);
    assert!(!checked.ok);
    let errors = checked.result.unwrap().errors;
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!((errors[0].file.as_str(), errors[0].line), (FILE, Some(3)));
    // A good one passes `check`.
    fs::write(dir.join(FILE), PLAY).unwrap();
    assert!(check(&Fake::default(), &input).ok);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_guide_says_what_the_game_is_its_controls_its_ends_and_its_scenarios() {
    let dir = game_folder("guide", Some(PLAY));
    let input = VerifyInput {
        guide: true,
        ..VerifyInput::default()
    };
    let game = Fake {
        controls: Some(Ok(())),
        ..Fake::default()
    };
    let answer = verify(&game, &dir, &input);
    assert!(answer.ok);
    assert_eq!(answer.limits, Vec::<String>::new());
    let output = answer.result.unwrap();
    assert_eq!(output.scenarios, []);
    let guide = output.guide.clone().unwrap();
    assert!(guide.starts_with("about: Take turns.\n"), "{guide}");
    // The fake's controls: a title that declares nothing, and a keymap
    // with no keys but the fixed one (Esc cancels everywhere).
    assert!(
        guide.contains("  title:\n    CursorLeft: no key\n"),
        "{guide}"
    );
    assert!(guide.contains("\n    Cancel: Escape\n"), "{guide}");
    assert!(
        guide.contains("won when: /scene/data/turn is 1\n"),
        "{guide}"
    );
    assert!(
        guide.contains("lost when: /top_screen is over\n"),
        "{guide}"
    );
    assert!(
        guide.contains(
            "  - starts on turn one: start with --seed 3; keys Enter Up, wait 0.5 s; then \
             /scene/data/turn is 1 and /frame holds AB and /frames is 34\n"
        ),
        "{guide}"
    );
    assert_eq!(text(&output), guide);
    // With no controls offered, and no play.ron, it says so.
    let bare = game_folder("guide-bare", None);
    let answer = verify(&Fake::default(), &bare, &input);
    assert!(answer.ok);
    assert_eq!(answer.limits.len(), 2, "{:?}", answer.limits);
    let guide = answer.result.unwrap().guide.unwrap();
    assert!(
        guide.contains("(the game's tools don't list them)"),
        "{guide}"
    );
    assert!(!guide.contains("won when"), "{guide}");
    let _ = fs::remove_dir_all(&dir);
    let _ = fs::remove_dir_all(&bare);
}

#[test]
fn the_guide_words_every_kind_of_step() {
    let words: Vec<String> = [
        Step::Keys("Enter".into()),
        Step::Pad("South".into()),
        Step::Act("Confirm".into()),
        Step::Wait(1.5),
        Step::Crank(30.0),
        Step::Debug("grid".into()),
        Step::Drop("a.txt".into()),
    ]
    .iter()
    .map(step_words)
    .collect();
    assert_eq!(
        words,
        [
            "keys Enter",
            "pad South",
            "press Confirm",
            "wait 1.5 s",
            "crank 30 degrees",
            "debug grid",
            "drop a.txt",
        ]
    );
}

#[test]
fn the_arguments_pick_scenarios_and_the_guide() {
    let args = |items: &[&str]| -> Vec<String> { items.iter().map(|s| (*s).to_owned()).collect() };
    let input = parse_args(&args(&["--scenario", "a", "--guide", "--scenario", "b c"])).unwrap();
    assert_eq!(input.scenarios, ["a", "b c"]);
    assert!(input.guide);
    assert_eq!(parse_args(&[]).unwrap(), VerifyInput::default());
    assert_eq!(
        parse_args(&args(&["--scenario"])),
        Err("--scenario needs a scenario's name".to_owned())
    );
    assert_eq!(
        parse_args(&args(&["a"])),
        Err("unknown argument: a".to_owned())
    );
    assert!(usage("cargo shuyi").starts_with("usage: cargo shuyi verify "));
}

#[test]
fn a_found_null_reads_back_as_found() {
    let read = |json: &str| serde_json::from_str::<Failure>(json).unwrap().found;
    assert_eq!(read(r#"{"why": "x", "found": null}"#), Some(Value::Null));
    assert_eq!(
        read(r#"{"why": "x", "found": 3}"#),
        Some(serde_json::json!(3))
    );
    assert_eq!(read(r#"{"why": "x"}"#), None);
}

#[test]
fn a_play_file_that_isnt_a_readable_file_is_an_error_not_a_missing_one() {
    let folder = game_folder("folder", None);
    fs::create_dir(folder.join(FILE)).unwrap();
    let error = read(&folder).unwrap_err();
    assert_eq!(error.code, Some(PARSE));
    assert!(error.message.contains("no file"), "{error:?}");
    let answer = verify(&Fake::default(), &folder, &VerifyInput::default());
    assert_eq!(answer.code.as_deref(), Some("SH2001"));
    let not_text = game_folder("not-text", None);
    fs::write(not_text.join(FILE), [0xff, 0xfe, b'(']).unwrap();
    let input = CheckInput {
        project: Some(Project {
            root: not_text.clone(),
            config: Config::default(),
        }),
        ..CheckInput::default()
    };
    let errors = check(&Fake::default(), &input).result.unwrap().errors;
    assert_eq!(errors[0].code.as_deref(), Some("SH2001"), "{errors:?}");
    let _ = fs::remove_dir_all(&folder);
    let _ = fs::remove_dir_all(&not_text);
}

#[test]
fn a_dropped_file_is_the_projects_whatever_folder_the_tools_run_in() {
    let dir = game_folder(
        "drop",
        Some(r#"(about: "x", scenarios: [(name: "drops", steps: [drop("level.txt")])])"#),
    );
    fs::write(dir.join("level.txt"), "a level").unwrap();
    // The tools run in another folder: the file is still the project's.
    assert!(!Path::new("level.txt").exists());
    let answer = verify(&Fake::default(), &dir, &VerifyInput::default());
    assert!(answer.ok, "{answer:?}");
    let script = Script::new(vec![Step::Drop("level.txt".into()), Step::Wait(1.0)]);
    let rooted = crate::frame_png::rooted(&script, &dir).unwrap().steps;
    assert_eq!(
        rooted[0],
        Step::Drop(dir.join("level.txt").display().to_string())
    );
    assert_eq!(rooted[1], Step::Wait(1.0));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_game_that_panics_fails_its_scenario_with_the_panic() {
    let dir = game_folder("panics", Some(PLAY));
    let mut session = crate::contract::fake::FakeSession::on("stage", "map");
    session.panics = Some("the map has no floor");
    let game = Fake {
        session: Ok(session),
        ..Fake::default()
    };
    let answer = verify(&game, &dir, &VerifyInput::default());
    assert!(!answer.ok);
    let output = answer.result.unwrap();
    let why = &output.scenarios[0].failure.as_ref().unwrap().why;
    assert!(why.starts_with("the game panicked"), "{why}");
    assert!(why.ends_with(": the map has no floor"), "{why}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_step_that_cant_play_fails_its_scenario_with_the_step_and_the_frame() {
    let dir = game_folder("cant-play", Some(PLAY));
    let mut session = crate::contract::fake::FakeSession::on("stage", "map");
    let why = "act: Confirm has neither a key nor a button in the player's keymap now";
    session.fails = Some((1, why));
    let game = Fake {
        session: Ok(session),
        ..Fake::default()
    };
    let answer = verify(&game, &dir, &VerifyInput::default());
    assert!(!answer.ok);
    assert_eq!(answer.code, None, "a failure, not an error");
    let output = answer.result.unwrap();
    let failed = output.scenarios[0].failure.as_ref().unwrap();
    assert_eq!(
        failed.why,
        format!("step 1: {why} ({})", super::run::stopped_on(0))
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_verdict_says_what_its_run_couldnt_show() {
    let dir = game_folder("quit", Some(PLAY));
    let mut session = crate::contract::fake::FakeSession::on("stage", "map");
    session.quit = Some(1);
    let game = Fake {
        session: Ok(session),
        ..Fake::default()
    };
    let output = verify(&game, &dir, &VerifyInput::default()).result.unwrap();
    let limits = &output.scenarios[0].limits;
    assert!(
        limits
            .iter()
            .any(|l| l.starts_with("the game asked to quit on frame 1")),
        "{limits:?}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_frames_characters_end_at_the_colours_of_as_many_rows() {
    let frame = "ab\n--- colours ---\ncd\n--- colours ---\naa\naa\naa\n--- legend ---\na = x\n";
    assert_eq!(characters(frame), "ab\n--- colours ---\ncd");
    assert_eq!(characters("--- colours ---\n--- legend ---\n"), "");
    assert_eq!(characters("AB\n--- colours ---\nab\n"), "AB");
}

#[test]
fn a_game_that_panics_as_it_starts_fails_each_scenario_and_verify_goes_on() {
    let dir = game_folder("start-panics", Some(PLAY));
    let game = Fake {
        start_panics: Some("no first screen"),
        ..Fake::default()
    };
    let output = verify(&game, &dir, &VerifyInput::default()).result.unwrap();
    assert_eq!(output.scenarios.len(), 2);
    for verdict in &output.scenarios {
        let why = &verdict.failure.as_ref().unwrap().why;
        assert!(why.ends_with(": no first screen"), "{why}");
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_play_guide_drops_only_the_games_own_files() {
    for path in ["../secret.txt", "levels/../../x", "/etc/passwd", "C:/x.txt"] {
        let text = format!(
            "(about: \"x\",\n scenarios: [(name: \"d\", steps: [wait(0.1), drop({path:?})])])"
        );
        let error = parse(&text).unwrap_err();
        assert!(
            error
                .message
                .starts_with(&format!("scenario \"d\": step 2: drop: {path} leaves")),
            "{path}: {error:?}"
        );
        assert_eq!(error.line, Some(2));
    }
    assert!(
        parse(r#"(about: "x", scenarios: [(name: "d", steps: [drop("levels/one.txt")])])"#).is_ok()
    );
}

#[test]
fn a_game_that_quits_passes_only_a_scenario_about_quitting() {
    let play = r#"(about: "x", scenarios: [
        (name: "plays", expect: [Is("/top_screen", "stage")]),
        (name: "quits", expect: [Has("/quit")]),
    ])"#;
    let dir = game_folder("quits", Some(play));
    let mut session = crate::contract::fake::FakeSession::on("stage", "map");
    session.quit = Some(1);
    let game = Fake {
        session: Ok(session),
        ..Fake::default()
    };
    let output = verify(&game, &dir, &VerifyInput::default()).result.unwrap();
    let plays = &output.scenarios[0];
    assert!(!plays.passed);
    let why = &plays.failure.as_ref().unwrap().why;
    assert!(
        why.starts_with("the game asked to quit on frame 1"),
        "{why}"
    );
    assert!(output.scenarios[1].passed, "{output:?}");
    let _ = fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn a_link_out_of_the_games_folder_is_refused() {
    let outside = game_folder("outside", None);
    fs::write(outside.join("secret.txt"), "not the game's").unwrap();
    let dir = game_folder(
        "linked",
        Some(r#"(about: "x", scenarios: [(name: "drops", steps: [drop("level.txt")])])"#),
    );
    std::os::unix::fs::symlink(outside.join("secret.txt"), dir.join("level.txt")).unwrap();
    let output = verify(&Fake::default(), &dir, &VerifyInput::default())
        .result
        .unwrap();
    let why = &output.scenarios[0].failure.as_ref().unwrap().why;
    assert!(why.contains("leads outside the game's folder"), "{why}");
    // A play.ron that is a link out of the folder doesn't read.
    fs::write(outside.join(FILE), PLAY).unwrap();
    fs::remove_file(dir.join(FILE)).unwrap();
    std::os::unix::fs::symlink(outside.join(FILE), dir.join(FILE)).unwrap();
    let error = read(&dir).unwrap_err();
    assert!(
        error.message.contains("outside the game's folder"),
        "{error:?}"
    );
    let _ = fs::remove_dir_all(&dir);
    let _ = fs::remove_dir_all(&outside);
}

#[cfg(unix)]
#[test]
fn a_play_ron_linked_to_nothing_is_broken_not_missing() {
    let dir = game_folder("dangling", None);
    std::os::unix::fs::symlink(dir.join("gone.ron"), dir.join(FILE)).unwrap();
    let error = read(&dir).unwrap_err();
    assert!(error.message.contains("a link to nothing"), "{error:?}");
    assert_eq!(error.code, Some(PARSE));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn each_held_and_pointer_step_has_its_words() {
    let at = |right, double| Step::Click {
        x: 8,
        y: 16,
        right,
        double,
    };
    let name = || "Right".to_owned();
    let hold = Step::Hold {
        keys: name(),
        pad: String::new(),
        act: String::new(),
        seconds: 1.0,
    };
    for (step, words) in [
        (Step::Down(name()), "hold down Right"),
        (Step::Up(name()), "let go of Right"),
        (Step::PadDown(name()), "hold down pad Right"),
        (Step::PadUp(name()), "let go of pad Right"),
        (at(false, false), "click 8,16"),
        (at(true, false), "right-click 8,16"),
        (
            Step::ClickText {
                text: "Play".to_owned(),
                right: false,
                double: true,
            },
            "double-click \"Play\"",
        ),
        (
            Step::ClickHit {
                widget: 0,
                item: 2,
                right: true,
                double: true,
            },
            "double right-click item 0:2",
        ),
        (Step::Wheel(-1), "wheel -1"),
        (Step::LeavePointer, "the pointer leaves"),
        (Step::PointerDown, "press the pointer"),
        (Step::PointerUp, "let the pointer go"),
    ] {
        assert_eq!(step_words(&step), words);
    }
    for step in [Step::ActDown(name()), Step::ActUp(name()), hold] {
        assert!(step_words(&step).contains("Right"), "{step:?}");
    }
}
