//! The game's tools beyond the contract's operations: its `--seed`, its
//! stamp, the rules' events of a session, and a check that finds what its
//! files lack or a number that makes no game.

use std::collections::BTreeMap;

use shuyi::prelude::test::Harness;
use shuyi::prelude::{BasicGame, Bundle, Layer, UiAction};
use shuyi_cli::prelude::{GameArg, GameTools, Script, Shot};
use trails::Data;
use trails::tools::tools_of;

use crate::{at_title, tools};

/// The option `flag` with `value`.
fn arg(flag: &str, value: Option<&str>) -> GameArg {
    GameArg {
        flag: flag.to_owned(),
        value: value.map(str::to_owned),
    }
}

#[test]
fn the_seed_is_1_unless_said_and_a_wrong_option_is_named() {
    let seed = |h: Harness<Data>| h.ctx().game.own.seed;
    assert_eq!(tools().harness().map(seed), Ok(1));
    assert_eq!(tools().harness_seeded(5).map(seed), Ok(5));
    let frame = |options: &[GameArg]| -> Result<Shot, String> {
        tools().frame(options, &Script::default(), None)
    };
    let wrong = frame(&[arg("--seed", Some("five"))]).unwrap_err();
    assert_eq!(wrong, "--seed five: not a number");
    let unknown = frame(&[arg("--arena", None)]).unwrap_err();
    assert_eq!(unknown, "unknown option --arena");
}

#[test]
fn its_one_option_is_the_seed() {
    let flags: Vec<&str> = tools().frame_options().iter().map(|o| o.flag).collect();
    assert_eq!(flags, ["--seed"]);
}

#[test]
fn the_tools_stamp_is_the_builds() {
    assert_eq!(tools().made(), Some(trails::made()));
}

#[test]
fn its_one_bit_look_is_the_palette_and_its_pattern_map() {
    let skin = tools()
        .one_bit("playdate")
        .unwrap_or_else(|| panic!("no one-bit look"))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(skin.palette_file, "files/palette.ron");
    assert!(
        skin.map_file.ends_with("palette@onebit.ron"),
        "{}",
        skin.map_file
    );
}

#[test]
fn a_sessions_events_are_the_rules_events_in_order() {
    let mut h = at_title(1);
    let none = tools().events_of(&h);
    assert!(none.is_empty(), "{none:?}");
    h.act(UiAction::Confirm);
    h.wait(0.3);
    let said = tools().events_of(&h);
    assert_eq!(said, ["RoundStart { round: 1 }"]);
}

#[test]
fn check_finds_each_file_a_game_lacks_one_a_line() {
    // check-text: not player text, a folder
    let empty = Layer::table("files", &[]);
    let broken = BasicGame::with_own(trails::app_info::APP, empty, trails::own, |_| {
        Box::new(trails::screens::Title::new())
    });
    let errors = tools_of(broken).check().unwrap_or_else(|e| panic!("{e}"));
    let files: Vec<&str> = errors.iter().map(|e| e.file.as_str()).collect();
    for file in ["files/arena.map", "files/tuning.ron", "files/keymap.ron"] {
        assert!(files.contains(&file), "{files:?}");
    }
    // Each as `check` prints it, one a line.
    let shown = tools_of(broken).lang().unwrap_err();
    let printed: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert_eq!(shown.lines().collect::<Vec<_>>(), printed);
}

#[test]
fn a_tuning_of_7_moves_a_second_is_refused_naming_its_file() {
    // The game's files, its tuning moving 7 times a second.
    let shipped = trails::game().bundle();
    let mut files: BTreeMap<String, Vec<u8>> = (shipped.files_under("").into_iter())
        .map(|path| {
            (
                path.to_owned(),
                shipped.bytes(path).unwrap_or_default().into_owned(),
            )
        })
        .collect();
    let tuning = files.entry(trails::TUNING.to_owned()).or_default();
    let text =
        String::from_utf8_lossy(tuning).replace("moves_per_second: 15", "moves_per_second: 7");
    *tuning = text.into_bytes();
    // check-text: not player text, a folder
    let layer = Layer::owned("files".to_owned(), files).unwrap_or_else(|e| panic!("{e:?}"));
    let errors = trails::own(&Bundle::new(vec![layer])).unwrap_err();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0].file, trails::TUNING);
    assert!(
        errors[0].to_string().contains("moves_per_second is 7"),
        "{}",
        errors[0]
    );
}
