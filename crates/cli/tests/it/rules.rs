//! `add rules` on games made by `new` on this repository's engine: a
//! `blank` one gets the grid part's fence and passes its checks, a second
//! run changes nothing, and a game it can't write into is left as it was.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use shuyi_cli::contract::add::{AddInput, AddOutput, add};
use shuyi_cli::contract::lint::{Cargo, LintInput, Ran, lint};
use shuyi_cli::contract::new::{Engine, NewInput, new};
use shuyi_cli::contract::{Answer, codes};
use shuyi_cli::project::Project;

use crate::{scratch, without_coverage};

/// Cargo for a made game, built as its player builds it: see
/// [`without_coverage`].
struct OwnBuild;

impl Cargo for OwnBuild {
    fn run(&self, root: &Path, args: &[&str]) -> Result<Ran, String> {
        let mut command = shuyi_cli::cargo_command();
        command.args(args).current_dir(root);
        let out = without_coverage(&mut command)
            .output()
            .map_err(|e| e.to_string())?;
        let mut ran = Ran::default();
        ran.success = out.status.success();
        ran.stdout = String::from_utf8_lossy(&out.stdout).into_owned();
        ran.stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        Ok(ran)
    }
}

/// A game made by `new` from `template` in `root/game`, on this engine.
fn game(root: &Path, template: &str) -> Project {
    let engine = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut input = NewInput::new("game").template(template);
    input.engine = Engine::Path {
        path: engine.to_string_lossy().into_owned(),
    };
    let made = new(root, &input);
    assert!(made.ok, "{made:?}");
    Project::load(&root.join("game")).unwrap_or_else(|e| panic!("{e:?}"))
}

fn run(project: &Project) -> Answer<AddOutput> {
    add(project, &AddInput::new("rules"))
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn write(path: &Path, text: &str) {
    let folder = path.parent().unwrap_or(path);
    fs::create_dir_all(folder).unwrap_or_else(|e| panic!("{}: {e}", folder.display()));
    fs::write(path, text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
}

/// Every file of the game at `dir`, but git's and cargo's.
fn files(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut found = BTreeMap::new();
    let mut folders = vec![dir.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(&folder).unwrap_or_else(|e| panic!("{e}")) {
            let path = entry.unwrap_or_else(|e| panic!("{e}")).path();
            if path.ends_with(".git") || path.ends_with("target") {
                continue;
            }
            if path.is_dir() {
                folders.push(path);
            } else {
                let bytes = fs::read(&path).unwrap_or_else(|e| panic!("{e}"));
                found.insert(path, bytes);
            }
        }
    }
    found
}

/// That `add rules` refuses `project` with `code`, saying `why`, and
/// leaves every file as it was.
fn refused(project: &Project, code: codes::Code, why: &str) {
    let before = files(&project.root);
    let answer = run(project);
    assert!(!answer.ok, "{answer:?}");
    let problem = format!("{:?}", answer.error);
    assert!(problem.contains(why), "{problem}");
    assert_eq!(answer.code.as_deref(), Some(code.0), "{problem}");
    assert_eq!(files(&project.root), before);
}

#[test]
fn a_blank_game_gets_the_grid_parts_fence_and_passes_it() {
    let root = scratch("rules-blank");
    let blank = game(&root, "blank");
    let grid = game(&scratch("rules-grid-source"), "grid");

    let answer = run(&blank);
    assert!(answer.ok, "{answer:?}");
    let output = answer.result.as_ref().expect("a result");
    assert!(output.changed);
    assert_eq!(output.written.len(), 10, "{output:?}");

    let dir = blank.root.join("crates/rules");
    let grids = grid.root.join("crates/rules");
    for name in ["Cargo.toml", "clippy.toml", "tests/layers.rs", "CLAUDE.md"] {
        assert_eq!(read(&dir.join(name)), read(&grids.join(name)), "{name}");
    }
    let (fence, whole) = (read(&dir.join("AGENTS.md")), read(&grids.join("AGENTS.md")));
    assert!(whole.starts_with(&fence) && fence.len() < whole.len());
    assert!(fence.contains("Fix a\nfailure in the code"), "{fence}");
    assert!(!fence.contains("top_down_grid"), "{fence}");

    let after = files(&blank.root);
    let loaded = Project::load(&blank.root).unwrap_or_else(|e| panic!("{e:?}"));
    let again = run(&loaded);
    assert!(again.ok, "{again:?}");
    assert!(!again.result.as_ref().expect("a result").changed);
    assert_eq!(files(&blank.root), after);

    let tested = OwnBuild
        .run(&blank.root, &["test", "-p", "game-rules"])
        .expect("cargo test runs");
    assert!(tested.success, "{}{}", tested.stdout, tested.stderr);
    let clean = lint(&OwnBuild, &loaded, &LintInput::default());
    assert!(clean.ok, "{clean:?}");
    assert!(
        !clean.limits.iter().any(|l| l.contains("rules")),
        "{:?}",
        clean.limits
    );

    let lib = dir.join("src/lib.rs");
    let text = read(&lib);
    write(
        &lib,
        &format!(
            "{text}\n/// Banned.\npub fn banned() -> f64 {{\n    \
             std::collections::HashMap::<u8, u8>::new().len() as f64\n}}\n"
        ),
    );
    let fenced = lint(&OwnBuild, &loaded, &LintInput::default());
    assert!(!fenced.ok, "{fenced:?}");
    let found = format!("{:?}", fenced.result);
    assert!(found.contains("HashMap"), "{found}");
    assert!(found.contains("f64"), "{found}");
}

#[test]
fn a_game_with_its_rules_crate_is_left_as_it_is() {
    let grid = game(&scratch("rules-grid"), "grid");
    let before = files(&grid.root);
    let answer = run(&grid);
    assert!(answer.ok, "{answer:?}");
    assert!(!answer.result.as_ref().expect("a result").changed);
    assert_eq!(files(&grid.root), before);
}

#[test]
fn a_rules_folder_made_by_hand_is_refused() {
    let project = game(&scratch("rules-hand"), "blank");
    write(&project.root.join("crates/rules/notes.md"), "mine\n");
    refused(&project, codes::FILE, "left as it was");
}

#[test]
fn a_workspace_of_the_games_own_is_refused_or_joined() {
    let project = game(&scratch("rules-own"), "blank");
    let manifest = project.root.join("Cargo.toml");
    let made = read(&manifest);
    let with = |members: &str| made.replace("members = [\"crates/*\"]", members);

    write(&manifest, &with("members = [\"game\"]"));
    refused(&project, codes::PROJECT_FILE, "no crates/game");
    write(&manifest, &made.replace("[workspace.lints", "[lints"));
    refused(&project, codes::PROJECT_FILE, "[workspace.lints]");

    write(&manifest, &with("members = [\"crates/game\"]"));
    let answer = run(&project);
    assert!(answer.ok, "{answer:?}");
    assert!(
        read(&manifest).contains("\"crates/rules\""),
        "{}",
        read(&manifest)
    );
}

#[test]
fn uncommitted_changes_are_refused_and_committed_ones_are_not() {
    let project = game(&scratch("rules-git"), "blank");
    let git = |args: &[&str]| {
        let done = Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
            .args(["-c", "core.hooksPath=none", "-c", "commit.gpgsign=false"])
            .args(args)
            .current_dir(&project.root)
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE")
            .output()
            .expect("git runs");
        assert!(done.status.success(), "git {args:?}: {done:?}");
    };
    git(&["init", "--quiet"]);
    refused(&project, codes::FILE, "commit or stash");
    git(&["add", "."]);
    git(&["commit", "--quiet", "-m", "made"]);
    let answer = run(&project);
    assert!(answer.ok, "{answer:?}");
}

/// Every Markdown file under `dir`.
fn markdown(dir: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries {
        let path = entry.unwrap_or_else(|e| panic!("{e}")).path();
        if path.is_dir() {
            markdown(&path, found);
        } else if path.extension().is_some_and(|e| e == "md") {
            found.push(path);
        }
    }
}

#[test]
fn a_skill_that_sends_the_reader_to_the_rules_crate_names_the_command() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut skills = Vec::new();
    markdown(&root.join("skills"), &mut skills);
    for module in fs::read_dir(root.join("crates")).unwrap_or_else(|e| panic!("{e}")) {
        let module = module.unwrap_or_else(|e| panic!("{e}")).path();
        markdown(&module.join("skill"), &mut skills);
    }
    let mut naming = 0;
    for skill in skills {
        // A line may break inside the command.
        let text = read(&skill)
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        if text.contains("`crates/rules") {
            naming += 1;
            assert!(
                text.contains("shuyi add rules"),
                "{}: it names crates/rules, so it names `shuyi add rules` too, for a game \
                 without one",
                skill.display()
            );
        }
    }
    assert!(naming >= 4, "{naming}");
}
