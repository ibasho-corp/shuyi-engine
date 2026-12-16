use super::{
    ENGINE_MARK, ENTRIES, Runs, Stop, TEXT, check, flags, list, needs_engine, refusal, synopsis,
    takes_arguments,
};

/// The most a refusal may print: the old whole manual was about 36 KB.
const MOST: usize = 3 * 1024;

fn args(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| (*w).to_owned()).collect()
}

fn command_words(command: &str) -> Vec<&str> {
    command.split(' ').collect()
}

fn refused(stop: Option<Stop>) -> String {
    match stop {
        Some(Stop::Refused(text)) => text,
        other => panic!("not refused: {other:?}"),
    }
}

#[test]
fn an_unknown_flag_to_each_command_is_refused_briefly_naming_both() {
    for entry in ENTRIES.iter() {
        let mut given = command_words(entry.command);
        given.push("--no-such-flag");
        let text = refused(check(&args(&given)));
        let first = text.lines().next().unwrap_or_default();
        assert!(first.starts_with(entry.command), "{first}");
        assert!(first.contains("(--no-such-flag)"), "{first}");
        assert!(text.len() < MOST, "{}: {} bytes", entry.command, text.len());
        assert!(text.contains(entry.text), "{}", entry.command);
    }
}

#[test]
fn an_argument_to_a_command_that_takes_none_is_refused() {
    let mut none = 0;
    for entry in ENTRIES.iter().filter(|e| !takes_arguments(e)) {
        none += 1;
        let mut given = command_words(entry.command);
        given.push("extra");
        let text = refused(check(&args(&given)));
        assert!(
            text.starts_with(&format!("{}: takes no arguments (extra)", entry.command)),
            "{text}"
        );
    }
    // `mend-merges --bad` used to repair and exit 0.
    assert!(none > 10, "{none}");
    let text = refused(check(&args(&["mend-merges", "--bad"])));
    assert!(
        text.starts_with("mend-merges: takes no arguments (--bad)"),
        "{text}"
    );
}

#[test]
fn a_single_dash_flag_is_read_only_where_a_synopsis_names_one() {
    let text = refused(check(&args(&["update-locks", "-x", "serde"])));
    assert!(
        text.starts_with("update-locks: unknown flag (-x)"),
        "{text}"
    );
}

#[test]
fn a_flag_with_no_value_is_named() {
    let text = refused(check(&args(&["check-merges", "--base"])));
    assert!(
        text.starts_with("check-merges: this flag needs a value (--base)"),
        "{text}"
    );
}

#[test]
fn the_arguments_a_synopsis_names_pass() {
    for given in [
        &["gates", "--fast"][..],
        &["gates", "--base", "origin/main", "--wip"],
        &["tickets", "ready", "--json", "--game-repo", "../game"],
        &["tickets", "conflicts", "3787", "3788", "--open"],
        &["next-id", "ticket", "37", "--count", "2"],
        &["next-id", "reserve", "adr", "212", "--for", "o/r:b"],
        &["trim-targets", "--idle-days", "3", "--dry-run"],
        &["update-locks", "-p", "serde", "--allow-others"],
        &["update-locks", "--package", "serde"],
        &["eval-grade", "-task.ron", "-game", "--out", "r.json"],
        &["eval-grade", "task.ron", "-g", "--out", "r.json"],
        &["ticket-lint", "--pr-branch", "b", "--pr-title", "--help"],
        &["api", "--pr-title", "--help", "--base", "main"],
        &[
            "eval-reference",
            "--all",
            "--with-template",
            "--template-out",
            "x",
        ],
        &["conflict-report", "--write-weights", "--clone", "dir"],
        &["ci-jobs", "--measure", "--runs", "5", "--branch", "main"],
        &["adr-index", "--write"],
        &["golden", "--bless"],
        &["check-links"],
        &["flaky", "matrices"],
        &[
            "flaky",
            "rerun",
            "--failures",
            "f",
            "--attempt",
            "1",
            "--decision",
            "d",
        ],
        &["api-text", "--out", "dir", "--plain", "dir"],
        &["pr-title", "[3787] a title", "--branch", "t3787-x"],
    ] {
        assert_eq!(check(&args(given)), None, "{given:?}");
    }
}

#[test]
fn a_word_a_family_does_not_know_lists_only_the_family() {
    let text = refused(check(&args(&["tickets", "ready-ish"])));
    assert!(
        text.starts_with("tickets: unknown subcommand (ready-ish)"),
        "{text}"
    );
    assert!(text.contains("cargo xtask tickets peers"), "{text}");
    assert!(!text.contains("cargo xtask gates"), "{text}");
    assert!(text.len() < MOST, "{} bytes", text.len());
    let text = refused(check(&args(&["flaky"])));
    assert!(
        text.starts_with("flaky: needs a subcommand (none given)"),
        "{text}"
    );
}

#[test]
fn an_unknown_command_points_at_help() {
    let text = refused(check(&args(&["gate"])));
    assert_eq!(
        text,
        "xtask: unknown command (gate)\n\n`cargo xtask help` lists every command"
    );
}

#[test]
fn help_lists_every_command_in_two_parts() {
    assert_eq!(check(&args(&["help"])), Some(Stop::Help(list())));
    assert_eq!(check(&args(&[])), Some(Stop::Refused(list())));
    let text = list();
    let you = text.find("You run these:").expect("the first part");
    let ci = text
        .find("CI and the bots run these:")
        .expect("the second part");
    for entry in ENTRIES.iter() {
        let first = synopsis(entry)[0];
        let at = text.find(first).unwrap_or_else(|| panic!("{first}"));
        assert_eq!(at > ci, entry.runs == Runs::Ci, "{first}");
        assert!(at > you);
    }
}

#[test]
fn a_commands_help_is_its_entry_alone() {
    let gates = ENTRIES
        .iter()
        .find(|e| e.command == "gates")
        .expect("gates");
    assert_eq!(
        check(&args(&["gates", "--help"])),
        Some(Stop::Help(gates.text.to_owned()))
    );
    assert_eq!(
        check(&args(&["help", "gates"])),
        Some(Stop::Help(gates.text.to_owned()))
    );
}

#[test]
fn a_bot_or_ci_command_says_so_first() {
    for entry in ENTRIES.iter().filter(|e| e.runs == Runs::Ci) {
        let lines = synopsis(entry);
        let first = entry
            .text
            .lines()
            .find(|line| !lines.contains(line))
            .unwrap_or_default();
        assert!(
            first.contains(" run this")
                || first.contains(" runs this")
                || first.contains(" runs --"),
            "{}: {first}",
            entry.command
        );
    }
}

#[test]
fn no_entry_keeps_a_ticket_tail() {
    let tail = regex_free_ticket_tail;
    for entry in ENTRIES.iter() {
        assert!(!tail(entry.text), "{}", entry.command);
    }
}

/// Whether `text` says `ticket NNNN` or `tickets NNNN`: the module docs keep
/// those.
fn regex_free_ticket_tail(text: &str) -> bool {
    text.split("ticket").skip(1).any(|after| {
        let after = after.strip_prefix('s').unwrap_or(after);
        after.starts_with(' ')
            && after[1..].len() >= 4
            && after[1..5].bytes().all(|b| b.is_ascii_digit())
    })
}

#[test]
fn each_command_is_one_entry() {
    for (i, entry) in ENTRIES.iter().enumerate() {
        assert!(
            ENTRIES[i + 1..].iter().all(|e| e.command != entry.command),
            "{}",
            entry.command
        );
        assert!(!synopsis(entry).is_empty(), "{}", entry.command);
    }
}

#[test]
fn a_synopsis_says_which_flags_take_a_value() {
    let entry = ENTRIES
        .iter()
        .find(|e| e.command == "trim-targets")
        .expect("trim");
    let found = flags(entry);
    assert!(found.contains(&("--idle-days", true)), "{found:?}");
    assert!(found.contains(&("--dry-run", false)), "{found:?}");
    assert!(found.contains(&("--log", true)), "{found:?}");
    let entry = ENTRIES
        .iter()
        .find(|e| e.command == "changelog")
        .expect("changelog");
    assert!(
        flags(entry).contains(&("--format", true)),
        "{:?}",
        flags(entry)
    );
    // So its value is never read as a request for help.
    assert_eq!(check(&args(&["changelog", "--format", "--help"])), None);
}

#[test]
fn a_refusal_from_a_commands_own_parser_names_what_it_read() {
    let text = refusal(
        &args(&["tickets", "conflicts", "37x"]),
        "these arguments don't fit its usage",
    );
    assert!(
        text.starts_with("tickets conflicts: these arguments don't fit its usage (37x)"),
        "{text}"
    );
    let text = refusal(&args(&["seed-target"]), "needs --into <worktree>");
    assert!(
        text.starts_with("seed-target: needs --into <worktree> (none given)"),
        "{text}"
    );
    assert!(text.len() < MOST);
}

#[test]
fn every_header_of_the_file_is_an_entry() {
    let headers: Vec<&str> = TEXT.lines().filter(|l| l.starts_with("== ")).collect();
    assert_eq!(headers.last(), Some(&"== end"));
    for header in &headers[..headers.len() - 1] {
        assert!(
            [" | you", " | ci", " | you | engine", " | ci | engine"]
                .iter()
                .any(|end| header.ends_with(end)),
            "{header}"
        );
    }
    assert_eq!(ENTRIES.len(), headers.len() - 1);
    for entry in ENTRIES.iter() {
        assert!(entry.text.starts_with("cargo xtask "), "{}", entry.command);
    }
}

#[test]
fn the_seed_takes_keep_lock_before_it_runs() {
    // Ticket 3982: the post-checkout hook passes `--keep-lock`, so a donor
    // program that predates it refuses here, before `cargo metadata` runs.
    let into = ["seed-target", "--keep-lock", "--into", "D:/wt"];
    assert_eq!(check(&args(&into)), None);
    assert_eq!(check(&args(&["seed-target", "--into", "D:/wt"])), None);
    let text = refused(check(&args(&[
        "seed-target",
        "--keep-locks",
        "--into",
        "D:/wt",
    ])));
    assert!(text.contains("(--keep-locks)"), "{text}");
}

/// Ticket 3963: this build refuses exactly the commands `usage.txt` marks
/// `| engine` when it is light, none when it is full, and runs every
/// other: a command the light build leaves out of its table without the
/// mark falls through to "no command reads these", which this fails.
#[test]
fn the_build_refuses_exactly_the_marked_commands_and_runs_every_other() {
    let mut marked = 0;
    for entry in ENTRIES.iter() {
        let words = args(&command_words(entry.command));
        let refusal = crate::engine_refusal(&words);
        marked += usize::from(entry.engine);
        if entry.engine && !cfg!(feature = "engine") {
            let line = format!(
                "this command needs the engine: run `cargo xtask {}`",
                entry.command
            );
            assert_eq!(refusal, Some(line));
        } else {
            assert_eq!(refusal, None, "{}", entry.command);
            assert!(
                crate::command(&words[0]).is_some(),
                "{}: no arm runs it in this build",
                entry.command
            );
        }
    }
    // The light build is the point: most commands are in it.
    assert!(marked > 10 && marked * 2 < ENTRIES.len(), "{marked}");
    // A family's light member runs, its engine members are refused.
    assert_eq!(needs_engine(&args(&["sound-parity", "give-up"])), None);
    assert_eq!(
        needs_engine(&args(&["sound-parity", "budget", "--base", "HEAD"])),
        Some("sound-parity budget")
    );
}

/// `help` marks each engine command once, after its first synopsis line.
#[test]
fn help_marks_the_engine_commands() {
    let text = list();
    let marks = text.lines().filter(|l| l.ends_with(ENGINE_MARK)).count();
    assert_eq!(marks, ENTRIES.iter().filter(|e| e.engine).count());
    let marked = |command: &str| {
        text.lines()
            .any(|l| l.contains(command) && l.ends_with(ENGINE_MARK))
    };
    assert!(marked("cargo xtask template-lines"));
    assert!(!marked("cargo xtask ticket-lint"));
}

/// The light build depends on no crate of this workspace but the tools'
/// (`layers::TOOLS`): `cargo tree` with the light build's features, each
/// path package named (ticket 3963).
#[test]
fn the_light_build_depends_on_no_engine_crate() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let output = std::process::Command::new(env!("CARGO"))
        .args([
            "tree",
            "-p",
            "xtask",
            "--no-default-features",
            "-e",
            "normal",
            "--prefix",
            "none",
            "--locked",
            "--offline",
        ])
        .current_dir(&root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let tree = String::from_utf8_lossy(&output.stdout);
    let workspace = path_packages(&tree);
    assert!(workspace.contains(&"xtask"), "{tree}");
    let engine: Vec<&&str> = workspace
        .iter()
        .filter(|name| **name != "xtask" && !crate::layers::TOOLS.contains(name))
        .collect();
    assert!(engine.is_empty(), "the light xtask builds {engine:?}");
}

/// The names of `cargo tree --prefix none`'s path packages: the lines with
/// a folder in brackets after the version (a registry's have none, and a
/// proc macro's `(proc-macro)` is no folder).
fn path_packages(tree: &str) -> Vec<&str> {
    let mut names: Vec<&str> = tree
        .lines()
        .filter(|line| {
            line.split(" (")
                .skip(1)
                .any(|group| group.contains(['/', '\\']))
        })
        .filter_map(|line| line.split(' ').next())
        .collect();
    names.sort_unstable();
    names.dedup();
    names
}

#[test]
fn a_path_package_is_told_from_a_registrys() {
    let tree = "xtask v0.1.0 (D:\\engine\\crates\\xtask)\nserde v1.0.0\n\
                shuyi-cli v0.1.0 (D:\\engine\\crates\\cli)\nshuyi-crew v0.1.0\n\
                serde_derive v1.0.0 (proc-macro) (*)\n\
                xtask v0.1.0 (D:\\engine\\crates\\xtask) (*)\n";
    assert_eq!(path_packages(tree), ["shuyi-cli", "xtask"]);
}
