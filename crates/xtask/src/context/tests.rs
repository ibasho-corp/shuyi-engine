use std::path::PathBuf;

use super::*;

/// The repository's root.
fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A fresh folder for `name` under the system's temporary folder.
fn scratch(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("xtask-context-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    root
}

/// Writes `files` (path from the root, bytes) under `root`.
fn write(root: &Path, files: &[(&str, &[u8])]) {
    for (path, text) in files {
        let file = root.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }
}

/// A budget of `files` (path, cap) and `total`, with one report row.
fn budget(files: &[(&str, u64)], total: u64) -> Budget {
    Budget {
        files: files
            .iter()
            .map(|(path, cap)| Row {
                path: (*path).to_owned(),
                read_by: "every session".to_owned(),
                max_bytes: *cap,
            })
            .collect(),
        total,
        report: vec![Report {
            path: "big.md".to_owned(),
            read_by: "searched".to_owned(),
        }],
        game: Game {
            template: "grid".to_owned(),
            agents: 0,
            largest_skill: 0,
        },
    }
}

/// The check of `budget`'s files under `root`, every row taken as changed
/// by the branch when `changed`.
fn check(root: &Path, budget: &Budget, changed: bool) -> Outcome {
    let mut outcome = Outcome::default();
    check_files(root, budget, &|_, _, _| changed, &mut outcome);
    outcome
}

fn one(size: u64, cap: u64, changed: bool) -> Outcome {
    let mut outcome = Outcome::default();
    check_cap("a.md", size, cap, changed, &mut outcome);
    outcome
}

#[test]
fn a_file_over_its_cap_fails_naming_its_size_and_cap() {
    let outcome = one(9_912, 9_800, false);
    assert_eq!(
        outcome.errors,
        [format!(
            "a.md: 9,912 bytes, over its cap of 9,800 ({BUDGET}). Move detail to where it is \
             read when needed, or raise the cap with a comment saying why."
        )]
    );
    // Exactly at the cap passes.
    let at = one(9_800, 9_800, true);
    assert!(at.errors.is_empty() && at.warnings.is_empty(), "{at:?}");
}

#[test]
fn the_5_percent_rule_rounds_up_to_the_next_hundred() {
    assert_eq!(cap_for(31_989), 33_600);
    assert_eq!(cap_for(10_100), 10_700);
    assert_eq!(cap_for(2_813), 3_000);
    // A size whose 5 % lands on a hundred keeps it.
    assert_eq!(cap_for(2_000), 2_100);
    assert_eq!(thousands(9_912), "9,912");
    assert_eq!(thousands(912), "912");
    assert_eq!(thousands(1_234_567), "1,234,567");
}

#[test]
fn a_cap_past_5_percent_fails_with_the_number_to_write() {
    // 10,000 bytes: 5 % above is 10,500, 6 % 10,600.
    assert_eq!(one(10_000, 10_500, true).errors, Vec::<String>::new());
    let loose = one(10_000, 10_600, true);
    assert_eq!(
        loose.errors,
        [format!(
            "a.md: its cap of 10,600 is more than 5 % above its 10,000 bytes; write 10500 \
             ({BUDGET})."
        )]
    );
}

#[test]
fn a_loose_cap_the_branch_didnt_change_only_warns() {
    let outcome = one(10_000, 10_600, false);
    assert!(outcome.errors.is_empty(), "{outcome:?}");
    assert!(
        outcome.warnings[0].contains("write 10500") && outcome.warnings[0].contains("next PR"),
        "{outcome:?}"
    );
}

#[test]
fn the_total_over_its_cap_fails_though_each_file_is_under_its_own() {
    let root = scratch("total");
    write(&root, &[("a.md", &[b'a'; 1_000]), ("b.md", &[b'b'; 1_000])]);
    let outcome = check(
        &root,
        &budget(&[("a.md", 1_000), ("b.md", 1_000)], 1_900),
        true,
    );
    assert_eq!(outcome.errors.len(), 1, "{outcome:?}");
    assert!(
        outcome.errors[0].starts_with("the total: 2,000 bytes, over its cap of 1,900"),
        "{outcome:?}"
    );
    let passes = check(
        &root,
        &budget(&[("a.md", 1_000), ("b.md", 1_000)], 2_100),
        true,
    );
    assert!(passes.errors.is_empty(), "{passes:?}");
}

#[test]
fn a_listed_file_that_is_missing_fails() {
    let root = scratch("missing");
    let outcome = check(&root, &budget(&[("gone.md", 100)], 100), true);
    assert_eq!(
        outcome.errors,
        [format!("gone.md: listed in {BUDGET} but missing")]
    );
    assert!(
        outcome.table.contains("| `gone.md` | missing |"),
        "{}",
        outcome.table
    );
}

#[test]
fn crlf_counts_the_bytes_lf_does() {
    let lf = "one\ntwo\n".repeat(50);
    let crlf = lf.replace('\n', "\r\n");
    assert_eq!(bytes(crlf.as_bytes()), bytes(lf.as_bytes()));
    assert_eq!(bytes(lf.as_bytes()), lf.len() as u64);
    let root = scratch("crlf");
    write(&root, &[("a.md", crlf.as_bytes())]);
    let cap = lf.len() as u64;
    assert_eq!(
        check(&root, &budget(&[("a.md", cap)], cap), true).errors,
        Vec::<String>::new()
    );
}

#[test]
fn a_report_row_never_fails_however_large() {
    let root = scratch("report");
    write(
        &root,
        &[("a.md", b"a\n"), ("big.md", &vec![b'x'; 1_000_000])],
    );
    let outcome = check(&root, &budget(&[("a.md", 100)], 100), true);
    assert!(outcome.errors.is_empty(), "{outcome:?}");
    assert!(
        outcome
            .table
            .contains("| `big.md` | 1,000,000 | report only | searched |"),
        "{}",
        outcome.table
    );
}

#[test]
fn a_folder_reports_every_file_under_it() {
    let root = scratch("folder");
    write(&root, &[("r/a.md", b"12345"), ("r/s/b.md", b"123")]);
    assert_eq!(folder_bytes(&root.join("r")), Some(8));
    assert_eq!(folder_bytes(&root.join("none")), None);
}

#[test]
fn a_malformed_budget_names_the_file() {
    let error = parse("Budget(files: [").unwrap_err();
    assert!(error.starts_with(BUDGET), "{error}");
}

#[test]
fn a_branch_changes_a_row_by_its_file_or_its_cap() {
    let cap = |b: &Budget| b.files.first().map(|r| r.max_bytes);
    let changes = |paths: &[&str]| Changes {
        paths: paths.iter().map(|p| (*p).to_owned()).collect(),
        base: Some(budget(&[("a.md", 100)], 100)),
    };
    assert!(!changes(&["b.md"]).touched(&["a.md"], cap, 100));
    assert!(changes(&["a.md"]).touched(&["a.md"], cap, 100));
    assert!(changes(&[]).touched(&["a.md"], cap, 200));
    // A folder covers what is under it, not a name it starts.
    assert!(changes(&["templates/x/AGENTS.md"]).touched(&["templates"], cap, 100));
    assert!(!changes(&["templates2/x"]).touched(&["templates"], cap, 100));
    // With no budget on the base, the branch adds every row.
    let new = Changes {
        paths: BTreeSet::new(),
        base: None,
    };
    assert!(new.touched(&["a.md"], cap, 100));
}

/// The repository's budget, as `tools/context-budget.ron` holds it.
fn repo_budget() -> Budget {
    parse(&fs::read_to_string(repo().join(BUDGET)).unwrap()).unwrap()
}

#[test]
fn the_work_ticket_skill_fails_one_byte_past_its_cap() {
    let budget = repo_budget();
    let path = ".claude/skills/work-ticket/SKILL.md";
    let row = budget.files.iter().find(|r| r.path == path).unwrap();
    let size = bytes(&fs::read(repo().join(path)).unwrap());
    // A cap left loose by two PRs merged apart is a warning on `main`
    // (ADR-0220 §5), so only the size is held under it here.
    assert!(size <= row.max_bytes);
    // Text appended up to the cap passes, and one byte more fails.
    let room = row.max_bytes - size;
    assert_eq!(
        one(size + room, row.max_bytes, true).errors,
        Vec::<String>::new()
    );
    let over = one(size + room + 1, row.max_bytes, true);
    assert!(over.errors[0].contains("over its cap"), "{over:?}");
}

#[test]
fn the_repository_is_within_its_budget_and_its_table_of_gates_is_written() {
    let outcome = run(&repo());
    // A loose cap left by two PRs merged apart is the check's own warning
    // or the tickets job's error; any other error fails here.
    let errors: Vec<_> = outcome
        .errors
        .iter()
        .filter(|e| !e.contains("more than 5 % above"))
        .collect();
    assert!(errors.is_empty(), "{errors:#?}");
    let skill = fs::read_to_string(repo().join(SKILL)).unwrap();
    let block = generated::block(&skill, BEGIN, END).unwrap();
    assert!(generated::same(block, &skill_block()));
    for path in [".claude/skills/work-ticket/SKILL.md", "AGENTS.md"] {
        assert!(
            outcome.table.contains(&format!("| `{path}` |")),
            "{}",
            outcome.table
        );
    }
    assert!(
        outcome.table.contains("a new `grid` game"),
        "{}",
        outcome.table
    );
}

#[test]
fn a_hand_edit_or_a_new_gate_makes_the_table_stale() {
    let skill = fs::read_to_string(repo().join(SKILL)).unwrap();
    let edited = skill.replacen("| fmt |", "| fmt (edited) |", 1);
    let error = generated::check_block(&edited, BEGIN, END, &skill_block(), SKILL, WRITE).unwrap();
    assert!(error.contains(WRITE), "{error}");
    // A gate added to `GATES` adds a row the file doesn't hold.
    let with_new = format!(
        "{}| new gate | `tickets` | full run | `tickets.md` |\n",
        skill_block()
    );
    assert!(generated::check_block(&skill, BEGIN, END, &with_new, SKILL, WRITE).is_some());
    // Writing the block restores it.
    let restored = generated::replace_block(&edited, BEGIN, END, &skill_block()).unwrap();
    assert_eq!(
        generated::check_block(&restored, BEGIN, END, &skill_block(), SKILL, WRITE),
        None
    );
}
