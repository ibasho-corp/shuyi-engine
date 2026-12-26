use std::fs;
use std::path::{Path, PathBuf};

use super::super::release::{self, END, START};
use super::super::{Report, Sources, run};
use super::*;
use crate::merges::git;

/// A roadmap with a list and two tables' worth of rows.
fn roadmap(list: &str, rows: &str) -> String {
    format!(
        "# Roadmap\n\n## Phase 2: the MVP, parity with the game\n\n{START}\n{list}{END}\n\n\
         | Ticket | What |\n| --- | --- |\n{rows}\n## Phase 3\n"
    )
}

const LIST: &str = "*1 ticket is left.*\n\n| Ticket | What | Ready |\n| --- | --- | --- |\n\
                    | 2101 | B | ready |\n";
const ROWS: &str = "| 2100 (done) | A |\n| 2101 | B |\n";

#[test]
fn the_same_text_passes() {
    let text = roadmap(LIST, ROWS);
    assert_eq!(compare(&text, &text), Vec::<String>::new());
    assert_eq!(
        compare(&text, &text.replace('\n', "\r\n")),
        Vec::<String>::new()
    );
}

#[test]
fn a_new_row_written_with_no_mark_passes() {
    let base = roadmap(LIST, ROWS);
    for row in ["| 2102 | C |\n", "| 2100 | A again, elsewhere |\n"] {
        let head = roadmap(LIST, &format!("{ROWS}{row}"));
        assert_eq!(compare(&base, &head), Vec::<String>::new(), "{row}");
    }
}

#[test]
fn a_rows_text_edited_with_its_bases_mark_passes() {
    let base = roadmap(LIST, ROWS);
    let head = roadmap(LIST, &ROWS.replace("| A |", "| A, reworded |"));
    assert_eq!(compare(&base, &head), Vec::<String>::new());
}

#[test]
fn a_reworded_row_that_drops_its_mark_fails() {
    let base = roadmap(LIST, ROWS);
    let head = roadmap(
        LIST,
        &ROWS.replace("| 2100 (done) | A |", "| 2100 | A, reworded |"),
    );
    let errors = compare(&base, &head);
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(
        errors[0].starts_with("docs/ROADMAP.md:15: the row of 2100 was rewritten without"),
        "{errors:?}"
    );
    // The marked row kept, a new unmarked row of the same ticket beside it.
    let added = roadmap(LIST, &format!("{ROWS}| 2100 | A again |\n"));
    assert_eq!(compare(&base, &added), Vec::<String>::new());
    // The marked row reworded with its mark, and a new unmarked row.
    let both = roadmap(
        LIST,
        &format!(
            "{}| 2100 | Another reference |\n",
            ROWS.replace("| A |", "| A, reworded |")
        ),
    );
    assert_eq!(compare(&base, &both), Vec::<String>::new());
}

#[test]
fn a_changed_mark_fails_naming_the_bot() {
    let base = roadmap(LIST, ROWS);
    let marked = roadmap(LIST, &ROWS.replace("| 2101 |", "| 2101 (done) |"));
    let errors = compare(&base, &marked);
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(
        errors[0].starts_with("docs/ROADMAP.md:16: the row of 2101 is marked"),
        "{errors:?}"
    );
    assert!(errors[0].contains("the adr-index bot"), "{errors:?}");

    let unmarked = roadmap(LIST, &ROWS.replace("| 2100 (done) |", "| 2100 |"));
    let errors = compare(&base, &unmarked);
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].contains("2100 lost the mark"), "{errors:?}");
}

#[test]
fn a_new_row_marked_by_hand_fails() {
    let base = roadmap(LIST, ROWS);
    let head = roadmap(LIST, &format!("{ROWS}| 2101 (done) | B, again |\n"));
    let errors = compare(&base, &head);
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].contains("a new row of 2101"), "{errors:?}");
    // The base already marks 2100: a new row of it may carry the mark.
    let head = roadmap(LIST, &format!("{ROWS}| 2100 (done) | A, again |\n"));
    assert_eq!(compare(&base, &head), Vec::<String>::new());
}

#[test]
fn a_changed_or_removed_list_fails() {
    let base = roadmap(LIST, ROWS);
    let in_progress = roadmap(&LIST.replace("ready", "in progress"), ROWS);
    let removed = base.replace(&format!("{START}\n{LIST}{END}\n"), "");
    for head in [in_progress, removed] {
        let errors = compare(&base, &head);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(
            errors[0].contains("the list *Left before the release* differs"),
            "{errors:?}"
        );
    }
}

#[test]
fn a_base_with_no_list_or_no_file_passes() {
    let head = roadmap(LIST, ROWS);
    let no_list = head.replace(&format!("{START}\n{LIST}{END}\n"), "");
    assert_eq!(compare(&no_list, &head), Vec::<String>::new());
    assert_eq!(compare("", &head), Vec::<String>::new());
}

// -- the replay: two PRs from one base, merged one after the other --

fn temp(name: &str) -> PathBuf {
    let root =
        std::env::temp_dir().join(format!("xtask-roadmap-guard-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    for dir in ["tickets/open", "tickets/done", "docs"] {
        fs::create_dir_all(root.join(dir)).unwrap();
    }
    root
}

fn ticket(id: &str, status: &str, blocked_by: &str) -> String {
    let completed = if status == "done" { " 2026-12-04" } else { "" };
    format!(
        "---\nid: \"{id}\"\ntitle: \"Ticket {id}\"\ntype: infra\nmilestone: MVP\n\
         model: sonnet-5.6 / gpt-6.1-terra\neffort: medium\nstatus: {status}\n\
         blocked_by: {blocked_by}\nnick_input: none\ncompleted:{completed}\n---\n\n# body\n"
    )
}

fn commit_all(root: &Path, message: &str) {
    git(root, &["add", "-A"]).unwrap();
    git(root, &["commit", "-q", "-m", message]).unwrap();
}

/// Moves `id` to `tickets/done/` as a PR does, leaving the roadmap alone.
fn finish(root: &Path, id: &str) {
    fs::remove_file(root.join(format!("tickets/open/{id}-x.md"))).unwrap();
    // Git takes an empty folder away on a switch.
    fs::create_dir_all(root.join("tickets/done")).unwrap();
    fs::write(
        root.join(format!("tickets/done/{id}-x.md")),
        ticket(id, "done", "[]"),
    )
    .unwrap();
}

fn lint(root: &Path) -> Report {
    run(root, None, None, &Sources::at(root))
}

/// The lint's warnings about `docs/ROADMAP.md`.
fn roadmap_warnings(report: &Report) -> Vec<&str> {
    report
        .warnings
        .iter()
        .map(String::as_str)
        .filter(|w| w.starts_with(ROADMAP))
        .collect()
}

/// A PR that deletes a listed ticket (and takes it out of the release's
/// `blocked_by`) can't take its row out of the list, which is the bot's:
/// the lint warns that the list is stale, and doesn't fail on the row.
#[test]
fn deleting_a_listed_ticket_only_warns() {
    let root = temp("deleted");
    let write = |id: &str, blocked_by: &str| {
        fs::write(
            root.join(format!("tickets/open/{id}-x.md")),
            ticket(id, "todo", blocked_by),
        )
        .unwrap();
    };
    write("2005", "[\"2100\", \"2101\"]");
    write("2100", "[]");
    write("2101", "[]");
    fs::write(
        root.join(ROADMAP),
        "# Roadmap\n\n## Phase 2: the MVP, parity with the game\n",
    )
    .unwrap();
    release::run(&root).unwrap();
    let before = fs::read_to_string(root.join(ROADMAP)).unwrap();
    assert!(
        before.contains("| 2101 | Ticket 2101 | ready |"),
        "{before}"
    );

    fs::remove_file(root.join("tickets/open/2101-x.md")).unwrap();
    write("2005", "[\"2100\"]");
    let report = lint(&root);
    assert_eq!(report.errors, Vec::<String>::new());
    let warned = roadmap_warnings(&report);
    assert_eq!(warned.len(), 1, "{warned:?}");
    assert!(warned[0].contains("the list"), "{warned:?}");
    let _ = fs::remove_dir_all(&root);
}

/// Branches A and B each move one listed ticket to `done/` from the same
/// base, as #819 and #822 did. Each passes the lint (a warning) and
/// `--untouched`; so does their merge on `main`, before the bot's run; the
/// bot's `roadmap` then writes both marks and the list, and `--check`
/// passes. If a stale list or mark is an error again, on a PR or on `main`
/// before the bot's run, this fails.
#[test]
fn two_parallel_prs_finishing_listed_tickets_leave_main_green() {
    let root = temp("replay");
    for args in [
        &["init", "-q", "-b", "main"][..],
        &["config", "user.name", "test"],
        &["config", "user.email", "test@example.com"],
        &["config", "core.autocrlf", "false"],
        &["config", "commit.gpgsign", "false"],
    ] {
        git(&root, args).unwrap();
    }
    let open = |id: &str, blocked_by: &str| {
        fs::write(
            root.join(format!("tickets/open/{id}-x.md")),
            ticket(id, "todo", blocked_by),
        )
        .unwrap();
    };
    open("2005", "[\"2100\", \"2101\"]");
    open("2100", "[]");
    open("2101", "[]");
    fs::write(
        root.join(ROADMAP),
        "# Roadmap\n\n## Phase 2: the MVP, parity with the game\n\n\
         | Ticket | What |\n| --- | --- |\n| 2100 | A |\n| 2101 | B |\n",
    )
    .unwrap();
    release::run(&root).unwrap();
    assert_eq!(release::check(&root).unwrap(), Vec::<String>::new());
    commit_all(&root, "base");

    for (branch, id) in [("a", "2100"), ("b", "2101")] {
        git(&root, &["switch", "-q", "-c", branch, "main"]).unwrap();
        finish(&root, id);
        commit_all(&root, branch);
        let report = lint(&root);
        assert_eq!(report.errors, Vec::<String>::new(), "{branch}");
        let warned = roadmap_warnings(&report);
        assert_eq!(warned.len(), 2, "{branch}: {warned:?}");
        assert!(
            warned.iter().any(|w| w.contains(&format!("{id} is done"))),
            "{branch}: {warned:?}"
        );
        assert_eq!(untouched(&root, "main"), Vec::<String>::new(), "{branch}");
    }

    git(&root, &["switch", "-q", "main"]).unwrap();
    git(&root, &["merge", "-q", "--no-edit", "a"]).unwrap();
    git(&root, &["merge", "-q", "--no-edit", "b"]).unwrap();
    let merged = lint(&root);
    assert_eq!(merged.errors, Vec::<String>::new());
    let warned = roadmap_warnings(&merged);
    assert_eq!(warned.len(), 3, "the list and two marks: {warned:?}");
    assert_eq!(release::check(&root).unwrap(), warned);

    // The bot's run.
    release::run(&root).unwrap();
    let written = fs::read_to_string(root.join(ROADMAP)).unwrap();
    assert!(written.contains("| 2100 (done) | A |"), "{written}");
    assert!(written.contains("| 2101 (done) | B |"), "{written}");
    assert!(written.contains("*0 tickets are left"), "{written}");
    assert_eq!(release::check(&root).unwrap(), Vec::<String>::new());
    assert_eq!(roadmap_warnings(&lint(&root)), Vec::<&str>::new());

    // A PR that wrote the marks itself fails against the base before them.
    assert_eq!(untouched(&root, "main").len(), 3);

    // Broken markers hide the list from the freshness check: the bot's
    // `--check` fails on them all the same.
    fs::write(root.join(ROADMAP), written.replace(END, "")).unwrap();
    let broken = release::check(&root).unwrap();
    assert_eq!(broken.len(), 1, "{broken:?}");
    assert!(broken[0].contains("incomplete"), "{broken:?}");
    let _ = fs::remove_dir_all(&root);
}
