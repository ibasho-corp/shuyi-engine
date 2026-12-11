//! `cargo xtask` as CI runs it: its commands, its options and its exit code.

use std::path::PathBuf;
use std::process::Command;

/// Runs the `xtask` binary with `args`, from a folder that isn't the
/// repository's root (the binary finds the root by itself), and returns
/// whether it succeeded and what it printed.
fn xtask(args: &[&str]) -> (bool, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(args)
        .current_dir(std::env::temp_dir())
        .output()
        .unwrap_or_else(|e| panic!("the xtask binary does not run: {e}"));
    (
        output.status.success(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

/// A game checkout that doesn't exist: `game#` ids are warned about and
/// skipped, so the tests never need `gh` or the game.
fn no_game() -> String {
    let path: PathBuf = std::env::temp_dir().join("xtask-cli-test-no-game");
    path.to_string_lossy().into_owned()
}

#[test]
fn no_command_prints_the_usage_and_fails() {
    let (ok, err) = xtask(&[]);
    assert!(!ok);
    assert!(err.contains("usage:"), "{err}");
}

#[test]
fn check_links_passes_on_the_repository() {
    let (ok, err) = xtask(&["check-links"]);
    assert!(ok, "{err}");
    assert!(err.contains("check-links: ok"), "{err}");
}

#[test]
fn check_links_takes_no_arguments() {
    let (ok, err) = xtask(&["check-links", "extra"]);
    assert!(!ok);
    assert!(err.contains("usage:"), "{err}");
}

#[test]
fn check_docs_passes_on_the_repository() {
    let (ok, err) = xtask(&["check-docs"]);
    assert!(ok, "{err}");
    assert!(err.contains("check-docs: ok"), "{err}");
}

#[test]
fn check_docs_takes_no_arguments() {
    let (ok, err) = xtask(&["check-docs", "extra"]);
    assert!(!ok);
    assert!(err.contains("usage:"), "{err}");
}

#[test]
fn ticket_lint_passes_on_the_repository() {
    let (ok, err) = xtask(&["ticket-lint", "--game-repo", &no_game()]);
    assert!(ok, "{err}");
    assert!(err.contains("ticket-lint: ok"), "{err}");
    assert!(err.contains("warning: "), "game# ids are skipped: {err}");
}

/// `ticket-lint` on the repository, with `GITHUB_ACTIONS` set to `true` or
/// removed (CI sets it), and what it printed on stdout.
fn ticket_lint_stdout(on_github: bool) -> String {
    let mut command = Command::new(env!("CARGO_BIN_EXE_xtask"));
    command
        .args(["ticket-lint", "--game-repo", &no_game()])
        .current_dir(std::env::temp_dir());
    if on_github {
        command.env("GITHUB_ACTIONS", "true");
    } else {
        command.env_remove("GITHUB_ACTIONS");
    }
    let output = command
        .output()
        .unwrap_or_else(|e| panic!("the xtask binary does not run: {e}"));
    assert!(output.status.success());
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn ticket_lint_annotates_its_warnings_on_github_actions() {
    let out = ticket_lint_stdout(true);
    assert!(
        out.lines().any(|l| l.starts_with("::warning::")),
        "game# ids are skipped: {out}"
    );
    assert!(out.lines().all(|l| l.starts_with("::warning::")), "{out}");
}

#[test]
fn ticket_lint_prints_no_annotation_off_github_actions() {
    let out = ticket_lint_stdout(false);
    assert!(!out.contains("::warning::"), "{out}");
}

#[test]
fn ticket_lint_accepts_a_branch_that_names_no_ticket() {
    let (ok, err) = xtask(&[
        "ticket-lint",
        "--pr-branch",
        "main",
        "--game-repo",
        &no_game(),
    ]);
    assert!(ok, "{err}");
}

#[test]
fn ticket_lint_fails_on_a_branch_naming_an_unknown_ticket() {
    let (ok, err) = xtask(&[
        "ticket-lint",
        "--pr-branch",
        "t9999-ghost",
        "--game-repo",
        &no_game(),
    ]);
    assert!(!ok);
    assert!(err.contains("no ticket with that id exists"), "{err}");
    assert!(err.contains("ticket-lint: 1 error(s)"), "{err}");
}

#[test]
fn ticket_lint_reads_the_ticket_from_the_title() {
    let (ok, err) = xtask(&[
        "ticket-lint",
        "--pr-branch",
        "claude/x-1a2b3c",
        "--pr-title",
        "[9999] A ghost",
        "--game-repo",
        &no_game(),
    ]);
    assert!(!ok);
    assert!(err.contains("ticket `9999`"), "{err}");
    assert!(err.contains("no ticket with that id exists"), "{err}");
}

#[test]
fn ticket_lint_fails_a_pr_that_names_no_ticket() {
    let (ok, err) = xtask(&[
        "ticket-lint",
        "--pr-branch",
        "claude/x-1a2b3c",
        "--pr-title",
        "A thing",
        "--game-repo",
        &no_game(),
    ]);
    assert!(!ok);
    assert!(err.contains("names a ticket"), "{err}");
}

#[test]
fn pr_title_passes_a_good_pair_and_fails_a_bad_one() {
    let (ok, err) = xtask(&["pr-title", "[3918] A thing", "--branch", "t3918-y"]);
    assert!(ok, "{err}");
    assert!(err.contains("pr-title: ok"), "{err}");

    let (ok, err) = xtask(&["pr-title", "[3918] A thing", "--branch", "t3917-y"]);
    assert!(!ok);
    assert!(err.contains("names ticket 3917"), "{err}");
    assert!(err.contains("pr-title: 1 error(s)"), "{err}");

    let (ok, err) = xtask(&["pr-title", "[advisory] x", "--branch", "advisory/x"]);
    assert!(!ok);
    assert!(err.contains("`[advisory #N] …`"), "{err}");
}

#[test]
fn pr_title_notes_a_branch_naming_no_ticket_and_never_fails() {
    let (ok, err) = xtask(&["pr-title", "--note", "--branch", "claude/x-1a2b"]);
    assert!(ok, "{err}");
    assert!(err.contains("names no ticket"), "{err}");

    let (ok, err) = xtask(&["pr-title", "--note", "--branch", "t3918-y"]);
    assert!(ok, "{err}");
    assert!(!err.contains("names no ticket"), "{err}");
}

#[test]
fn ticket_lint_rejects_an_unknown_option() {
    for args in [
        &["ticket-lint", "--bogus", "x"][..],
        &["ticket-lint", "--pr-branch"],
    ] {
        let (ok, err) = xtask(args);
        assert!(!ok, "{args:?}");
        assert!(err.contains("usage:"), "{args:?}: {err}");
    }
}

#[test]
fn check_no_std_passes_on_the_repository() {
    let (ok, err) = xtask(&["check-no-std"]);
    assert!(ok, "{err}");
    assert!(err.contains("check-no-std: ok"), "{err}");
}

#[test]
fn check_no_std_takes_no_arguments() {
    let (ok, err) = xtask(&["check-no-std", "extra"]);
    assert!(!ok);
    assert!(err.contains("usage:"), "{err}");
}

#[test]
fn check_layers_passes_on_the_repository() {
    let (ok, err) = xtask(&["check-layers"]);
    assert!(ok, "{err}");
    assert!(err.contains("check-layers: ok"), "{err}");
}

#[test]
fn check_layers_takes_no_arguments() {
    let (ok, err) = xtask(&["check-layers", "extra"]);
    assert!(!ok);
    assert!(err.contains("usage:"), "{err}");
}

#[test]
fn check_modules_passes_on_the_repository() {
    let (ok, err) = xtask(&["check-modules"]);
    assert!(ok, "{err}");
    assert!(err.contains("check-modules: ok"), "{err}");
}

#[test]
fn check_modules_takes_no_arguments() {
    let (ok, err) = xtask(&["check-modules", "extra"]);
    assert!(!ok);
    assert!(err.contains("usage:"), "{err}");
}

#[test]
fn check_pins_passes_on_the_repository() {
    let (ok, err) = xtask(&["check-pins"]);
    assert!(ok, "{err}");
    assert!(err.contains("check-pins: ok"), "{err}");
}

#[test]
fn check_devcontainers_passes_on_the_repository() {
    let (ok, err) = xtask(&["check-devcontainers"]);
    assert!(ok, "{err}");
    assert!(err.contains("check-devcontainers: ok"), "{err}");
}

#[test]
fn check_devcontainers_takes_no_arguments() {
    let (ok, err) = xtask(&["check-devcontainers", "extra"]);
    assert!(!ok);
    assert!(err.contains("usage:"), "{err}");
}

#[test]
fn check_pins_takes_no_arguments() {
    let (ok, err) = xtask(&["check-pins", "extra"]);
    assert!(!ok);
    assert!(err.contains("usage:"), "{err}");
}

#[test]
fn check_toolchain_passes_on_the_repository() {
    let (ok, err) = xtask(&["check-toolchain"]);
    assert!(ok, "{err}");
    assert!(err.contains("check-toolchain: ok"), "{err}");
}

#[test]
fn check_toolchain_takes_no_arguments() {
    let (ok, err) = xtask(&["check-toolchain", "extra"]);
    assert!(!ok);
    assert!(err.contains("usage:"), "{err}");
}

#[test]
fn api_refuses_an_unknown_option() {
    let (ok, err) = xtask(&["api", "--bless"]);
    assert!(!ok);
    assert!(err.contains("usage:"), "{err}");
}

#[test]
fn skill_examples_refuses_an_unknown_option_and_names_a_skill_it_lacks() {
    let (ok, err) = xtask(&["skill-examples", "--keep"]);
    assert!(!ok);
    assert!(
        err.starts_with("skill-examples: unknown option --keep"),
        "{err}"
    );
    // A name no skill has makes no game, and fails.
    let (ok, err) = xtask(&["skill-examples", "shuyi-nope"]);
    assert!(!ok, "{err}");
    assert!(
        err.contains("error: shuyi-nope: no skill of skills/ with a worked example (example.ron)"),
        "{err}"
    );
    assert!(err.contains("skill-examples: 1 error(s)"), "{err}");
}

#[test]
fn api_without_its_tools_prints_their_install_lines() {
    // No `cargo`, `rustup` or `git` on an empty PATH: the command stops at
    // its tools, on any machine.
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["api", "--base", "HEAD"])
        .env("PATH", "")
        .current_dir(std::env::temp_dir())
        .output()
        .unwrap_or_else(|e| panic!("the xtask binary does not run: {e}"));
    let err = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert!(
        err.contains("cargo install --locked cargo-semver-checks@"),
        "{err}"
    );
    assert!(err.contains("api: 3 error(s)"), "{err}");
}

#[test]
fn compile_times_reads_its_budget_before_it_builds() {
    let missing = std::env::temp_dir().join("xtask-cli-test-no-budget.ron");
    let (ok, err) = xtask(&["compile-times", "--budget", &missing.to_string_lossy()]);
    assert!(!ok);
    assert!(err.contains("xtask-cli-test-no-budget.ron: "), "{err}");
    assert!(err.contains("compile-times: 1 error(s)"), "{err}");
}

#[test]
fn compile_times_rejects_an_unknown_option() {
    let (ok, err) = xtask(&["compile-times", "--fast"]);
    assert!(!ok);
    assert!(err.contains("usage:"), "{err}");
}

#[test]
fn changelog_writes_markdown_to_stdout() {
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("changelog")
        .current_dir(std::env::temp_dir())
        .output()
        .unwrap_or_else(|e| panic!("the xtask binary does not run: {e}"));
    assert!(output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(
        text.starts_with(
            "# Changelog
"
        ),
        "{text}"
    );
}

#[test]
fn changelog_site_writes_the_pages() {
    let dir = std::env::temp_dir().join(format!("xtask-cli-changelog-{}", std::process::id()));
    let (ok, err) = xtask(&["changelog", "--site", &dir.to_string_lossy()]);
    assert!(ok, "{err}");
    assert!(dir.join("changelog.md").is_file());
    assert!(dir.join("news/generated").is_dir());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn changelog_refuses_an_unknown_option() {
    let (ok, err) = xtask(&["changelog", "--bogus"]);
    assert!(!ok);
    assert!(err.contains("usage:"), "{err}");
}
