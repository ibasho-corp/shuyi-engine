use std::fmt::Write as _;
use std::path::Path;

use super::ledger;
use super::*;

/// Pins of the ledger's sections from before Shuyi Crew shipped versions:
/// commits' first 8 hex digits.
const PIN_A: &str = "92715055";
const PIN_B: &str = "53803847";

// -- the pin: xtask's manifest and the lock --

const XTASK: &str = "[package]\nname = \"xtask\"\n\n[dependencies]\nshuyi-crew = { version = \"=0.1.0\", default-features = false }\n";

fn lock(packages: &[(&str, &str, &str)]) -> String {
    let mut text = "version = 4\n".to_owned();
    for (name, version, source) in packages {
        let _ = write!(
            text,
            "\n[[package]]\nname = \"{name}\"\nversion = \"{version}\"\nsource = \"{source}\"\n"
        );
    }
    text
}

#[test]
fn a_version_is_major_minor_patch_and_a_pre_release() {
    for version in ["0.1.0", "10.20.30", "0.2.0-rc.1", "1.0.0-alpha-2"] {
        assert!(is_version(version), "{version}");
    }
    for text in [
        "0.1",
        "v0.1.0",
        "0.1.0-",
        "0.1.0+build",
        "0..1",
        "92715055",
        "0.1.0 ",
        "",
        "0.1.x",
    ] {
        assert!(!is_version(text), "{text}");
    }
}

#[test]
fn the_manifest_requires_one_release_exactly() {
    assert_eq!(required_version(XTASK), Ok("0.1.0".to_owned()));
    assert_eq!(
        required_version("[dependencies]\nshuyi-crew = \"=0.2.0-rc.1\"\n"),
        Ok("0.2.0-rc.1".to_owned())
    );
    let why = required_version("[dependencies]\nserde = \"1\"\n").unwrap_err();
    assert!(why.contains("no `shuyi-crew`"), "{why}");
}

#[test]
fn a_requirement_that_is_no_exact_release_fails() {
    for (dependency, says) in [
        ("shuyi-crew = \"0.1\"", "requires `0.1`"),
        ("shuyi-crew = \"^0.1.0\"", "requires `^0.1.0`"),
        ("shuyi-crew = \"=0.1\"", "requires `=0.1`"),
        (
            "shuyi-crew = { default-features = false }",
            "requires `no version`",
        ),
        (
            "shuyi-crew = { git = \"https://x\", rev = \"abc\" }",
            "takes `git`",
        ),
        (
            "shuyi-crew = { path = \"../crew\", version = \"=0.1.0\" }",
            "takes `path`",
        ),
        ("shuyi-crew.workspace = true", "takes `workspace`"),
        (
            "crew = { package = \"shuyi-crew-plan\", version = \"0.1\" }",
            "`crew`",
        ),
    ] {
        let manifest = format!("[dependencies]\n{dependency}\n");
        let problems = requirement_problems(&manifest);
        assert_eq!(problems.len(), 1, "{dependency}: {problems:?}");
        assert!(problems[0].contains(says), "{dependency}: {problems:?}");
    }
    // Every table of dependencies is read, a target's too; another package
    // is no concern of the pin's.
    let manifest = "[dev-dependencies]\nshuyi-crew-plan = \"0.1\"\n\n[target.'cfg(unix)'.build-dependencies]\nshuyi-crew = \"0.1\"\n\n[dependencies]\nserde = \"1\"\n";
    let problems = requirement_problems(manifest);
    assert_eq!(problems.len(), 2, "{problems:?}");
    assert!(
        problems[0].starts_with("[dev-dependencies] "),
        "{problems:?}"
    );
    assert!(
        problems[1].starts_with("[target.cfg(unix).build-dependencies] "),
        "{problems:?}"
    );
}

#[test]
fn the_lock_holds_one_release_from_crates_io() {
    let crates_io = "registry+https://github.com/rust-lang/crates.io-index";
    let one = lock(&[
        ("shuyi-crew", "0.1.0", crates_io),
        ("serde", "1.0.0", crates_io),
    ]);
    assert_eq!(locked_version(&one), Ok("0.1.0".to_owned()));
    let two = lock(&[
        ("shuyi-crew", "0.1.0", crates_io),
        ("shuyi-crew", "0.2.0", crates_io),
    ]);
    assert!(locked_version(&two).unwrap_err().contains("2 `shuyi-crew`"));
    let none = lock(&[("serde", "1.0.0", crates_io)]);
    assert!(
        locked_version(&none)
            .unwrap_err()
            .contains("0 `shuyi-crew`")
    );
    let git = lock(&[("shuyi-crew", "0.1.0", "git+https://x?rev=a#a")]);
    assert!(locked_version(&git).unwrap_err().contains("crates.io"));
}

#[test]
fn the_repository_pins_a_release() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let version = pin(&root).expect("the pin");
    assert!(is_version(&version), "{version}");
    // The pin is the only Cargo edge to Shuyi Crew's packages.
    let manifest = fs::read_to_string(root.join(MANIFEST)).expect("xtask's manifest");
    assert_eq!(requirement_problems(&manifest), Vec::<String>::new());
}

// -- `crew --check`'s comparison --

#[test]
fn the_pins_program_passes() {
    assert_eq!(compare("0.1.0", Some("shuyi-crew 0.1.0\n")), Ok(()));
}

#[test]
fn a_missing_or_other_program_fails() {
    let why = compare("0.1.0", None).unwrap_err();
    assert!(why.contains("not built"), "{why}");
    assert!(why.contains("cargo xtask crew"), "{why}");
    let why = compare("0.1.0", Some("shuyi-crew 0.2.0\n")).unwrap_err();
    assert!(why.contains("`shuyi-crew 0.2.0`"), "{why}");
    assert!(compare("0.1.0", Some("shuyi-crew 0.1.0-rc.1")).is_err());
    assert!(compare("0.1.0", Some("")).is_err());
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

// -- the pin's reads and the build, on folders that hold no workspace --

/// A scratch folder with `files` (path, text), removed when dropped.
struct Scratch(std::path::PathBuf);

impl Scratch {
    fn new(name: &str, files: &[(&str, &str)]) -> Self {
        let root = std::env::temp_dir().join(format!("xtask-crew-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        for (path, text) in files {
            let file = root.join(path);
            fs::create_dir_all(file.parent().expect("a parent")).expect("folder");
            fs::write(file, text).expect("file");
        }
        fs::create_dir_all(&root).expect("root");
        Self(root)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_manifest_or_a_lock_that_isnt_the_pins_fails() {
    let crates_io = "registry+https://github.com/rust-lang/crates.io-index";
    // The lock holds another release than the manifest requires.
    let other = lock(&[("shuyi-crew", "0.2.0", crates_io)]);
    let scratch = Scratch::new("pins", &[(MANIFEST, XTASK), (LOCK, &other)]);
    let why = pin(&scratch.0).unwrap_err();
    assert!(why.contains("holds 0.2.0"), "{why}");
    assert!(
        why.contains(&format!("--manifest-path {MANIFEST} -p shuyi-crew")),
        "{why}"
    );
    // `crew` stops at the pin, before any build, and so does the ledger.
    let why = run(&scratch.0, &Options { check: false }).unwrap_err();
    assert!(why.contains("holds 0.2.0"), "{why}");
    assert_eq!(check_ledger(&scratch.0).len(), 1);
    // A lock's package with no version, and a manifest that isn't TOML or
    // requires no release.
    let versionless = "[[package]]\nname = \"shuyi-crew\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n";
    assert!(
        locked_version(versionless)
            .unwrap_err()
            .contains("no version")
    );
    let broken = requirement_problems("[dependencies");
    assert_eq!(broken.len(), 1, "{broken:?}");
    assert!(broken[0].starts_with("not TOML: "), "{broken:?}");
    let number = requirement_problems("[dependencies]\nshuyi-crew = 1\n");
    assert!(number[0].contains("requires `no version`"), "{number:?}");
    let why = required_version("[dependencies]\nshuyi-crew = \"0.1\"\n").unwrap_err();
    assert!(
        why.starts_with("tools/crew/Cargo.toml: [dependencies] `shuyi-crew`"),
        "{why}"
    );
}

#[test]
fn the_program_says_its_version_or_is_not_there() {
    let missing = Path::new(env!("CARGO_MANIFEST_DIR")).join("no-such-program");
    assert_eq!(version_line(&missing), Ok(None));
    // cargo, which runs the tests, stands in for a program that answers.
    let cargo = std::env::var_os("CARGO").expect("cargo runs the tests");
    let line = version_line(Path::new(&cargo))
        .expect("cargo ran")
        .expect("cargo is there");
    assert!(line.starts_with("cargo "), "{line}");
    assert!(compare("0.1.0", Some(&line)).is_err());
}

#[test]
fn check_and_build_read_cargos_answers() {
    // No workspace: cargo metadata fails, and so does the build, before
    // anything is compiled.
    let empty = Scratch::new("empty", &[]);
    let why = check(&empty.0, "0.1.0").unwrap_err();
    assert!(why.starts_with("cargo metadata failed"), "{why}");
    let why = build(&empty.0, "0.1.0").unwrap_err();
    assert!(
        why.starts_with("cargo build of shuyi-crew 0.1.0 failed"),
        "{why}"
    );
    // This workspace: its build folder holds the program `crew` builds, and
    // no release is `0.0.0-none`, whether the program is built or not.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let target = target_dir(&root).expect("cargo metadata");
    assert!(program_in(&target).starts_with(&target));
    let why = check(&root, "0.0.0-none").unwrap_err();
    assert!(why.contains("cargo xtask crew"), "{why}");
    // `--check` builds nothing: the pin's program passes or names the fix.
    if let Err(why) = run(&root, &Options { check: true }) {
        assert!(why.contains("cargo xtask crew"), "{why}");
    }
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
    assert!(errors[0].contains("pins Shuyi Crew 92715055"), "{errors:?}");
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
        MANIFEST,
        LOCK,
        "shuyi-crew.ron",
        LEDGER,
        "crates/xtask/src/tickets/ready.rs",
    ];
    assert_eq!(pin_pr(&named), none);
    // A pin PR that only rewords the words above the moves adds no move,
    // which another PR may do, but a pin PR may not.
    let reworded = BASELINE.replace("| x | y |", "| x | z |");
    fs::write(scratch.join(LEDGER), &reworded).expect("ledger");
    let errors = check_pin_pr(&scratch, "baseline", "53803847", &files(&[LEDGER]), AT_BASE);
    assert!(
        errors
            .iter()
            .any(|e| e.contains("a Crew pin PR adds its move's")),
        "{errors:?}"
    );
    fs::write(
        scratch.join(LEDGER),
        moved(
            "fixed: `crates/xtask/src/tickets/ready.rs` prints the none line alone; adopt → 3777",
        ),
    )
    .expect("ledger");
    let errors = pin_pr(&[MANIFEST, "crates/a.rs"]);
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
    // Only the words above the moves changed: no pin moved, nothing to add.
    let reworded = BASELINE.replace("| x | y |", "| x | z |");
    assert_eq!(ledger::check_kept(BASELINE, &reworded, &tickets), none);
    // A section of the base rewritten, with none added or with one.
    let words = BASELINE.replace("The first pin.", "Another first pin.");
    assert_ne!(ledger::check_kept(BASELINE, &words, &tickets), none);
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

/// Shuyi Crew's first release ends the commits (3775): a move from the last
/// commit to a version, then from version to version.
#[test]
fn the_pin_moves_from_a_commit_to_versions() {
    let none = Vec::<String>::new();
    let to_version = format!(
        "{BASELINE}\n## 2026-12-15: 53803847 → 0.1.0 (1 Shuyi Crew PR), #998\n\n| PR | What | Decision |\n| - | - | - |\n| #33 | release | nothing for the engine: the release |\n"
    );
    assert_eq!(ledger::check(&to_version, "0.1.0"), none);
    assert_eq!(ledger::check_kept(BASELINE, &to_version, &tickets), none);
    let next = format!(
        "{to_version}\n## 2026-12-20: 0.1.0 → 0.2.0-rc.1 (1 Shuyi Crew PR), #999\n\n| PR | What | Decision |\n| - | - | - |\n| #34 | x | fixed: y |\n"
    );
    assert_eq!(ledger::check(&next, "0.2.0-rc.1"), none);
    assert_eq!(ledger::check_title(&next, "0.1.0", "0.2.0-rc.1"), none);
    let errors = ledger::check(&next, "0.2.0");
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].contains("pins Shuyi Crew 0.2.0"), "{errors:?}");
    // A tag is no version: `v0.1.0` is no section's pin.
    let tagged = to_version.replace("→ 0.1.0", "→ v0.1.0");
    let errors = ledger::check(&tagged, "0.1.0");
    assert!(
        errors.iter().any(|e| e.contains("not a section's heading")),
        "{errors:?}"
    );
}

#[test]
fn the_ledger_of_this_repository_holds() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    assert_eq!(check_ledger(&root), Vec::<String>::new());
}

// -- the profile's land (tickets 4740 and 4746) --

/// A profile with `land`'s fields, among others the check ignores.
fn profile(land: &str) -> String {
    format!(
        "(version: 1, commands: (items: \"x\", checks: [\"y\"]), land: ({land}), \
         context: Some((item: Some(\"z\"))))"
    )
}

const LAND: [&str; 3] = [
    "to: PullRequest",
    "host_checks: true",
    "pr_ready: Some(\"cargo xtask-process tickets pr-ready {branch}\")",
];

/// The problems of [`LAND`] with its `index`th field `replaced`.
fn broken(index: usize, replaced: &str) -> String {
    let mut fields = LAND.map(str::to_owned);
    fields[index] = replaced.to_owned();
    profile_problems(&profile(&join(&fields))).join("\n")
}

fn join(fields: &[String]) -> String {
    let kept: Vec<&str> = fields
        .iter()
        .map(String::as_str)
        .filter(|f| !f.is_empty())
        .collect();
    kept.join(", ")
}

#[test]
fn the_engines_own_profile_is_watched() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    assert_eq!(check_profile(&root), Vec::<String>::new());
    assert_eq!(
        profile_problems(&profile(&LAND.join(", "))),
        Vec::<String>::new()
    );
}

#[test]
fn each_missing_field_of_land_is_named() {
    for (index, field) in [(1, "host_checks"), (2, "pr_ready")] {
        let said = broken(index, "");
        assert!(said.contains(&format!("`land.{field}`")), "{field}: {said}");
    }
    assert!(broken(1, "host_checks: false").contains("`land.host_checks`"));
    assert!(broken(0, "to: LocalMain").contains("`land.to`"));
}

/// A command in place of Shuyi Crew's own reading stops its listeners.
#[test]
fn a_command_that_replaces_the_own_watching_is_refused() {
    for field in ["pr_state", "pr_wait"] {
        let land = format!("{}, {field}: Some(\"x {{branch}}\")", LAND.join(", "));
        let problems = profile_problems(&profile(&land));
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(
            problems[0].contains(&format!("`land.{field}` turns off")),
            "{problems:?}"
        );
    }
}

#[test]
fn a_command_xtask_lacks_or_only_the_engine_build_has_is_named() {
    for (command, why) in [
        (
            "cargo xtask-process tickets pr-look {branch}",
            "doesn't have",
        ),
        ("cargo xtask-process trim-targets {branch}", "engine build"),
        ("gh pr view {branch}", "not `cargo xtask-process"),
    ] {
        let said = broken(2, &format!("pr_ready: Some(\"{command}\")"));
        assert!(
            said.contains("`land.pr_ready`") && said.contains(why),
            "{said}"
        );
    }
}
