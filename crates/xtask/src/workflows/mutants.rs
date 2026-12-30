//! The mutants workflow as a game calls it (ticket 3547): its inputs, held
//! to a caller's, and its outcome cache's key, run through
//! `.github/mutants-outcomes.py`.

use std::fs;
use std::path::Path;
use std::process::Command;

use serde_json::{Value, json};
use serde_norway::Value as Yaml;

use crate::ci_reuse::{root, scratch};

const WORKFLOW: &str = ".github/workflows/mutants.yml";
const CALLER: &str = "tools/mutants-caller/caller.yml";

fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn yaml(path: &str) -> Yaml {
    serde_norway::from_str(&read(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn keys(map: &Yaml) -> Vec<String> {
    map.as_mapping()
        .map(|map| {
            map.keys()
                .filter_map(|key| key.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

fn declared(kind: &str) -> Yaml {
    yaml(WORKFLOW)["on"]["workflow_call"][kind].clone()
}

#[test]
fn a_games_call_passes_only_declared_inputs_of_their_types() {
    let inputs = declared("inputs");
    let call = yaml(CALLER)["jobs"]["mutants"].clone();
    let passed = keys(&call["with"]);
    assert!(passed.len() >= 8, "{passed:?}");
    for name in passed {
        let kind = inputs[name.as_str()]["type"]
            .as_str()
            .unwrap_or_else(|| panic!("`{name}` isn't an input"));
        let value = &call["with"][name.as_str()];
        let right = match kind {
            "boolean" => value.is_bool(),
            "number" => value.is_number(),
            _ => value.is_string(),
        };
        assert!(right, "`{name}` is not a {kind}: {value:?}");
    }
    let secrets = keys(&declared("secrets"));
    for name in keys(&call["secrets"]) {
        assert!(secrets.contains(&name), "`{name}` isn't a secret");
    }
}

#[test]
fn every_input_the_workflow_reads_is_declared() {
    let inputs = keys(&declared("inputs"));
    let text = read(WORKFLOW);
    let read: Vec<&str> = text
        .match_indices("inputs.")
        .map(|(at, found)| {
            let rest = &text[at + found.len()..];
            let end = rest
                .find(|c: char| !(c.is_ascii_lowercase() || c == '-'))
                .unwrap_or(rest.len());
            &rest[..end]
        })
        .filter(|name| !name.is_empty())
        .collect();
    assert!(read.len() > 10, "{read:?}");
    for name in read {
        assert!(inputs.iter().any(|input| input == name), "`inputs.{name}`");
    }
}

/// The engine's own run is CI's call, with its adapters' jobs; a caller's
/// gate and unmutated run are skipped once none of its mutants is left.
#[test]
fn the_engines_call_takes_the_adapters_and_nothing_runs_without_mutants() {
    let ci = yaml(".github/workflows/ci.yml");
    assert_eq!(
        ci["jobs"]["mutants"]["with"]["adapters"].as_bool(),
        Some(true)
    );
    let workflow = yaml(WORKFLOW);
    for job in ["baseline", "gate", "pr"] {
        let condition = workflow["jobs"][job]["if"].as_str().unwrap_or_default();
        assert!(
            condition.contains("needs.plan.outputs.mutants != '0'"),
            "{job}: {condition}"
        );
    }
}

fn python() -> Command {
    let runs = |name: &str| {
        Command::new(name)
            .arg("--version")
            .output()
            .is_ok_and(|out| out.status.success())
    };
    Command::new(if runs("python3") { "python3" } else { "python" })
}

/// Runs a subcommand of the outcome cache's script, and what it printed.
fn outcomes(dir: &Path, args: &[&str]) -> String {
    let out = python()
        .arg(root().join(".github/mutants-outcomes.py"))
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap_or_else(|e| panic!("python: {e}"));
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).replace('\r', "")
}

/// Two functions of one body, and one `cargo mutants --list --json` entry
/// for the `<` of each, at whatever line it is now on.
fn tree(dir: &Path, above: &str, comparison: &str) -> Vec<String> {
    let function = format!("fn less(a: u8) -> bool {{\n    a {comparison} 3\n}}\n");
    let source = format!("{above}{function}mod other {{\n{function}}}\n");
    fs::write(dir.join("lib.rs"), &source).expect("write lib.rs");
    let lines: Vec<&str> = source.lines().collect();
    let mutants: Vec<Value> = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line.starts_with("fn less"))
        .map(|(at, _)| {
            let line = at + 2;
            let at_column = |column: usize, line: usize| json!({"line": line, "column": column});
            json!({
                "name": format!("lib.rs:{line}:7: replace < with == in less"),
                "package": "example",
                "file": "lib.rs",
                "function": {
                    "function_name": "less",
                    "span": {"start": at_column(1, at + 1), "end": at_column(2, at + 3)},
                },
                "span": {"start": at_column(7, line), "end": at_column(8, line)},
                "replacement": "==",
                "genre": "BinaryOperator",
            })
        })
        .collect();
    let names = mutants
        .iter()
        .map(|m| m["name"].as_str().unwrap_or_default().to_owned())
        .collect();
    fs::write(dir.join("mutants.json"), Value::from(mutants).to_string()).expect("write");
    names
}

fn plan(dir: &Path) -> String {
    outcomes(
        dir,
        &[
            "plan",
            "--mutants",
            "mutants.json",
            "--cache",
            "cache",
            "--out",
            "plan",
        ],
    )
}

#[test]
fn a_caught_mutant_stays_caught_when_lines_above_it_move_and_comes_back_when_its_function_changes()
{
    let dir = scratch();
    let names = tree(&dir, "", "<");
    assert_eq!(
        plan(&dir),
        "left=2\npackages=example\n",
        "nothing caught yet"
    );

    // Only the first of the two identical functions' mutants is caught.
    fs::create_dir_all(dir.join("outcomes/0")).expect("outcomes");
    fs::write(dir.join("outcomes/0/caught.txt"), format!("{}\n", names[0])).expect("caught");
    fs::write(dir.join("outcomes/0/missed.txt"), format!("{}\n", names[1])).expect("missed");
    let save = [
        "save",
        "--cache",
        "cache",
        "--keys",
        "plan/keys.tsv",
        "--outcomes",
        "outcomes",
    ];
    assert_eq!(
        outcomes(&dir, &save),
        "count=1\n",
        "a missed one is not saved"
    );

    let moved = tree(&dir, "\n", "<");
    assert_ne!(moved, names, "cargo's names hold the line");
    assert_eq!(plan(&dir), "left=1\npackages=example\n");
    let caught = fs::read_to_string(dir.join("plan/previously_caught.txt")).expect("caught");
    assert_eq!(caught, format!("{}\n", moved[0]), "by the name it has now");

    tree(&dir, "\n", "<=");
    assert_eq!(
        plan(&dir),
        "left=2\npackages=example\n",
        "its function changed"
    );
}

#[test]
fn the_scope_leaves_the_excluded_crates_out_of_the_unmutated_run() {
    if cfg!(not(unix)) {
        eprintln!("skipped: the script runs on Linux runners");
        return;
    }
    let args = |env: &[(&str, &str)]| {
        let out = crate::ci_reuse::bash()
            .arg("-c")
            .arg(". .github/mutants-args.sh; echo \"${mutants_args[*]}|${nextest_args[*]}\"")
            .current_dir(root())
            .env_remove("MUTANTS_PACKAGES")
            .envs(env.iter().copied())
            .output()
            .expect("bash");
        String::from_utf8_lossy(&out.stdout).trim_end().to_owned()
    };
    assert_eq!(
        args(&[("MUTANTS_TEST_EXCLUDE", "shuyi-app")]),
        "|--workspace --exclude=shuyi-app"
    );
    assert_eq!(
        args(&[
            ("MUTANTS_PACKAGES", "a b"),
            ("MUTANTS_FEATURES", "x y"),
            ("MUTANTS_TEST_EXCLUDE", "b"),
        ]),
        "--package=a --package=b --features=x,y|--package=a --features=x,y"
    );
    assert_eq!(
        args(&[("MUTANTS_PACKAGES", "a b"), ("MUTANTS_LEFT_PACKAGES", "b")]),
        "--package=a --package=b|--package=b"
    );
}
