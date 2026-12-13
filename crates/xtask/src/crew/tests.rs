use std::path::{Path, PathBuf};
use std::process::Command;

use super::ledger;
use super::*;

const PIN_A: &str = "92715055081244bd90110a63fd83cf6d541f0b01";
const PIN_B: &str = "5380384734de73b24bf15a889abc680a0013ec87";

// -- the pin file --

#[test]
fn a_pin_is_one_full_commit_and_a_newline() {
    assert_eq!(read_pin(&format!("{PIN_A}\n")), Ok(PIN_A.to_owned()));
    assert_eq!(read_pin(&format!("{PIN_A}\r\n")), Ok(PIN_A.to_owned()));
}

#[test]
fn a_pin_that_is_not_one_commit_and_a_newline_fails() {
    for text in [
        PIN_A.to_owned(),                      // no newline
        format!("{}\n", &PIN_A[..8]),          // short
        format!("{}\n", PIN_A.to_uppercase()), // uppercase
        format!("{PIN_A}\n{PIN_B}\n"),         // two
        format!(" {PIN_A}\n"),                 // a space
        "v0.1.0\n".to_owned(),                 // a tag
    ] {
        assert!(read_pin(&text).is_err(), "{text:?}");
    }
}

#[test]
fn the_repository_pins_a_commit() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    pin(&root).expect("shuyi-crew.rev");
}

// -- `crew --check`'s comparison --

fn crates_toml(commit: &str) -> String {
    format!(
        "[v1]\n\"shuyi-crew 0.1.0 (git+https://github.com/ibasho-corp/shuyi-crew?rev={commit}#{commit})\" = [\"shuyi-crew\"]\n"
    )
}

#[test]
fn cargos_record_names_the_installed_commit() {
    assert_eq!(
        installed_commit(&crates_toml(PIN_A)),
        Some(PIN_A.to_owned())
    );
    assert_eq!(
        installed_commit("[v1]\n\"other 1.0.0 (registry+x)\" = []\n"),
        None
    );
}

#[test]
fn the_pins_install_passes() {
    assert_eq!(compare(PIN_A, true, Some(&crates_toml(PIN_A)), &[]), Ok(()));
}

#[test]
fn a_missing_install_fails_naming_what_is_installed() {
    let why = compare(PIN_A, false, None, &[PIN_B.to_owned()]).unwrap_err();
    assert!(
        why.contains("92715055") && why.contains("53803847"),
        "{why}"
    );
    assert!(why.contains("cargo xtask crew"), "{why}");
    let why = compare(PIN_A, false, None, &[]).unwrap_err();
    assert!(why.contains("none is installed"), "{why}");
}

#[test]
fn an_install_of_another_commit_fails() {
    let why = compare(PIN_A, true, Some(&crates_toml(PIN_B)), &[]).unwrap_err();
    assert!(why.contains(PIN_B), "{why}");
    assert!(compare(PIN_A, true, None, &[]).is_err());
}

#[test]
fn options_are_check_or_nothing() {
    assert_eq!(Options::parse(&[]), Some(Options { check: false }));
    assert_eq!(
        Options::parse(&["--check".to_owned()]),
        Some(Options { check: true })
    );
    assert_eq!(Options::parse(&["--force".to_owned()]), None);
}

// -- the ledger --

const BASELINE: &str = "# Shuyi Crew pins\n\n## The pin\n\n| a | b |\n| - | - |\n| x | y |\n\n## 2026-12-13: baseline → 53803847\n\nThe first pin.\n";

fn moved(decision: &str) -> String {
    format!(
        "{BASELINE}\n## 2026-12-20: 53803847 → 92715055 (2 Shuyi Crew PRs), #950\n\n| Shuyi Crew PR | What | Decision |\n| --- | --- | --- |\n| #14 | plan | adopt → 3776 |\n| #15 | x | {decision} |\n"
    )
}

fn tickets(id: &str) -> bool {
    id == "3776"
}

#[test]
fn a_good_ledger_passes() {
    assert_eq!(ledger::check(BASELINE, PIN_B), Vec::<String>::new());
    for decision in [
        "fixed: the profile's `items_none`",
        "nothing for the engine: Shuyi Crew's own CI",
        "fixed: the profile; adopt → 3776",
        "adopt → 3776 (the claim hook runs the pinned program)",
    ] {
        assert_eq!(
            ledger::check(&moved(decision), PIN_A),
            Vec::<String>::new(),
            "{decision}"
        );
    }
}

#[test]
fn a_last_section_that_is_not_the_pin_fails() {
    let errors = ledger::check(BASELINE, PIN_A);
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].contains("pins 92715055"), "{errors:?}");
    assert_ne!(
        ledger::check(&moved("fixed: x"), PIN_B),
        Vec::<String>::new()
    );
}

#[test]
fn a_row_with_no_decision_fails() {
    for decision in [
        "",
        "fixed: ",
        "TBD",
        "nothing for the engine:",
        "adopt → x",
        "adopt → 37760",
    ] {
        let errors = ledger::check(&moved(decision), PIN_A);
        assert_eq!(errors.len(), 1, "{decision}: {errors:?}");
        assert!(errors[0].contains("#15 has no decision"), "{errors:?}");
    }
}

#[test]
fn the_section_a_pr_adds_adopts_open_tickets_and_older_ones_are_not_asked() {
    let none = Vec::<String>::new();
    // 3776 is open; 9999 is no open ticket (done, moved, retired or none).
    let head = moved("adopt → 9999");
    let errors = ledger::check_kept(BASELINE, &head, &tickets);
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].contains("#15 adopts 9999"), "{errors:?}");
    // Once kept, a section is not asked again: 9999 may be done or retired
    // by then, and the ledger still holds.
    assert_eq!(ledger::check(&head, PIN_A), none);
    let next = format!(
        "{head}\n## 2026-12-21: 92715055 → aaaaaaaa (1 Shuyi Crew PR), #951\n\n| PR | What | Decision |\n| - | - | - |\n| #16 | y | adopt → 3776 |\n"
    );
    assert_eq!(ledger::check_kept(&head, &next, &tickets), none);
}

#[test]
fn only_a_tickets_file_names_an_open_ticket() {
    assert_eq!(ticket_file_id("3776-the-hook.md"), Some("3776"));
    for name in [
        "3776-notes.txt",
        "3776.md",
        "377-x.md",
        "README.md",
        "37760-x.md",
    ] {
        assert_eq!(ticket_file_id(name), None, "{name}");
    }
}

#[test]
fn a_pr_has_one_row() {
    let twice = moved("fixed: x").replace("| #15 | x |", "| #14 | x |");
    let errors = ledger::check(&twice, PIN_A);
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].contains("#14 has a row already"), "{errors:?}");
}

#[test]
fn a_ledger_with_no_section_fails() {
    let errors = ledger::check("# Shuyi Crew pins\n\n## The pin\n", PIN_A);
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].contains("no section"), "{errors:?}");
}

#[test]
fn rows_must_be_the_headings_count_and_moves_must_chain() {
    let short = moved("fixed: x").replace("(2 Shuyi Crew PRs)", "(3 Shuyi Crew PRs)");
    let errors = ledger::check(&short, PIN_A);
    assert!(errors.iter().any(|e| e.contains("counts 3")), "{errors:?}");
    let broken = moved("fixed: x").replace("53803847 → 92715055", "aaaaaaaa → 92715055");
    let errors = ledger::check(&broken, PIN_A);
    assert!(
        errors.iter().any(|e| e.contains("moved to 53803847")),
        "{errors:?}"
    );
}

#[test]
fn a_heading_that_starts_like_a_section_must_be_one() {
    let text = format!("{BASELINE}\n## 2026-12-20: moved the pin\n");
    let errors = ledger::check(&text, PIN_B);
    assert!(
        errors.iter().any(|e| e.contains("not a section's heading")),
        "{errors:?}"
    );
    let one = "## 2026-12-13: baseline → 53803847\n\n## 2026-12-20: 53803847 → 92715055 (1 Shuyi Crew PR), #950\n\n| PR | What | Decision |\n| - | - | - |\n| #14 | x | fixed: y |\n";
    assert_eq!(ledger::check(one, PIN_A), Vec::<String>::new());
}

#[test]
fn a_pin_prs_title_is_the_last_sections_move() {
    let text = moved("fixed: x");
    let none = Vec::<String>::new();
    assert_eq!(ledger::check_title(&text, "53803847", "92715055"), none);
    assert_ne!(ledger::check_title(&text, "53803847", "aaaaaaaa"), none);
    assert_ne!(ledger::check_title(BASELINE, "53803847", "92715055"), none);
}

/// The base as a pin PR's checks read it: the baseline ledger, and the open
/// ticket 3777.
fn base_file(path: &str) -> Option<String> {
    match path {
        LEDGER => Some(BASELINE.to_owned()),
        "tickets/open/3777-x.md" => Some(String::new()),
        _ => None,
    }
}

/// [`base_file`] as a pin PR's checks read the base.
const AT_BASE: AtBase<'static> = &|path| Ok(base_file(path));

#[test]
fn a_pin_prs_other_files_are_fixes_its_rows_name() {
    let scratch = std::env::temp_dir().join(format!("xtask-crew-pin-pr-{}", std::process::id()));
    let _ = fs::remove_dir_all(&scratch);
    fs::create_dir_all(scratch.join("docs")).expect("docs");
    let text = moved(
        "fixed: `crates/xtask/src/tickets/ready.rs` prints the none line alone; adopt → 3777",
    );
    fs::write(scratch.join(LEDGER), text).expect("ledger");
    let files = |names: &[&str]| names.iter().map(|n| (*n).to_owned()).collect::<Vec<_>>();
    let pin_pr =
        |changed: &[&str]| check_pin_pr(&scratch, "53803847", "92715055", &files(changed), AT_BASE);
    let none = Vec::<String>::new();
    let named = [
        PIN,
        "shuyi-crew.ron",
        LEDGER,
        "crates/xtask/src/tickets/ready.rs",
    ];
    assert_eq!(pin_pr(&named), none);
    let errors = pin_pr(&[PIN, "crates/a.rs"]);
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].contains("`crates/a.rs`"), "{errors:?}");
    // A path is named whole: `ready.rs` is not `crates/xtask/src/tickets/ready.rs`.
    assert_eq!(pin_pr(&["ready.rs"]).len(), 1);
    // The ticket a row adopts may be written new, as `NNNN-….md`; not
    // another file of its number, and not an open ticket the base has.
    assert_eq!(pin_pr(&["tickets/open/3776-the-hook.md"]), none);
    assert_eq!(pin_pr(&["tickets/open/3776-notes.txt"]).len(), 1);
    assert_eq!(pin_pr(&["tickets/open/3777-x.md"]).len(), 1);
    assert_eq!(pin_pr(&["tickets/open/3778-y.md"]).len(), 1);
    // Only a decision that opens `fixed:` names a fix.
    let nothing = moved("nothing for the engine: already fixed: `crates/a.rs` upstream");
    fs::write(scratch.join(LEDGER), nothing).expect("ledger");
    assert_eq!(pin_pr(&["crates/a.rs"]).len(), 1);
    let _ = fs::remove_dir_all(&scratch);
}

#[test]
fn a_pin_pr_keeps_the_bases_sections_and_moves_from_its_pin() {
    let none = Vec::<String>::new();
    let head = moved("fixed: x");
    assert_eq!(ledger::check_kept(BASELINE, &head, &tickets), none);
    assert_eq!(ledger::check_kept("# no section\n", &head, &tickets), none);
    // A section of the base rewritten.
    let rewritten = head.replace("baseline → 53803847", "baseline → 5380384a");
    assert_ne!(ledger::check_kept(BASELINE, &rewritten, &tickets), none);
    // A move from another pin than the base's.
    let base = moved("fixed: x");
    let stale = format!(
        "{BASELINE}\n## 2026-12-21: 53803847 → aaaaaaaa (1 Shuyi Crew PR), #951\n\n| PR | What | Decision |\n| - | - | - |\n| #16 | y | fixed: z |\n"
    );
    let errors = ledger::check_kept(&base, &stale, &tickets);
    assert!(
        errors.iter().any(|e| e.contains("a pin PR adds one")),
        "{errors:?}"
    );
    let next = format!(
        "{base}\n## 2026-12-21: 53803847 → aaaaaaaa (1 Shuyi Crew PR), #951\n\n| PR | What | Decision |\n| - | - | - |\n| #16 | y | fixed: z |\n"
    );
    let errors = ledger::check_kept(&base, &next, &tickets);
    assert!(
        errors
            .iter()
            .any(|e| e.contains("the base's pin is 92715055")),
        "{errors:?}"
    );
    // A kept section is kept whole: its engine PR, date and words too.
    for (old, new) in [
        ("#950", "#999"),
        ("2026-12-20", "2026-12-19"),
        ("| plan |", "| a plan |"),
    ] {
        let edited = format!("{}{}", base.replace(old, new), &next[base.len()..]);
        assert_ne!(ledger::check_kept(&base, &edited, &tickets), none, "{old}");
    }
}

#[test]
fn any_pr_that_changes_the_ledger_keeps_its_history() {
    let scratch = std::env::temp_dir().join(format!("xtask-crew-kept-{}", std::process::id()));
    let _ = fs::remove_dir_all(&scratch);
    fs::create_dir_all(scratch.join("docs")).expect("docs");
    let rewritten = BASELINE.replace("The first pin.", "Another first pin.");
    fs::write(scratch.join(LEDGER), rewritten).expect("ledger");
    let ledger_changed = vec![LEDGER.to_owned()];
    assert_ne!(
        check_ledger_kept(&scratch, &ledger_changed, AT_BASE),
        Vec::<String>::new()
    );
    // Another PR's files leave it alone, and a base git can't read says so.
    assert_eq!(
        check_ledger_kept(&scratch, &["crates/a.rs".to_owned()], AT_BASE),
        Vec::<String>::new()
    );
    let broken = |_: &str| Err("git: bad revision".to_owned());
    let errors = check_ledger_kept(&scratch, &ledger_changed, &broken);
    assert!(
        errors[0].contains("couldn't be read: git: bad revision"),
        "{errors:?}"
    );
    let _ = fs::remove_dir_all(&scratch);
}

#[test]
fn the_ledger_of_this_repository_holds() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    assert_eq!(check_ledger(&root), Vec::<String>::new());
}

// -- the install, against a local repository standing in for Shuyi Crew's --

fn git(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .expect("git runs");
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

/// A bare repository holding a package `shuyi-crew` with no dependencies,
/// and the commit of its one commit.
fn fake_crew(scratch: &Path) -> (PathBuf, String) {
    let work = scratch.join("work");
    fs::create_dir_all(work.join("src")).expect("work");
    for args in [
        &["init", "-q", "-b", "main"][..],
        &["config", "user.name", "test"],
        &["config", "user.email", "test@example.com"],
        &["config", "core.autocrlf", "false"],
        &["config", "commit.gpgsign", "false"],
    ] {
        git(&work, args);
    }
    fs::write(
        work.join("Cargo.toml"),
        "[package]\nname = \"shuyi-crew\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n",
    )
    .expect("manifest");
    fs::write(
        work.join("Cargo.lock"),
        "version = 4\n\n[[package]]\nname = \"shuyi-crew\"\nversion = \"0.1.0\"\n",
    )
    .expect("lock");
    fs::write(work.join("src/main.rs"), "fn main() {}\n").expect("main");
    git(&work, &["add", "."]);
    git(&work, &["commit", "-q", "-m", "crew"]);
    let rev = git(&work, &["rev-parse", "HEAD"]);
    let bare = scratch.join("crew.git");
    git(
        scratch,
        &[
            "clone",
            "-q",
            "--bare",
            "work",
            bare.to_str().expect("path"),
        ],
    );
    (bare, rev)
}

/// A `file://` URL of `path`, which cargo takes as `--git`.
fn file_url(path: &Path) -> String {
    let path = path.display().to_string().replace('\\', "/");
    format!("file:///{}", path.trim_start_matches('/'))
}

#[test]
fn crew_installs_the_pin_once_and_check_finds_a_stale_one() {
    let scratch = std::env::temp_dir().join(format!("xtask-crew-install-{}", std::process::id()));
    let _ = fs::remove_dir_all(&scratch);
    fs::create_dir_all(&scratch).expect("scratch");
    let (bare, rev) = fake_crew(&scratch);
    let root = scratch.join("engine");
    fs::create_dir_all(&root).expect("engine");
    let url = file_url(&bare);

    assert!(check(&root, &rev).is_err(), "nothing is installed yet");
    let (program, installed) = install(&root, &rev, &url).expect("install");
    assert!(installed);
    assert!(program.is_file(), "{}", program.display());
    assert_eq!(check(&root, &rev), Ok(()));

    let (again, installed) = install(&root, &rev, &url).expect("second run");
    assert!(!installed, "a second run installs nothing");
    assert_eq!(again, program);

    // The pin moves, and the install at the old one is stale.
    let why = check(&root, PIN_A).unwrap_err();
    assert!(why.contains(&rev[..8]), "{why}");
    let _ = fs::remove_dir_all(&scratch);
}
