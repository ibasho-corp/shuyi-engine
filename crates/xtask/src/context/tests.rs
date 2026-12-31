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

/// The check of `budget`'s files under `root`, on a branch from `base`.
fn check(root: &Path, budget: &Budget, base: &Base) -> Outcome {
    let mut outcome = Outcome::default();
    check_files(root, budget, base, &mut outcome);
    outcome
}

/// A base holding `files`, each a path and its text.
fn at(files: &[(&str, &str)]) -> Base {
    let files: Vec<(String, String)> = files
        .iter()
        .map(|(path, text)| ((*path).to_owned(), (*text).to_owned()))
        .collect();
    Base::At(Box::new(move |path| {
        let (_, text) = files.iter().find(|(held, _)| held == path)?;
        Some(text.clone())
    }))
}

/// A budget file of `a.md` under `cap`, its row's comment lines `why`.
fn budget_text(cap: u64, total: u64, why: &str) -> String {
    format!(
        "Budget(\n    files: [\n{why}        (path: \"a.md\", read_by: \"every session\", \
         max_bytes: {cap}),\n    ],\n    total: {total},\n    report: [],\n    game: (\n        \
         template: \"grid\",\n        agents: 0,\n        largest_skill: 0,\n    ),\n)\n"
    )
}

/// `a.md` held on a branch whose base can't be read.
fn one(size: u64, cap: u64) -> Outcome {
    let mut outcome = Outcome::default();
    check_cap("a.md", size, cap, || Was::Unknown, &mut outcome);
    outcome
}

#[test]
fn a_file_over_its_cap_fails_naming_its_size_and_cap() {
    let outcome = one(9_912, 9_800);
    assert_eq!(
        outcome.errors,
        [format!(
            "a.md: 9,912 bytes, over its cap of 9,800 ({BUDGET}). Move detail to where it is \
             read when needed, or raise the cap with a new comment line saying why."
        )]
    );
    // Exactly at the cap passes.
    let at = one(9_800, 9_800);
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
fn a_cap_past_5_percent_warns_with_the_number_to_write() {
    // 10,000 bytes: 5 % above is 10,500, 6 % 10,600.
    assert_eq!(one(10_000, 10_500).warnings, Vec::<String>::new());
    let loose = one(10_000, 10_600);
    assert!(loose.errors.is_empty(), "{loose:?}");
    assert_eq!(
        loose.warnings,
        [format!(
            "a.md: its cap of 10,600 is more than 5 % above its 10,000 bytes; write 10500 \
             ({BUDGET}) to keep the saving."
        )]
    );
}

/// The race of 2026-12-16: two PRs that each fitted left the `run-gates`
/// skill at 8,006 bytes of 8,000.
#[test]
fn a_race_over_a_cap_warns_on_main_and_fails_the_next_pr_that_grows_the_file() {
    let root = scratch("race");
    let budget = budget(&[("a.md", 8_000)], 8_400);
    let raced = "a".repeat(8_006);
    let base = || at(&[("a.md", &raced), (BUDGET, &budget_text(8_000, 8_400, ""))]);
    write(&root, &[("a.md", raced.as_bytes())]);
    // `main`, and a PR that doesn't touch the file.
    for base in [Base::None, base()] {
        let outcome = check(&root, &budget, &base);
        assert!(outcome.errors.is_empty(), "{outcome:?}");
        assert!(
            outcome.warnings[0].starts_with("a.md: 8,006 bytes, over its cap of 8,000"),
            "{outcome:?}"
        );
    }
    // One byte more.
    write(&root, &[("a.md", "a".repeat(8_007).as_bytes())]);
    let outcome = check(&root, &budget, &base());
    assert_eq!(outcome.errors.len(), 1, "{outcome:?}");
    assert!(
        outcome.errors[0].starts_with(&format!(
            "a.md: 8,007 bytes, over its cap of 8,000 ({BUDGET}); it was 8,006 bytes at this \
             branch's base."
        )),
        "{outcome:?}"
    );
    // One less, still over.
    write(&root, &[("a.md", "a".repeat(8_005).as_bytes())]);
    let outcome = check(&root, &budget, &base());
    assert!(outcome.errors.is_empty(), "{outcome:?}");
    assert_eq!(outcome.warnings.len(), 1, "{outcome:?}");
}

#[test]
fn the_total_is_held_against_the_base_s_files() {
    let root = scratch("total-base");
    let budget = budget(&[("a.md", 1_000)], 900);
    let base = |size| {
        let text = "a".repeat(size);
        at(&[("a.md", &text), (BUDGET, &budget_text(1_000, 900, ""))])
    };
    write(&root, &[("a.md", &[b'a'; 950])]);
    let left = check(&root, &budget, &base(950));
    assert!(left.errors.is_empty(), "{left:?}");
    let grew = check(&root, &budget, &base(949));
    assert_eq!(grew.errors.len(), 1, "{grew:?}");
    assert!(grew.errors[0].contains("the total: 950 bytes"), "{grew:?}");
}

#[test]
fn a_raised_cap_or_total_needs_a_new_comment_line() {
    let old = "        // Why once.\n";
    let new = "        // Why once.\n        // Why again.\n";
    let base = at(&[(BUDGET, &budget_text(100, 500, old))]);
    let errors = |text: &str| raises(text, &parse(text).unwrap(), &base);
    assert_eq!(errors(&budget_text(100, 500, old)), Vec::<String>::new());
    let raised = errors(&budget_text(160, 500, old));
    assert_eq!(raised.len(), 1, "{raised:?}");
    assert!(raised[0].contains("`a.md` is raised from 100 to 160"));
    assert_eq!(errors(&budget_text(160, 500, new)), Vec::<String>::new());
    let total = errors(&budget_text(100, 600, old));
    assert_eq!(total.len(), 1, "{total:?}");
    assert!(total[0].contains("`total` is raised from 500 to 600"));
}

/// A game's text is weighed as it is made: a part the game leaves out, or a
/// folder of the template under a new name, changes nothing.
#[cfg(feature = "engine")]
#[test]
fn a_games_text_grows_only_by_what_the_game_holds() {
    let root = scratch("game");
    let template = root.join("templates/shuyi-default");
    crate::tries::copy_tree(&repo().join("templates"), &root.join("templates")).unwrap();
    let before = agents_of(&root, "grid").unwrap();
    assert!(before > 0);
    let add = |path: &str| {
        let text = fs::read_to_string(template.join(path)).unwrap();
        fs::write(template.join(path), text + "More.\n").unwrap();
    };
    add("private-files/AGENTS.md");
    assert_eq!(agents_of(&root, "grid").unwrap(), before);
    fs::rename(template.join("base"), template.join("common")).unwrap();
    let ron = fs::read_to_string(template.join("template.ron")).unwrap();
    fs::write(
        template.join("template.ron"),
        ron.replace("\"base\"", "\"common\""),
    )
    .unwrap();
    assert_eq!(agents_of(&root, "grid").unwrap(), before);
    add("common/AGENTS.md");
    assert_eq!(agents_of(&root, "grid").unwrap(), before + 6);
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn the_total_over_its_cap_fails_though_each_file_is_under_its_own() {
    let root = scratch("total");
    write(&root, &[("a.md", &[b'a'; 1_000]), ("b.md", &[b'b'; 1_000])]);
    let outcome = check(
        &root,
        &budget(&[("a.md", 1_000), ("b.md", 1_000)], 1_900),
        &Base::Unknown,
    );
    assert_eq!(outcome.errors.len(), 1, "{outcome:?}");
    assert!(
        outcome.errors[0].starts_with("the total: 2,000 bytes, over its cap of 1,900"),
        "{outcome:?}"
    );
    let passes = check(
        &root,
        &budget(&[("a.md", 1_000), ("b.md", 1_000)], 2_100),
        &Base::Unknown,
    );
    assert!(passes.errors.is_empty(), "{passes:?}");
}

#[test]
fn a_listed_file_that_is_missing_fails() {
    let root = scratch("missing");
    let outcome = check(&root, &budget(&[("gone.md", 100)], 100), &Base::Unknown);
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
        check(&root, &budget(&[("a.md", cap)], cap), &Base::Unknown).errors,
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
    let outcome = check(&root, &budget(&[("a.md", 100)], 100), &Base::Unknown);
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

/// The repository's own sizes are the check's to hold, so that a cap two
/// PRs passed together fails no other branch's tests (ticket 3989).
#[test]
fn the_repository_has_its_budgets_files_and_its_table_of_gates_written() {
    let outcome = run(&repo());
    let errors: Vec<_> = outcome
        .errors
        .iter()
        .filter(|e| !e.contains("over its cap") && !e.contains("is raised from"))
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
