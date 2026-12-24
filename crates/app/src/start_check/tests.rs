//! The plan, the frames, the verdict and the report. The process around
//! them (the variables, the pack, a panic, the player's folder) is
//! `tests/start_check.rs`'s.

use std::cell::Cell;
use std::rc::Rc;

use shuyi_platform::{Card, Look, Progress};
use shuyi_ui::GameHooks;
use shuyi_ui::toy::{self, Home, Toy};

use super::*;

fn look(toy: &Toy) -> Look<'_> {
    static FONT: std::sync::OnceLock<shuyi_assets::font::FontAtlasDef> = std::sync::OnceLock::new();
    let font = FONT.get_or_init(|| {
        shuyi_assets::font::FontAtlasDef::new(8, 16, std::collections::BTreeMap::default(), 16)
    });
    Look::new(font, &toy.images)
}

/// The toy, at its lobby, whose fourth item quits.
fn lobby() -> Start<Toy> {
    Start::new(Card::text("Toy"), look, |_| Ok(toy::lobby()))
}

fn plan(frames: u32, steps: Vec<Step>) -> Plan {
    Plan {
        frames,
        steps,
        ..Plan::default()
    }
}

/// Plays `start` as `plan` says: how it ended, how far it came, and the
/// frames `after` heard.
fn played(start: Start<Toy>, plan: &Plan) -> (End, Reached, u32) {
    let (mut reached, mut heard) = (Reached::default(), 0);
    let end = play(
        &mut App::new(start),
        &mut HeadlessPlatform::new(),
        plan,
        Duration::ZERO,
        &mut reached,
        &mut |_| heard += 1,
    );
    (end, reached, heard)
}

/// A folder with `files` in it.
fn folder(files: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for (name, text) in files {
        std::fs::write(dir.path().join(name), text).unwrap();
    }
    dir
}

#[test]
fn the_variables_are_read_and_an_empty_one_is_unset() {
    assert_eq!(asked_of(|_| None), None);
    assert_eq!(asked_of(|_| Some(OsString::new())), None);
    let only_frames = |name: &str| (name == FRAMES_VARIABLE).then(|| OsString::from("5"));
    assert_eq!(asked_of(only_frames), None);
    let all = asked_of(|name| Some(OsString::from(name))).unwrap();
    assert_eq!(all.report, PathBuf::from("SHUYI_START_CHECK"));
    assert_eq!(all.frames, Some(OsString::from("SHUYI_START_CHECK_FRAMES")));
    assert_eq!(all.script, Some("SHUYI_START_CHECK_SCRIPT".into()));
    assert_eq!(all.saves, Some("SHUYI_START_CHECK_SAVES".into()));
}

#[test]
fn a_plan_is_a_second_unless_said_and_a_minute_at_most() {
    let of = |frames: Option<&str>| {
        let asked = Asked {
            frames: frames.map(OsString::from),
            ..Asked::default()
        };
        Plan::read(&asked).map(|plan| plan.frames)
    };
    assert_eq!(of(None), Ok(60));
    assert_eq!(of(Some(" 3600 ")), Ok(3600));
    let refused = of(Some("3601")).unwrap_err();
    assert!(
        refused.contains("3601") && refused.contains("3600"),
        "{refused}"
    );
    for text in ["", "many", "-1", "1.5"] {
        assert!(of(Some(text)).is_err(), "{text}");
    }
}

#[test]
fn a_script_plays_a_players_steps_alone_and_counts_to_the_most() {
    let of = |script: &str| {
        let dir = folder(&[("script.ron", script)]);
        let asked = Asked {
            script: Some(dir.path().join("script.ron")),
            ..Asked::default()
        };
        Plan::read(&asked).map(|plan| (plan.frames, plan.steps.len()))
    };
    let short = r#"(steps: [keys("Enter Up"), pad("South+East"), act("Confirm"), wait(0.5)])"#;
    assert_eq!(of(short), Ok((60, 4)));
    assert_eq!(of("(steps: [wait(2.0), act(\"Confirm\")])"), Ok((122, 2)));
    for (step, says) in [
        (r#"debug("grid")"#, "step 2: debug"),
        (r#"drop("a.txt")"#, "step 2: drop"),
        ("crank(30.0)", "step 2: crank"),
        ("wait(60.0)", "3602 frames"),
        (r#"keys("NoSuchKey")"#, "step 2: keys"),
        ("dance(1)", "script.ron"),
    ] {
        let refused = of(&format!(r#"(steps: [act("Confirm"), {step}])"#)).unwrap_err();
        assert!(refused.contains(says), "{refused}");
    }
    let gone = Asked {
        script: Some("no/such/script.ron".into()),
        ..Asked::default()
    };
    assert!(Plan::read(&gone).is_err());
}

#[test]
fn saves_are_copied_into_memory_and_their_folder_is_left_alone() {
    let dir = folder(&[("slot.ron", "(day: 3)"), ("other.txt", "no save")]);
    let saves = copied(dir.path()).unwrap();
    assert_eq!(saves.read("slot").unwrap().as_deref(), Some("(day: 3)"));
    assert_eq!(saves.list().unwrap(), ["slot"]);
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 2);
    let gone = copied(&dir.path().join("gone")).unwrap_err();
    assert!(gone.contains("gone"), "{gone}");
}

#[test]
fn a_game_plays_its_frames_after_its_load() {
    let (end, reached, heard) = played(lobby(), &plan(60, Vec::new()));
    assert_eq!((end, reached.frames), (End::Played, 60));
    assert_eq!(reached.screen, Some("lobby"));
    assert!(heard > 60, "the load's frames are heard too: {heard}");
}

#[test]
fn a_script_reaches_another_screen_and_the_frames_left_play_after_it() {
    let steps = vec![Step::Act("Confirm".to_owned())];
    let (end, reached, _) = played(lobby(), &plan(10, steps));
    assert_eq!((end, reached.frames), (End::Played, 10));
    assert_ne!(reached.screen, Some("lobby"));
}

#[test]
fn an_action_the_game_lacks_is_a_run_that_could_not_be_made() {
    let steps = vec![Step::Wait(0.1), Step::Act("NoSuchAction".to_owned())];
    let (end, _, _) = played(lobby(), &plan(10, steps));
    let End::NotRun(why) = end else {
        panic!("{end:?}");
    };
    assert!(why.starts_with("the script's step 2: act: "), "{why}");
    assert!(why.contains("NoSuchAction"), "{why}");
}

#[test]
fn a_game_that_quits_before_its_last_frame_fails_and_on_it_passes() {
    // Up from the first item wraps to the last, which quits.
    let quits = || {
        vec![
            Step::Act("CursorUp".to_owned()),
            Step::Act("Confirm".to_owned()),
        ]
    };
    let (end, early, _) = played(lobby(), &plan(60, quits()));
    assert_eq!(end, End::Quit);
    assert!(early.frames < 60);
    assert_eq!(early.screen, Some("lobby"));
    let mut last = plan(early.frames, quits());
    last.steps.truncate(2);
    assert_eq!(played(lobby(), &last).0, End::Played);
}

#[test]
fn a_load_that_fails_plays_nothing_and_one_that_waits_is_given_time() {
    let fails = Start::<Toy>::new(Card::text("Toy"), look, |_| Err("no palette".to_owned()));
    let (end, reached, _) = played(fails, &plan(60, Vec::new()));
    assert_eq!((end, reached.frames), (End::NotLoaded, 0));

    let waits = |frames: u32| {
        let left = Rc::new(Cell::new(frames));
        Start::<Toy>::in_steps(Card::text("Toy"), look, move |_| {
            move || {
                left.set(left.get().saturating_sub(1));
                if left.get() == 0 {
                    Progress::done(Ok(Game::new(
                        toy::ctx(),
                        Box::new(Home::default()),
                        GameHooks::default(),
                    )))
                } else {
                    Progress::Wait
                }
            }
        })
    };
    assert_eq!(played(waits(100), &plan(3, Vec::new())).0, End::Played);
    let (end, _, heard) = played(waits(u32::MAX), &plan(3, Vec::new()));
    assert_eq!((end, heard), (End::StillLoading, LOAD_FRAMES + 1));
}

#[test]
fn the_voice_manifest_is_read_as_the_shipped_program_reads_it() {
    assert_eq!(voice_manifest(None), None);
    let dir = folder(&[]);
    std::fs::create_dir(dir.path().join("en")).unwrap();
    std::fs::write(dir.path().join("en/voice.ron"), "(clips: {})").unwrap();
    let beside: &'static str = dir.path().display().to_string().leak();
    let read = |manifest| voice_manifest(Some(&VoiceFiles::new(beside, "en", manifest)));
    assert_eq!(read("voice.ron").as_deref(), Some("(clips: {})"));
    assert_eq!(read("none.ron"), None);
}

/// A report of a run that ended as `end` says, with nothing wrong.
fn report(end: End) -> Report {
    Report {
        game: "Toy",
        version: "1.2.0",
        pack: Some(Ok(("toy.pack".to_owned(), "toy 1.2.0".to_owned()))),
        refused: 0,
        frames: 60,
        reached: Reached {
            frames: 60,
            screen: Some("lobby"),
        },
        end,
        heard: Heard::default(),
    }
}

#[test]
fn each_cause_has_its_exit_code() {
    assert_eq!(report(End::Played).exit_code(), 0);
    for end in [End::NotLoaded, End::StillLoading, End::Quit] {
        assert_eq!(report(end).exit_code(), 1);
    }
    assert_eq!(report(End::NotRun("why".to_owned())).exit_code(), 2);
    assert_eq!(report(End::Panicked("why".to_owned())).exit_code(), 101);

    let mut warned = report(End::Played);
    warned.heard.warnings = 1;
    assert_eq!(warned.exit_code(), 0);
    let mut logged = report(End::Played);
    logged.heard.errors = 1;
    assert_eq!(logged.exit_code(), 1);
    let mut refused = report(End::Played);
    refused.refused = 1;
    assert_eq!(refused.exit_code(), 1);
    let mut missing = report(End::Played);
    missing.pack = Some(Err("toy.pack isn't there".to_owned()));
    assert_eq!(missing.exit_code(), 1);
    let mut embedded = report(End::Played);
    embedded.pack = None;
    assert_eq!(embedded.exit_code(), 0);
}

#[test]
fn the_report_says_what_was_started_and_what_was_not_checked() {
    let (os, arch) = (std::env::consts::OS, std::env::consts::ARCH);
    assert_eq!(
        report(End::Played).text(),
        format!(
            "shuyi start check 1\n\
             result: passed\n\
             game: Toy\n\
             version: 1.2.0\n\
             target: desktop ({os} {arch})\n\
             pack: toy.pack, stamp toy 1.2.0\n\
             frames: 60 of 60\n\
             screen: lobby\n\
             warnings: 0\n\
             errors: 0\n\
             not checked: the window, the graphics, the sound device and the controllers\n"
        )
    );
    let mut bad = report(End::Panicked("two\nlines".to_owned()));
    bad.heard.lines.push("frame 3 WARN assets: a".to_owned());
    let text = bad.text();
    assert!(
        text.contains("result: panicked\nwhy: a panic: two\n  lines\n"),
        "{text}"
    );
    assert!(text.contains("log: frame 3 WARN assets: a\n"), "{text}");
}
