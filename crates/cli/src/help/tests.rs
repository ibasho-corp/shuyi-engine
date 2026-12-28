use std::fs;
use std::path::{Path, PathBuf};

use super::*;
use crate::contract::fake::Fake;

/// Every command of `shuyi`: the contract's operations and the others.
fn every_command() -> Vec<&'static str> {
    Op::ALL
        .iter()
        .map(|op| op.name())
        .chain(crate::COMMANDS.iter().copied())
        .collect()
}

fn words(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_owned()).collect()
}

fn folder(name: &str, project: bool) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("shuyi-help-every-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    if project {
        fs::write(dir.join(crate::project::FILE), "()").unwrap();
    }
    dir
}

/// What is in `dir`.
fn listing(dir: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    found.sort();
    found
}

#[test]
fn every_command_answers_help_and_h_with_its_usage_and_writes_nothing() {
    for (label, project) in [("project", true), ("none", false)] {
        let dir = folder(label, project);
        let found = crate::project::Project::find(&dir).ok();
        let game = Fake::default();
        let before = listing(&dir);
        for name in every_command() {
            for flag in ["--help", "-h"] {
                // Alone, and after other arguments.
                for args in [words(&[flag]), words(&["x", "--json", flag])] {
                    let asked = [words(&[name]), args.clone()].concat();
                    let code = crate::main_in(&dir, asked, Some(&game));
                    assert_eq!(code, 0, "{label}: {name} {args:?}");
                }
                let said = text(name, &words(&[flag]), found.as_ref(), Some(&game));
                let first = said.lines().next().unwrap_or_default();
                assert!(
                    first.starts_with("usage: shuyi ") && first.contains(name),
                    "{label}: {name}'s help is not its usage: {first}"
                );
            }
        }
        assert_eq!(listing(&dir), before, "{label}");
        fs::remove_dir_all(&dir).unwrap();
    }
}

#[test]
fn new_dash_h_makes_no_folder_and_a_folder_that_starts_with_a_dash_is_refused() {
    let dir = folder("new", false);
    let game = Fake::default();
    let new =
        |items: &[&str]| crate::main_in(&dir, words(&[&["new"], items].concat()), Some(&game));
    assert_eq!(new(&["-h"]), 0);
    assert_eq!(new(&["--help"]), 0);
    assert_eq!(new(&["-x", "--no-input"]), 2);
    assert_eq!(new(&["-x", "--no-input", "--json"]), 2);
    assert_eq!(listing(&dir), Vec::<PathBuf>::new());
    assert_eq!(new(&["./-x", "--no-input"]), 0);
    assert!(dir.join("-x").join(crate::project::FILE).is_file());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_value_is_no_request_for_help_and_an_unknown_command_is_none() {
    assert!(!asks("bench", &words(&["--out", "--help"])));
    assert!(asks("bench", &words(&["--out", "o", "-h"])));
    assert!(!asks("run", &words(&["--helps"])));
    assert_eq!(answer("no-such", &words(&["--help"]), None, None), None);
    assert_eq!(answer("check", &words(&[]), None, None), None);
}

#[test]
fn help_that_lists_the_games_options_comes_from_the_games_tool_program() {
    let dir = folder("delegated", false);
    let project = Project {
        root: dir.clone(),
        config: crate::project::Config::parse(r#"(game: (package: "no-such-package"))"#).unwrap(),
    };
    let ask = |name: &str, game: Option<&dyn GameTools>| {
        answer(name, &words(&["-h"]), Some(&project), game)
    };
    // No cargo workspace is there, so the tool program fails to build.
    for name in [
        "run",
        "scene",
        "clip",
        "compare",
        "playtest",
        "autobalance",
        "frame-png",
        "preview",
    ] {
        assert_ne!(ask(name, None), Some(0), "{name}");
    }
    // Any other command's help, and each one with the game at hand.
    assert_eq!(ask("check", None), Some(0));
    assert_eq!(ask("scene", Some(&Fake::default())), Some(0));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn attach_serve_has_its_own_usage() {
    let said = |name: &str, args: &[&str]| text(name, &words(args), None, None);
    assert!(said("attach", &["--serve", "-h"]).contains("attach --serve"));
    assert!(!said("attach", &["-h"]).starts_with("usage: shuyi attach --serve"));
}

mod named;
