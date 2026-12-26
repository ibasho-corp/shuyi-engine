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
    assert!(
        err.starts_with("check-links: takes no arguments (extra)"),
        "{err}"
    );
}

#[test]
fn traction_needs_the_file_to_append_to() {
    let (ok, err) = xtask(&["traction"]);
    assert!(!ok);
    assert!(err.contains("cargo xtask traction --csv"), "{err}");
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
    assert!(
        err.starts_with("check-docs: takes no arguments (extra)"),
        "{err}"
    );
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
        assert!(err.starts_with("ticket-lint: "), "{args:?}: {err}");
        assert!(err.contains(&format!("({})", args[1])), "{args:?}: {err}");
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
    assert!(
        err.starts_with("check-no-std: takes no arguments (extra)"),
        "{err}"
    );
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
    assert!(
        err.starts_with("check-layers: takes no arguments (extra)"),
        "{err}"
    );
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
    assert!(
        err.starts_with("check-modules: takes no arguments (extra)"),
        "{err}"
    );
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
    assert!(
        err.starts_with("check-devcontainers: takes no arguments (extra)"),
        "{err}"
    );
}

#[test]
fn check_pins_takes_no_arguments() {
    let (ok, err) = xtask(&["check-pins", "extra"]);
    assert!(!ok);
    assert!(
        err.starts_with("check-pins: takes no arguments (extra)"),
        "{err}"
    );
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
    assert!(
        err.starts_with("check-toolchain: takes no arguments (extra)"),
        "{err}"
    );
}

#[test]
fn api_refuses_an_unknown_option() {
    let (ok, err) = xtask(&["api", "--bless"]);
    assert!(!ok);
    assert!(err.starts_with("api: unknown flag (--bless)"), "{err}");
}

// The engine's: the light build refuses it (ticket 3963).
#[cfg(feature = "engine")]
#[test]
fn skill_examples_refuses_an_unknown_option_and_names_a_skill_it_lacks() {
    let (ok, err) = xtask(&["skill-examples", "--keep"]);
    assert!(!ok);
    assert!(
        err.starts_with("skill-examples: unknown flag (--keep)"),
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

// The engine's: the light build refuses it (ticket 3963).
#[cfg(feature = "engine")]
#[test]
fn compile_times_reads_its_budget_before_it_builds() {
    let missing = std::env::temp_dir().join("xtask-cli-test-no-budget.ron");
    let (ok, err) = xtask(&["compile-times", "--budget", &missing.to_string_lossy()]);
    assert!(!ok);
    assert!(err.contains("xtask-cli-test-no-budget.ron: "), "{err}");
    assert!(err.contains("compile-times: 1 error(s)"), "{err}");
}

// The engine's: the light build refuses it (ticket 3963).
#[cfg(feature = "engine")]
#[test]
fn compile_times_rejects_an_unknown_option() {
    let (ok, err) = xtask(&["compile-times", "--fast"]);
    assert!(!ok);
    assert!(
        err.starts_with("compile-times: unknown flag (--fast)"),
        "{err}"
    );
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
    assert!(
        err.starts_with("changelog: unknown flag (--bogus)"),
        "{err}"
    );
}

/// Runs the binary and returns whether it succeeded, its stdout and its
/// stderr.
fn xtask_out(args: &[&str]) -> (bool, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(args)
        .current_dir(std::env::temp_dir())
        .output()
        .unwrap_or_else(|e| panic!("the xtask binary does not run: {e}"));
    (
        output.status.success(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

/// `tickets show --json` (ticket 4046) answers its schema in
/// `tools/ticket-commands/`, for an open ticket and a done one: its `schema`
/// the file's `title`, each required field there, no field the file lacks,
/// and Shuyi Crew's item fields of the types its `item.v1` reads.
#[test]
fn tickets_show_answers_its_schema() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let schema: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(root.join("tools/ticket-commands/show.v1.schema.json")).unwrap(),
    )
    .unwrap();
    let open = std::fs::read_dir(root.join("tickets/open"))
        .unwrap()
        .filter_map(|e| e.ok()?.file_name().to_str()?.get(..4).map(str::to_owned))
        .find(|id| id.bytes().all(|b| b.is_ascii_digit()))
        .unwrap();
    for id in [open.as_str(), "2001"] {
        let (ok, out, err) = xtask_out(&["tickets", "show", id, "--json"]);
        assert!(ok, "{id}: {err}");
        let answer: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(answer["schema"], schema["title"], "{id}");
        let props = schema["properties"].as_object().unwrap();
        for key in answer.as_object().unwrap().keys() {
            assert!(props.contains_key(key), "{id}: `{key}` is no property");
        }
        for required in schema["required"].as_array().unwrap() {
            assert!(
                answer.get(required.as_str().unwrap()).is_some(),
                "{id}: {required}"
            );
        }
        assert!(answer["title"].is_string(), "{id}");
        assert!(answer["goal"].is_null(), "{id}");
        assert!(answer["text"].is_string(), "{id}");
        let acceptance = answer["acceptance"].as_array().unwrap();
        assert!(acceptance.iter().all(serde_json::Value::is_string), "{id}");
    }
    let (ok, _, err) = xtask_out(&["tickets", "show", "0000", "--json"]);
    assert!(!ok);
    assert!(err.contains("no ticket 0000"), "{err}");
}

/// The words naming a command, from a synopsis line after `cargo xtask `.
fn command_words(rest: &str) -> Vec<&str> {
    rest.split_whitespace()
        .take_while(|w| !w.starts_with(['<', '[', '(', '-']))
        .collect()
}

/// The commands this build refuses (ticket 3963): those `help` marks
/// `(engine)` in a light build, none in the full one.
fn engine_commands(help: &str) -> Vec<Vec<&str>> {
    if cfg!(feature = "engine") {
        return Vec::new();
    }
    help.lines()
        .filter(|line| line.trim_end().ends_with("(engine)"))
        .filter_map(|line| line.trim_start().strip_prefix("cargo xtask "))
        .map(command_words)
        .collect()
}

/// The light build's one line for an engine command.
fn engine_line(words: &[&str]) -> String {
    format!(
        "this command needs the engine: run `cargo xtask {}`",
        words.join(" ")
    )
}

/// Ticket 3787's guard: each command `help` lists, given a flag it doesn't
/// know, fails before it runs, in under 3 KB, naming the command and the
/// flag; and `--help` prints its usage alone.
#[test]
fn a_bad_flag_to_each_command_names_it_briefly() {
    let (ok, list, _) = xtask_out(&["help"]);
    assert!(ok);
    assert!(list.contains("You run these:"), "{list}");
    assert!(list.contains("CI and the bots run these:"), "{list}");
    let mut commands: Vec<Vec<&str>> = list
        .lines()
        .filter_map(|line| line.trim_start().strip_prefix("cargo xtask "))
        .map(command_words)
        .collect();
    commands.dedup();
    assert!(commands.len() > 60, "{}", commands.len());
    let engine = engine_commands(&list);
    for words in &commands {
        let mut args = words.clone();
        args.push("--no-such-flag");
        let (ok, _, err) = xtask_out(&args);
        assert!(!ok, "{args:?}");
        let first = err.lines().next().unwrap_or_default();
        if engine.contains(words) {
            assert_eq!(first, engine_line(words), "{args:?}");
        } else {
            assert!(first.starts_with(words[0]), "{args:?}: {first}");
            assert!(first.contains("(--no-such-flag)"), "{args:?}: {first}");
        }
        assert!(err.len() < 3 * 1024, "{args:?}: {} bytes", err.len());
        let mut help = words.clone();
        help.push("--help");
        let (ok, out, _) = xtask_out(&help);
        assert!(ok, "{help:?}");
        assert!(
            out.contains(&format!("cargo xtask {}", words.join(" "))),
            "{help:?}: {out}"
        );
        assert!(out.len() < 3 * 1024, "{help:?}");
    }
}

#[test]
fn mend_merges_refuses_an_argument_and_repairs_nothing() {
    let (ok, err) = xtask(&["mend-merges", "--bad"]);
    assert!(!ok);
    assert!(
        err.starts_with("mend-merges: takes no arguments (--bad)"),
        "{err}"
    );
}

#[test]
fn flaky_refuses_what_its_subcommand_cannot_read_with_its_usage_alone() {
    for (args, what) in [
        (&["flaky", "report", "extra"][..], "unexpected `extra`"),
        (&["flaky", "rerun", "--failures", "f"], "needs --attempt"),
        (
            &["flaky", "report", "--failures", "f", "--attempt", "nope"],
            "--attempt takes a number, not `nope`",
        ),
    ] {
        let (ok, err) = xtask(args);
        assert!(!ok, "{args:?}");
        let first = err.lines().next().unwrap_or_default();
        assert!(
            first.starts_with(&format!("{} {}: {what}", args[0], args[1])),
            "{first}"
        );
        assert!(
            err.contains(&format!("cargo xtask {} {}", args[0], args[1])),
            "{err}"
        );
        assert!(err.len() < 3 * 1024, "{args:?}");
    }
}

/// The eval commands keep their documented "couldn't grade" for arguments
/// they can't read, whichever check refuses them.
#[test]
fn an_eval_command_refused_its_arguments_exits_ungraded() {
    for args in [
        &["eval-grade", "--no-such-flag"][..],
        &["eval-grade", "only-a-task.ron"],
        &["eval-reference", "--shard", "1/2"],
    ] {
        let status = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .args(args)
            .current_dir(std::env::temp_dir())
            .output()
            .unwrap_or_else(|e| panic!("the xtask binary does not run: {e}"))
            .status;
        assert_eq!(status.code(), Some(2), "{args:?}");
    }
}

/// `eval-prompt` and `eval-problems` (ticket 3951): what an unattended
/// agent is sent first, and the kinds its report names; each refuses a
/// missing file and the wrong number of arguments.
// The engine's: the light build refuses it (ticket 3963).
#[cfg(feature = "engine")]
#[test]
fn eval_prompt_and_eval_problems_print_the_message_and_the_kinds() {
    let run = |args: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .args(args)
            .current_dir(std::env::temp_dir())
            .output()
            .unwrap_or_else(|e| panic!("the xtask binary does not run: {e}"));
        (
            output.status.success(),
            String::from_utf8_lossy(&output.stdout).into_owned(),
            String::from_utf8_lossy(&output.stderr).into_owned(),
        )
    };
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let task = root.join("evals/tasks/box-pushing.ron");
    let (ok, out, err) = run(&["eval-prompt", &task.to_string_lossy()]);
    assert!(ok, "{err}");
    assert!(out.starts_with("Make me a box-pushing puzzle"), "{out}");
    assert!(out.contains("\nYou have about 60 minutes."), "{out}");
    assert!(
        out.contains("PROBLEMS.md") && out.contains("NOTES.md"),
        "{out}"
    );

    let dir = std::env::temp_dir().join(format!("xtask-cli-problems-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let report = dir.join("PROBLEMS.md");
    std::fs::write(&report, "network, tool\nthe server didn't connect\n").unwrap();
    let (ok, out, err) = run(&["eval-problems", &report.to_string_lossy()]);
    assert!(ok, "{err}");
    assert_eq!(out.trim(), "network, tool");
    std::fs::write(&report, "\n").unwrap();
    let (ok, out, _) = run(&["eval-problems", &report.to_string_lossy()]);
    assert!(ok);
    assert_eq!(out.trim(), "none");

    let missing = dir.join("no-such-file");
    for command in ["eval-prompt", "eval-problems"] {
        let (ok, _, err) = run(&[command, &missing.to_string_lossy()]);
        assert!(!ok, "{command}");
        assert!(err.contains(command), "{err}");
        let (ok, _, _) = run(&[command]);
        assert!(!ok, "{command} with no file");
        let (ok, _, _) = run(&[command, "one.ron", "two.ron"]);
        assert!(!ok, "{command} with two files");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Ticket 3787's guard, the other half: arguments the pre-check passes but a
/// command's own parser refuses go through the same message, naming the
/// command and what it read, then its usage alone.
#[test]
fn a_parsers_refusal_names_the_command_and_its_arguments() {
    let flag_only = [
        "roadmap",
        "adrs",
        "check-publish",
        "seed-target",
        "check-merges",
        "check-license-text",
        "ticket-lint",
        "tickets ready",
        "tickets peers",
        "contract",
        "api",
        "api-text",
        "compile-times",
        "gates",
        "trim-targets",
        "crew",
        "crew-pin",
        "charter",
        "pr-size",
        "conflict-report",
        "docs-rules",
        "ticket-commands",
        "changelog",
        "changes",
        "llms",
        "site-data",
        "book-pad",
        "tutorial-steps",
        "update-locks",
        "cli-notices",
        "golden",
        "ci-jobs",
        "flaky report",
        "next-id reserve",
    ];
    let mut cases: Vec<(Vec<&str>, &str)> = flag_only
        .iter()
        .map(|command| {
            let mut args: Vec<&str> = command.split(' ').collect();
            args.push("stray");
            (args, "(stray)")
        })
        .collect();
    for (args, shown) in [
        (&["adrs-for"][..], "(none given)"),
        (&["tools-reuse", "a", "b"], "(a b)"),
        (&["tickets", "footprint"], "(none given)"),
        (&["tickets", "conflicts", "37x", "3788"], "(37x 3788)"),
        (&["tickets", "doubt", "37x"], "(37x)"),
        (&["tickets", "show"], "(none given)"),
        (&["tickets", "show", "40x"], "(40x)"),
        (&["next-id", "bogus"], "(bogus)"),
        (
            &["docs-rs", "--features-flag", "shuyi-core"],
            "(--features-flag shuyi-core)",
        ),
        (&["skill-examples", "--shard", "9"], "(--shard 9)"),
        (&["game-green"], "(none given)"),
        (&["pr-title"], "(none given)"),
        (
            &["cli-notices", "--out", "a", "--target", "b"],
            "(--out a --target b)",
        ),
    ] {
        cases.push((args.to_vec(), shown));
    }
    let (_, help, _) = xtask_out(&["help"]);
    let engine = engine_commands(&help);
    for (args, shown) in &cases {
        let (ok, err) = xtask(args);
        assert!(!ok, "{args:?}");
        let first = err.lines().next().unwrap_or_default();
        if let Some(words) = engine.iter().find(|w| args.starts_with(w)) {
            assert_eq!(first, engine_line(words), "{args:?}");
            continue;
        }
        assert!(first.starts_with(args[0]), "{args:?}: {first}");
        assert!(first.ends_with(shown), "{args:?}: {first}");
        assert!(
            err.contains("`cargo xtask help` lists every command"),
            "{args:?}"
        );
        assert!(err.len() < 3 * 1024, "{args:?}: {} bytes", err.len());
    }
}

// The engine's: the light build refuses it (ticket 3963).
#[cfg(feature = "engine")]
#[test]
fn eval_run_outside_ci_exits_2_and_starts_nothing() {
    let out = std::env::temp_dir().join(format!("xtask-cli-eval-run-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args([
            "eval-run",
            "--task",
            "tic-tac-toe",
            "--agent",
            "claude-code",
            "--runs",
            "1",
            "--out",
        ])
        .arg(&out)
        .env_remove("GITHUB_ACTIONS")
        .current_dir(std::env::temp_dir())
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(2), "{err}");
    assert!(
        err.contains("agent runs spend money and run in CI only"),
        "{err}"
    );
    assert!(!out.exists(), "it made {}", out.display());
}

/// The repository's root.
fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The "Agent eval" workflow (ticket 2525), as YAML.
fn agent_eval() -> serde_norway::Value {
    let path = repo().join(".github/workflows/agent-eval.yml");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_norway::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

#[test]
fn the_agent_eval_runs_only_by_hand() {
    // Nick's decision of 2026-12-14 (`D-2026-12-14.14`): by hand and before
    // each release, never on a schedule, as the runs use his subscription.
    let workflow = agent_eval();
    let on = workflow["on"].as_mapping().unwrap();
    let triggers: Vec<&str> = on.keys().filter_map(|k| k.as_str()).collect();
    assert_eq!(triggers, ["workflow_dispatch"]);
    let permissions = workflow["permissions"].as_mapping().unwrap();
    assert!(permissions.is_empty(), "permissions: {{}} at the top");
}

#[test]
fn only_the_agents_step_gets_the_token_and_only_record_writes() {
    let workflow = agent_eval();
    let jobs = workflow["jobs"].as_mapping().unwrap();
    let mut token_steps = Vec::new();
    for (name, job) in jobs {
        let name = name.as_str().unwrap();
        let environment = job.get("environment").and_then(|e| e.as_str());
        assert_eq!(
            environment == Some("agent-eval"),
            name == "run",
            "{name}'s environment"
        );
        let writes = job["permissions"]
            .as_mapping()
            .is_some_and(|p| p.values().any(|v| v.as_str() == Some("write")));
        assert_eq!(writes, name == "record", "{name}'s permissions");
        assert!(
            job.get("env")
                .is_none_or(|e| !serde_norway::to_string(e).unwrap().contains("secrets."))
        );
        for step in job["steps"].as_sequence().unwrap() {
            let text = serde_norway::to_string(step).unwrap();
            if text.contains("secrets.") {
                assert!(
                    text.contains("secrets.CLAUDE_CODE_OAUTH_TOKEN"),
                    "{name}: {text}"
                );
                token_steps.push((
                    name.to_owned(),
                    step["run"].as_str().unwrap_or("").to_owned(),
                ));
            }
            if step
                .get("uses")
                .and_then(|u| u.as_str())
                .is_some_and(|u| u.starts_with("actions/upload-artifact@"))
            {
                let path = step["with"]["path"].as_str().unwrap();
                assert!(
                    path.lines()
                        .all(|l| l.trim().starts_with("${{ env.UPLOAD }}/")),
                    "{path}"
                );
            }
        }
    }
    assert_eq!(token_steps.len(), 1, "{token_steps:?}");
    assert_eq!(token_steps[0].0, "run");
    assert!(
        token_steps[0].1.contains("xtask eval-run"),
        "{token_steps:?}"
    );
}

/// `outline` (ticket 4047) gives the same from its arguments and from
/// stdin: each file's items or headings with their ranges, and `(no
/// outline)` for a path that doesn't exist.
#[test]
fn outline_reads_its_paths_from_the_arguments_or_from_stdin() {
    use std::io::Write as _;
    let paths = [
        "crates/xtask/src/outline.rs",
        "docs/README.md",
        "no/such/file.rs",
    ];
    let mut args = vec!["outline"];
    args.extend(paths);
    let (ok, from_args, err) = xtask_out(&args);
    assert!(ok, "{err}");
    assert!(
        from_args.contains("## crates/xtask/src/outline.rs\n"),
        "{from_args}"
    );
    assert!(from_args.contains("pub fn run  L"), "{from_args}");
    assert!(from_args.contains("# The docs map  L1-"), "{from_args}");
    assert!(
        from_args.ends_with("## no/such/file.rs\n(no outline)\n\n"),
        "{from_args}"
    );

    let mut child = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("outline")
        .current_dir(std::env::temp_dir())
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| panic!("the xtask binary does not run: {e}"));
    let mut stdin = child.stdin.take().unwrap();
    stdin.write_all(paths.join("\n").as_bytes()).unwrap();
    drop(stdin);
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout), from_args);
}

/// `tickets docs` (ticket 4047) fails an id no ticket has, naming it,
/// before it runs the search, and refuses arguments it doesn't take.
#[test]
fn tickets_docs_fails_an_unknown_id_and_a_bad_limit() {
    let (ok, _, err) = xtask_out(&["tickets", "docs", "0000"]);
    assert!(!ok);
    assert!(err.contains("no ticket 0000"), "{err}");
    let (ok, _, _) = xtask_out(&["tickets", "docs", "4047", "--limit", "ten"]);
    assert!(!ok);
}
