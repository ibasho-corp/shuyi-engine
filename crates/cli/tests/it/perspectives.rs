//! Several perspectives in one game (ticket 2503, ADR-0013 §4): the
//! fixture template of `tests/fixtures/templates/perspectives` (three
//! trivial stages and the move `fixture-a` to `fixture-b`, over the engine
//! template's `base`, its flow and its door) made into games, each with its flow,
//! its moves and the test that crosses them.
//!
//! Each game is also written into the target folder's
//! `tmp/perspectives/`, one folder a game, where CI's `perspectives` job
//! builds it and runs its gates and its generated `tests/moves.rs`. Those
//! are the engine template's games for every pair of its ready
//! perspectives, or the fixture's while it has fewer than two.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use shuyi_cli::catalog::Concerns;
use shuyi_cli::contract::new::{Engine, NewInput, plan};
use shuyi_cli::template::{
    self, Answers, Crossing, Files, GENERATED_MOVES_TEST, GENERATED_STAGES, Plan, Template, When,
};

/// The fixture template's folder.
const FIXTURE: &str = "tests/fixtures/templates/perspectives";

/// The fixture's question, as its parts' `Picked` names it.
const QUESTION: &str = "fixture-perspective";

/// The engine's checkout this crate is in, `/`-separated.
fn engine_root() -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let root = std::path::absolute(root).unwrap_or_else(|e| panic!("{e}"));
    root.to_string_lossy().replace('\\', "/")
}

/// Every file under `dir`, into `files` by its path from `root`.
fn read_under(root: &Path, dir: &Path, files: &mut Files) {
    let entries = fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    for entry in entries {
        let path = entry.unwrap_or_else(|e| panic!("{e}")).path();
        if path.is_dir() {
            read_under(root, &path, files);
        } else {
            let name = path.strip_prefix(root).unwrap_or(&path);
            let name = name.to_string_lossy().replace('\\', "/");
            files.insert(name, fs::read(&path).unwrap_or_else(|e| panic!("{e}")));
        }
    }
}

/// The fixture template: its own files, with the engine template's
/// `base`, `flow` and `door` folders beside them.
fn fixture() -> Template {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(FIXTURE);
    let mut files = Files::new();
    read_under(&dir, &dir, &mut files);
    let built_in = template::built_in().unwrap_or_else(|e| panic!("{e}"));
    for (path, bytes) in built_in.files {
        if ["base/", "flow/", "door/"]
            .iter()
            .any(|f| path.starts_with(f))
        {
            files.insert(path, bytes);
        }
    }
    Template::read(FIXTURE, files, &template::engine_version()).unwrap_or_else(|e| panic!("{e}"))
}

/// `template`'s game for `question` = `picked`, on this checkout.
fn made(template: &Template, question: &str, picked: &[&str]) -> Plan {
    let mut input = NewInput::new("game");
    input.engine = Engine::Path {
        path: engine_root(),
    };
    input.set = Answers(BTreeMap::from([(
        question.to_owned(),
        picked.iter().map(|p| (*p).to_owned()).collect(),
    )]));
    let cwd = Path::new(env!("CARGO_MANIFEST_DIR"));
    plan(cwd, template, &input, "Fixture Game", "fixture-game")
        .unwrap_or_else(|(code, e)| panic!("{code:?}: {e}"))
        .0
}

/// The text of the plan's file `path`, if it has one.
fn text(plan: &Plan, path: &str) -> Option<String> {
    let bytes = plan.files.get(Path::new(path))?;
    Some(String::from_utf8_lossy(bytes).into_owned())
}

/// Each move of `plan` as `from>to` and the part that declares it, or
/// `door`.
fn moves(plan: &Plan) -> Vec<String> {
    plan.moves
        .iter()
        .map(|m: &Crossing| format!("{}>{} {}", m.from, m.to, m.by.as_deref().unwrap_or("door")))
        .collect()
}

#[test]
fn three_fixture_stages_make_a_flow_with_the_declared_move_and_two_doors() {
    let plan = made(
        &fixture(),
        QUESTION,
        &["fixture-a", "fixture-b", "fixture-c"],
    );
    assert_eq!(plan.stages, ["fixture-a", "fixture-b", "fixture-c"]);
    assert_eq!(
        moves(&plan),
        [
            "fixture-a>fixture-b stage-fixture-a",
            "fixture-b>fixture-c door",
            "fixture-c>fixture-a door",
        ]
    );
    let stages = text(&plan, GENERATED_STAGES).unwrap();
    for line in [
        "pub mod door;",
        "pub mod fixture_a_to_fixture_b;",
        "pub use door::Action;",
        "pub fixture_c: fixture_c::Own,",
        "matches!(stage, 1 | 2).then_some(Action::Travel)",
        "0 => moves::fixture_a_to_fixture_b::leaves(screen, ctx),",
        // The targets' check sees `Travel` through the flow in each stage.
        "let mut screens = flow::Flow::every(ctx);",
    ] {
        assert!(stages.contains(line), "{line}: {stages}");
    }
    let test = text(&plan, GENERATED_MOVES_TEST).unwrap();
    assert!(
        test.contains("fixture_a_to_fixture_b::cross(&mut h);"),
        "{test}"
    );
    assert_eq!(test.matches("h.act(Action::Travel);").count(), 2, "{test}");
    let readme = text(&plan, "README.md").unwrap();
    assert!(readme.contains("## Stages and moves"), "{readme}");
    assert_eq!(readme.matches("This move has no guide yet").count(), 2);
    assert!(readme.contains("docs/guides/README.md"), "{readme}");
    assert!(
        text(&plan, "crates/game/src/stages/door.rs").is_some(),
        "{:?}",
        plan.paths()
    );
}

#[test]
fn travel_is_bound_in_the_keymap_and_named_by_no_key_in_the_code() {
    let plan = made(&fixture(), QUESTION, &["fixture-b", "fixture-c"]);
    let keymap = text(&plan, "crates/game/files/keymap.ron").unwrap();
    let travel: Vec<&str> = keymap
        .lines()
        .filter(|l| l.trim_start().starts_with("\"Travel\""))
        .collect();
    assert_eq!(travel.len(), 2, "a key and a button: {keymap}");
    // Its key and its button, as the keymap names them.
    let bound: Vec<String> = travel
        .iter()
        .flat_map(|line| {
            let list = line.split_once(':').map_or("", |(_, l)| l);
            list.split('"')
                .skip(1)
                .step_by(2)
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .collect();
    assert_eq!(bound, ["t", "North"]);
    let named: Vec<String> = bound
        .iter()
        .flat_map(|b| {
            let upper = b.to_uppercase();
            [
                format!("\"{b}\""),
                format!("Key::{upper}"),
                format!("Button::{b}"),
            ]
        })
        .collect();
    for (path, bytes) in &plan.files {
        if path.extension().is_some_and(|e| e == "rs") {
            let code = String::from_utf8_lossy(bytes);
            for name in &named {
                assert!(!code.contains(name.as_str()), "{}: {name}", path.display());
            }
        }
    }
}

#[test]
fn stages_come_in_the_order_picked_and_a_move_without_its_stage_is_left_out() {
    let plan = made(&fixture(), QUESTION, &["fixture-c", "fixture-a"]);
    assert_eq!(plan.stages, ["fixture-c", "fixture-a"]);
    assert_eq!(
        moves(&plan),
        ["fixture-c>fixture-a door", "fixture-a>fixture-c door"]
    );
    assert!(
        !plan
            .paths()
            .iter()
            .any(|p| p.contains("fixture_a_to_fixture_b") || p.contains("fixture-a-to")),
        "{:?}",
        plan.paths()
    );
}

#[test]
fn one_perspective_has_no_moves_no_travel_and_no_moves_test() {
    let plan = made(&fixture(), QUESTION, &["fixture-a"]);
    assert_eq!(plan.stages, ["fixture-a"]);
    assert!(plan.moves.is_empty(), "{:?}", plan.moves);
    assert!(text(&plan, GENERATED_MOVES_TEST).is_none());
    assert!(text(&plan, "crates/game/src/stages/door.rs").is_none());
    let keymap = text(&plan, "crates/game/files/keymap.ron").unwrap();
    assert!(!keymap.contains("Travel"), "{keymap}");
    let stages = text(&plan, GENERATED_STAGES).unwrap();
    assert!(
        stages.contains("pub use shuyi::prelude::UiAction as Action;"),
        "{stages}"
    );
    assert!(!stages.contains("Travel"), "{stages}");
    assert!(
        !text(&plan, "README.md")
            .unwrap()
            .contains("## Stages and moves")
    );
}

/// The engine template's ready perspectives that a part of it stages, in
/// the catalog's order.
fn ready_perspectives(template: &Template) -> Vec<String> {
    let concerns = Concerns::embedded().unwrap_or_else(|e| panic!("{e}"));
    let perspective = concerns
        .concerns
        .iter()
        .find(|c| c.id == "perspective")
        .unwrap_or_else(|| panic!("no perspective concern"));
    perspective
        .answers
        .iter()
        .filter(|a| a.status == shuyi_cli::catalog::Status::Ready)
        .filter(|a| {
            template.parts.iter().any(|p| {
                p.stage.is_some() && p.when == When::Picked("perspective".to_owned(), a.id.clone())
            })
        })
        .map(|a| a.id.clone())
        .collect()
}

/// Where CI's `perspectives` job builds the games.
fn games_folder() -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR")).join("perspectives")
}

#[test]
fn the_games_ci_builds_are_written_for_it() {
    let built_in = template::built_in().unwrap_or_else(|e| panic!("{e}"));
    let ready = ready_perspectives(&built_in);
    let mut games: Vec<(String, Plan)> = Vec::new();
    for (i, a) in ready.iter().enumerate() {
        for b in &ready[i + 1..] {
            let plan = made(&built_in, "perspective", &[a, b]);
            assert_eq!(plan.moves.len(), 2, "{a} and {b}");
            games.push((format!("{a}-and-{b}"), plan));
        }
    }
    // Fewer than two ready: the fixture's games in their place.
    if games.is_empty() {
        let fixture = fixture();
        for picked in [
            &["fixture-a", "fixture-b"][..],
            &["fixture-a", "fixture-b", "fixture-c"],
            &["fixture-c", "fixture-a"],
        ] {
            let name = picked.join("-and-");
            games.push((name, made(&fixture, QUESTION, picked)));
        }
    }
    let folder = games_folder();
    // The last run's games go first: `apply` writes only into an empty
    // folder, and a file left behind would be built as the game's.
    if folder.exists() {
        fs::remove_dir_all(&folder).unwrap_or_else(|e| panic!("{}: {e}", folder.display()));
    }
    for (name, plan) in &games {
        assert!(
            plan.files.contains_key(Path::new(GENERATED_MOVES_TEST)),
            "{name}"
        );
        template::apply(plan, &folder.join(name), false).unwrap_or_else(|e| panic!("{e}"));
    }
    assert!(!games.is_empty(), "no game to build");
}
