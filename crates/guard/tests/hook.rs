//! The hook end to end (ticket 3741): `scripts/guard-hook.sh` fed a
//! harness's JSON, with the guard built, missing, failing to build and
//! crashing; and the guard run in a game whose code doesn't compile.

mod common;

use std::path::Path;
use std::process::{Command, Output};

const GUARD: &str = env!("CARGO_BIN_EXE_shuyi-guard");

fn payload(command: &str, cwd: &Path) -> String {
    serde_json::json!({
        "hook_event_name": "PreToolUse",
        "tool_name": "Bash",
        "tool_input": { "command": command },
        "cwd": cwd,
    })
    .to_string()
}

fn run(mut command: Command, input: &str, cwd: &Path) -> Output {
    common::run(command.current_dir(cwd), input)
}

fn hook(guard: &[&str], input: &str) -> Output {
    let mut command = Command::new(common::sh());
    command
        .arg(common::root().join("scripts/guard-hook.sh"))
        .args(guard);
    run(command, input, &common::root())
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn the_hook_passes_the_guards_answer() {
    let refused = hook(&[GUARD], &payload("git -C sub push -f", &common::root()));
    assert_eq!(refused.status.code(), Some(2), "{}", stderr(&refused));
    assert!(stderr(&refused).contains("a forced push"));
    let passed = hook(
        &[GUARD],
        &payload("git commit -m \"never push --force\"", &common::root()),
    );
    assert_eq!(passed.status.code(), Some(0), "{}", stderr(&passed));
}

/// The hook stops a guard that doesn't answer in time, and refuses, before
/// the harness's own timeout would let the command run.
#[test]
fn a_guard_that_takes_too_long_blocks_the_call() {
    let mut command = Command::new(common::sh());
    command
        .arg(common::root().join("scripts/guard-hook.sh"))
        .args(["sh", "-c", "sleep 30"])
        .env("SHUYI_GUARD_SECONDS", "1");
    let output = run(
        command,
        &payload("git status", &common::root()),
        &common::root(),
    );
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("longer than 1 s"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn a_missing_guard_blocks_the_call() {
    let output = hook(
        &["shuyi-guard-that-is-not-installed"],
        &payload("git status", &common::root()),
    );
    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr(&output).contains("cargo install --locked --git"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn a_guard_that_fails_to_build_blocks_the_call() {
    let dir = common::scratch("broken");
    std::fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"broken-guard\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("src/main.rs"),
        "fn main() { this does not compile }\n",
    )
    .unwrap();
    let manifest = dir.join("Cargo.toml");
    let output = hook(
        &[
            "cargo",
            "run",
            "-q",
            "--manifest-path",
            &manifest.to_string_lossy(),
        ],
        &payload("git status", &common::root()),
    );
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("exited 101"),
        "{}",
        stderr(&output)
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_crashing_guard_blocks_the_call() {
    let output = hook(
        &["sh", "-c", "exit 3"],
        &payload("git status", &common::root()),
    );
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("exited 3"), "{}", stderr(&output));
}

/// A game's hook runs the installed binary, which never builds the game.
#[test]
fn the_guard_runs_in_a_game_whose_code_doesnt_compile() {
    let game = common::scratch("game");
    std::fs::write(
        game.join("Cargo.toml"),
        "[package]\nname = \"game\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    std::fs::write(game.join("src/main.rs"), "fn main() { broken(\n").unwrap();
    let refused = run(
        Command::new(GUARD),
        &payload("git push --force", &game),
        &game,
    );
    assert_eq!(refused.status.code(), Some(2), "{}", stderr(&refused));
    let passed = run(Command::new(GUARD), &payload("cargo build", &game), &game);
    assert_eq!(passed.status.code(), Some(0), "{}", stderr(&passed));
    let _ = std::fs::remove_dir_all(game);
}

#[test]
fn cursors_hook_gets_json() {
    let input =
        serde_json::json!({ "command": "git stash pop", "cwd": common::root() }).to_string();
    let output = run(Command::new(GUARD), &input, &common::root());
    assert_eq!(output.status.code(), Some(2));
    let answer: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(answer["permission"], "deny");
    let input = serde_json::json!({ "command": "git status", "cwd": common::root() }).to_string();
    let output = run(Command::new(GUARD), &input, &common::root());
    let answer: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(answer["permission"], "allow");
}

#[test]
fn input_that_isnt_json_is_refused() {
    let output = run(Command::new(GUARD), "git push -f", &common::root());
    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr(&output).contains("fails closed"),
        "{}",
        stderr(&output)
    );
    assert_eq!(output.stdout, b"");
    // Cursor's broken input still gets its answer as JSON; a harness that
    // names its tool doesn't.
    let cursor = run(Command::new(GUARD), "{\"command\": \"git", &common::root());
    assert_eq!(cursor.status.code(), Some(2));
    let answer: serde_json::Value = serde_json::from_slice(&cursor.stdout).unwrap();
    assert_eq!(answer["permission"], "deny");
    let claude = run(
        Command::new(GUARD),
        "{\"tool_name\": \"Bash\", \"command\": \"git",
        &common::root(),
    );
    assert_eq!(claude.stdout, b"");
}
