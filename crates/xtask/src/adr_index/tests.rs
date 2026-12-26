use std::fs;
use std::path::{Path, PathBuf};

use super::*;

fn adr(number: u32, title: &str, status: &str) -> String {
    format!(
        "# ADR-{number:04}: {title}\n\n- **Status:** {status}\n- **Date:** 2026-11-30\n\n## Context\n"
    )
}

fn index(table: &str) -> String {
    format!(
        "# ADRs\n\nHand-written.  \n\n{START}{table}{END}\n\nTemplate: [x](0000-template.md).\n"
    )
}

#[test]
fn a_wrapped_status_bullet_is_joined() {
    let text = "# ADR-0008: Targets\n\n- **Status:** Accepted; extended by\n  ADR-0012 (capabilities)\n\tand ADR-0024\n- **Date:** 2026-10-14\n";
    let row = parse("0008-targets.md", text).unwrap();
    assert_eq!(row.title, "Targets");
    assert_eq!(
        row.status,
        "Accepted; extended by ADR-0012 (capabilities) and ADR-0024"
    );
}

#[test]
fn a_status_bullet_ends_at_a_blank_line() {
    let text = "# ADR-0001: A\n\n- **Status:** Accepted\n\n  not the status\n";
    assert_eq!(parse("0001-a.md", text).unwrap().status, "Accepted");
}

#[test]
fn a_heading_without_its_number_is_refused() {
    for heading in ["# Targets", "# ADR-0009: Targets", "Targets"] {
        let text = format!("{heading}\n\n- **Status:** Accepted\n");
        let error = parse("0008-targets.md", &text).unwrap_err();
        assert!(
            error.starts_with("docs/adr/0008-targets.md: its"),
            "{error}"
        );
    }
}

#[test]
fn a_file_without_a_status_is_refused() {
    let error = parse("0001-a.md", "# ADR-0001: A\n\n- **Date:** 2026-10-14\n").unwrap_err();
    assert!(error.contains("no `- **Status:**` bullet"), "{error}");
}

#[test]
fn rows_are_sorted_by_number_and_a_pipe_is_escaped() {
    let root = temp("sorted");
    write_adr(&root, "0010-b.md", &adr(10, "B", "Accepted"));
    write_adr(
        &root,
        "0002-a.md",
        &adr(2, "A | a", "Accepted; extended by ADR-0010"),
    );
    write_adr(&root, "0000-template.md", "# ADR-NNNN: Title\n");
    write_adr(&root, "README.md", &index("\n"));
    let rows = rows(&root).unwrap();
    assert_eq!(
        render(&rows),
        "| ADR | Title | Status |\n| --- | ----- | ------ |\n\
         | [0002](0002-a.md) | A \\| a | Accepted; extended by ADR-0010 |\n\
         | [0010](0010-b.md) | B | Accepted |\n"
    );
}

#[test]
fn the_hand_written_text_around_the_block_is_kept_byte_for_byte() {
    let before = index("\n| old | rows |\n");
    let after = replace_block(&before, "| ADR |\n").unwrap();
    assert_eq!(
        after,
        format!(
            "# ADRs\n\nHand-written.  \n\n{START}\n\n| ADR |\n\n{END}\n\nTemplate: [x](0000-template.md).\n"
        )
    );
    assert!(replace_block("no markers\n", "| ADR |\n").is_err());
}

#[test]
fn untouched_passes_on_an_untouched_block_and_fails_on_an_edited_row() {
    let base = index("\n\n| [0001](0001-a.md) | A | Accepted |\n\n");
    let prose_edited = base.replace("Hand-written.", "Hand-written, and more.");
    assert_eq!(compare_blocks(&base, &prose_edited), Ok(()));
    assert_eq!(compare_blocks(&base, &base.replace('\n', "\r\n")), Ok(()));

    let row_edited = base.replace("Accepted |", "Accepted; extended by ADR-0002 |");
    let error = compare_blocks(&base, &row_edited).unwrap_err();
    assert!(error.contains("a row was edited"), "{error}");
    assert!(error.contains("adr-index bot"), "{error}");

    let removed = "# ADRs\n\n| [0001](0001-a.md) | A | Accepted |\n";
    assert!(
        compare_blocks(&base, removed)
            .unwrap_err()
            .contains("markers were removed")
    );
}

#[test]
fn the_pr_that_adds_the_markers_passes() {
    let base = "# ADRs\n\n| [0001](0001-a.md) | A | Accepted |\n";
    assert_eq!(compare_blocks(base, &index("\n\n| x |\n\n")), Ok(()));
    assert_eq!(compare_blocks("", &index("")), Ok(()));
}

#[test]
fn check_fails_on_a_stale_table_and_passes_after_write() {
    let root = temp("check");
    write_adr(&root, "0001-a.md", &adr(1, "A", "Accepted"));
    write_adr(&root, "README.md", &index("\n"));
    assert_eq!(run(&root, &Mode::Check).len(), 1);
    assert_eq!(run(&root, &Mode::Write), Vec::<String>::new());
    assert_eq!(run(&root, &Mode::Check), Vec::<String>::new());
    let text = fs::read_to_string(root.join(ADR_INDEX)).unwrap();
    assert!(
        text.contains("| [0001](0001-a.md) | A | Accepted |\n"),
        "{text}"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn modes_parse() {
    let args = |list: &[&str]| list.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    assert_eq!(Mode::parse(&args(&["--write"])), Some(Mode::Write));
    assert_eq!(Mode::parse(&args(&["--check"])), Some(Mode::Check));
    assert_eq!(
        Mode::parse(&args(&["--untouched", "origin/main"])),
        Some(Mode::Untouched("origin/main".into()))
    );
    assert_eq!(Mode::parse(&args(&["--untouched"])), None);
    assert_eq!(Mode::parse(&args(&[])), None);
}

/// Three branches off one `main`: two each add an ADR, and one adds an ADR
/// that extends an old one (its `Status:` line changed). None edits the
/// index, so every pair merges cleanly, and `--write` on the merge lists
/// all three.
#[test]
fn three_adr_branches_merge_without_a_conflict() {
    let root = temp("merge");
    for args in [
        &["init", "-q", "-b", "main"][..],
        &["config", "user.name", "test"],
        &["config", "user.email", "test@example.com"],
        &["config", "core.autocrlf", "false"],
        &["config", "commit.gpgsign", "false"],
    ] {
        git(&root, args).unwrap();
    }
    write_adr(&root, "0001-old.md", &adr(1, "Old", "Accepted"));
    write_adr(&root, "README.md", &index("\n"));
    assert_eq!(run(&root, &Mode::Write), Vec::<String>::new());
    commit_all(&root, "base");

    let branch = |name: &str, change: &dyn Fn()| {
        git(&root, &["switch", "-q", "-c", name, "main"]).unwrap();
        change();
        commit_all(&root, name);
        assert_eq!(
            run(&root, &Mode::Untouched("main".into())),
            Vec::<String>::new()
        );
    };
    branch("a", &|| {
        write_adr(&root, "0002-a.md", &adr(2, "A", "Accepted"));
    });
    branch("b", &|| {
        write_adr(&root, "0003-b.md", &adr(3, "B", "Accepted"));
    });
    branch("c", &|| {
        write_adr(&root, "0004-c.md", &adr(4, "C", "Accepted"));
        write_adr(
            &root,
            "0001-old.md",
            &adr(1, "Old", "Accepted; extended by ADR-0004"),
        );
    });

    for (left, right) in [("a", "b"), ("a", "c"), ("b", "c"), ("main", "c")] {
        git(&root, &["merge-tree", "--write-tree", left, right])
            .unwrap_or_else(|e| panic!("{left} and {right} conflict: {e}"));
    }
    git(&root, &["switch", "-q", "main"]).unwrap();
    git(&root, &["merge", "-q", "--no-edit", "a", "b", "c"]).unwrap();
    assert_eq!(run(&root, &Mode::Write), Vec::<String>::new());
    let text = fs::read_to_string(root.join(ADR_INDEX)).unwrap();
    for row in [
        "| [0001](0001-old.md) | Old | Accepted; extended by ADR-0004 |",
        "| [0002](0002-a.md) | A | Accepted |",
        "| [0003](0003-b.md) | B | Accepted |",
        "| [0004](0004-c.md) | C | Accepted |",
    ] {
        assert!(text.contains(row), "{row} not in:\n{text}");
    }
    assert_eq!(run(&root, &Mode::Check), Vec::<String>::new());

    let unknown = run(&root, &Mode::Untouched("no-such-branch".into()));
    assert!(
        unknown.len() == 1 && unknown[0].contains("not a commit"),
        "{unknown:?}"
    );
    write_adr(&root, "0005-bad.md", "# Bad\n\n- **Status:** Accepted\n");
    let bad = run(&root, &Mode::Untouched("main".into()));
    assert!(bad.len() == 1 && bad[0].contains("0005-bad.md"), "{bad:?}");
    let _ = fs::remove_dir_all(&root);
}

/// A base whose tree has no index yet reads as one without markers.
#[test]
fn a_base_without_the_index_passes() {
    let root = temp("no-index");
    for args in [
        &["init", "-q", "-b", "main"][..],
        &["config", "user.name", "test"],
        &["config", "user.email", "test@example.com"],
        &["config", "commit.gpgsign", "false"],
    ] {
        git(&root, args).unwrap();
    }
    write_adr(&root, "0001-a.md", &adr(1, "A", "Accepted"));
    commit_all(&root, "base");
    write_adr(&root, "README.md", &index("\n"));
    assert_eq!(
        run(&root, &Mode::Untouched("main".into())),
        Vec::<String>::new()
    );
    let _ = fs::remove_dir_all(&root);
}

/// A shallow clone without the base (CI's `test` job) warns, not fails.
#[test]
fn a_shallow_clone_without_the_base_is_not_an_error() {
    let origin = temp("shallow-origin");
    for args in [
        &["init", "-q", "-b", "work"][..],
        &["config", "user.name", "test"],
        &["config", "user.email", "test@example.com"],
        &["config", "commit.gpgsign", "false"],
    ] {
        git(&origin, args).unwrap();
    }
    write_adr(&origin, "0001-a.md", &adr(1, "A", "Accepted"));
    write_adr(&origin, "README.md", &index("\n"));
    commit_all(&origin, "one");
    write_adr(&origin, "0002-b.md", &adr(2, "B", "Accepted"));
    commit_all(&origin, "two");
    let clone = temp("shallow-clone");
    fs::remove_dir_all(&clone).unwrap();
    let path = origin.display().to_string().replace('\\', "/");
    let url = if path.starts_with('/') {
        format!("file://{path}")
    } else {
        format!("file:///{path}")
    };
    let parent = clone.parent().unwrap();
    let name = clone.file_name().unwrap().to_str().unwrap();
    git(parent, &["clone", "-q", "--depth=1", &url, name]).unwrap();
    assert!(is_shallow(&clone));
    let (errors, _) = guard_with(&clone, |_| vec!["checked".to_owned()]);
    assert_eq!(errors, Vec::<String>::new());
    let _ = fs::remove_dir_all(&origin);
    let _ = fs::remove_dir_all(&clone);
}

fn temp(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("xtask-adr-index-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join(ADR_DIR)).unwrap();
    root
}

fn write_adr(root: &Path, name: &str, text: &str) {
    fs::write(root.join(ADR_DIR).join(name), text).unwrap();
}

fn commit_all(root: &Path, message: &str) {
    git(root, &["add", "-A"]).unwrap();
    git(root, &["commit", "-q", "-m", message]).unwrap();
}
