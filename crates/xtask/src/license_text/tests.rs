use std::path::{Path, PathBuf};

use super::*;
use crate::pr_size::git;

#[test]
fn each_phrase_is_found_in_any_case_and_after_any_comment_mark() {
    for phrase in PHRASES {
        for line in [
            (*phrase).to_owned(),
            format!("// {phrase} v3"),
            format!("# {}", phrase.to_uppercase()),
            format!("/* {}", phrase.to_lowercase()),
            format!(" * under the {phrase}, see"),
        ] {
            assert_eq!(matches(&line).next(), Some(*phrase), "{line}");
        }
    }
}

#[test]
fn a_copyright_notice_is_one_at_the_start_of_a_line() {
    for line in [
        "Copyright (c) 2031 Someone",
        "// Copyright (C) 2031 Someone",
        "//! copyright (c) Someone",
        "# Copyright © Someone",
        "/* Copyright 1999 Someone",
        " * COPYRIGHT 2031, Someone",
        "<!-- Copyright 2031 Someone -->",
    ] {
        assert_eq!(matches(line).next(), Some(COPYRIGHT), "{line}");
    }
}

#[test]
fn prose_about_licenses_passes() {
    for line in [
        "/// the copyright line",
        "// Copyright is the author's",
        "// Copyright 3000 credits",
        "// Copyright 20 years on",
        "// Copyright 20",
        "// the line reads Copyright (c) 2031",
        "license = \"MIT OR Apache-2.0\"",
        "// a GPL program, run as a black box",
        "",
    ] {
        assert_eq!(matches(line).next(), None, "{line}");
    }
}

#[test]
fn notice_files_the_tickets_and_the_docs_may_hold_license_text() {
    for path in [
        "LICENSE-MIT",
        "foo-LICENSE.txt",
        "crates/a/src/foo-LICENSE.txt",
        "crates/a/LICENSE.txt",
        "NOTICES.txt",
        "crates/a/NOTICE",
        "crates/a/src/snapshots/a.snap",
        "tickets/open/2847-a.md",
        "docs/adr/0250-a.md",
    ] {
        assert!(allowed(path, "GPL-3.0", &[]), "{path}");
    }
    for path in [
        "crates/a/src/lib.rs",
        "crates/a/LICENSE-MIT",
        "crates/a/src/license.txt",
        "crates/a/src/notices.rs",
        "crates/docs/a.md",
        "README.md",
    ] {
        assert!(!allowed(path, "GPL-3.0", &[]), "{path}");
    }
}

#[test]
fn the_allow_file_lets_a_path_a_glob_or_one_phrase_through() {
    let allow = parse_allow(
        "# A note.\n\ncrates/a.rs  # why\ncrates/b/**/*.toml # why\ndeny.toml | MPL-2.0 # why\n",
    )
    .expect("it parses");
    assert!(allowed("crates/a.rs", "GPL-3.0", &allow));
    assert!(allowed("crates/b/c/d.toml", COPYRIGHT, &allow));
    assert!(allowed("deny.toml", "MPL-2.0", &allow));
    assert!(!allowed("deny.toml", "GPL-3.0", &allow));
    assert!(!allowed("crates/c.rs", "GPL-3.0", &allow));
}

#[test]
fn an_allow_entry_says_why_and_names_a_known_phrase() {
    for (text, error) in [
        ("# A note.\na.rs\n", ":2: say why"),
        ("a.rs #  \n", ":1: say why"),
        ("a.rs | MIT # why\n", ":1: `MIT` is no phrase"),
    ] {
        let got = parse_allow(text).expect_err(text);
        assert!(got.contains(error), "{got}");
    }
}

#[test]
fn each_entry_of_the_allow_file_matches_a_tracked_file() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let text = std::fs::read_to_string(root.join(ALLOW)).expect("the allow file");
    let tracked = git(&root, &["ls-files", "--cached", "--others"]).expect("git ls-files");
    for entry in parse_allow(&text).expect("it parses") {
        assert!(
            tracked
                .lines()
                .any(|path| docs_rules::matches(&entry.glob, path)),
            "{ALLOW}: `{}` matches no file: take it off",
            entry.glob
        );
    }
}

#[test]
fn a_hunk_header_gives_its_counts() {
    assert_eq!(hunk("@@ -3 +4 @@ fn a()"), Some((1, 4, 1)));
    assert_eq!(hunk("@@ -3,0 +4,2 @@"), Some((0, 4, 2)));
    assert_eq!(hunk("-- a line"), None);
}

#[test]
fn a_line_that_reads_like_a_header_stays_a_line() {
    let diff = "\
diff --git a/a b.rs b/a b.rs
--- a/a b.rs\t
+++ b/a b.rs\t
@@ -2 +2,2 @@
--- a/x
+++ b/x
+two
\\ No newline at end of file
@@ -9,0 +11 @@
+three
";
    let lines: Vec<_> = parse_diff(diff)
        .into_iter()
        .map(|added| (added.path, added.line, added.text))
        .collect();
    let at = |line, text: &str| ("a b.rs".to_owned(), line, text.to_owned());
    assert_eq!(lines, [at(2, "++ b/x"), at(3, "two"), at(11, "three")]);
}

#[test]
fn a_quoted_path_is_its_files_not_the_last_ones() {
    let diff = "\
+++ b/docs/a.md
@@ -0,0 +1 @@
+one
+++ \"b/src/a\\\"b\\\\c.rs\"
@@ -0,0 +1 @@
+two
";
    let paths: Vec<_> = parse_diff(diff).into_iter().map(|a| a.path).collect();
    assert_eq!(paths, ["docs/a.md", "src/a\"b\\c.rs"]);
}

/// A scratch repository on a branch off `main`, whose commit holds `files`
/// and an allow file for `crates/ok.rs`.
fn repository(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("xtask-license-text-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temporary folder");
    for args in [
        &["init", "-q", "-b", "main"][..],
        &["config", "user.name", "test"],
        &["config", "user.email", "test@example.com"],
        &["config", "core.autocrlf", "false"],
        &["config", "commit.gpgsign", "false"],
    ] {
        git(&dir, args).expect("git init");
    }
    write(&dir, ALLOW, "crates/ok.rs  # a test's\n");
    for (path, text) in files {
        write(&dir, path, text);
    }
    commit(&dir);
    git(&dir, &["switch", "-q", "-c", "branch"]).expect("switch");
    dir
}

fn write(dir: &Path, path: &str, text: &str) {
    let path = dir.join(path);
    std::fs::create_dir_all(path.parent().expect("a folder")).expect("folder");
    std::fs::write(path, text).expect("write");
}

fn commit(dir: &Path) {
    git(dir, &["add", "-A"]).expect("add");
    git(dir, &["commit", "-q", "-m", "a commit"]).expect("commit");
}

#[test]
fn a_phrase_allowed_in_a_file_lets_no_other_through_on_its_line() {
    let dir = repository("phrase", &[]);
    write(&dir, ALLOW, "deny.toml | GPL-3.0  # a test's\n");
    write(
        &dir,
        "deny.toml",
        "# not GPL-3.0\n# SPDX-License-Identifier: GPL-3.0\n# Copyright (c) 2031 A, GPL-3.0\n",
    );
    // The allow file isn't on its own list here.
    let errors: Vec<_> = run(&dir, Some("main"))
        .into_iter()
        .filter(|error| error.starts_with("deny.toml"))
        .collect();
    assert_eq!(
        errors,
        [
            "deny.toml:2: SPDX-License-Identifier",
            "deny.toml:3: a copyright notice",
        ]
    );
    let _ = std::fs::remove_dir_all(&dir);
}

const GPL: &str = "// GNU General Public License\n";

#[test]
fn an_added_line_fails_outside_the_allowed_paths_committed_or_not() {
    let dir = repository("added", &[("crates/a.rs", "one\ntwo\n")]);
    write(&dir, "crates/a.rs", &format!("one\n{GPL}two\n"));
    write(&dir, "crates/ok.rs", GPL);
    write(&dir, "docs/a.md", GPL);
    write(&dir, "tickets/open/a.md", GPL);
    write(&dir, "crates/foo-LICENSE.txt", GPL);
    commit(&dir);
    write(
        &dir,
        "crates/b.rs",
        "//! B.\n\n// SPDX-License-Identifier: MIT\n",
    );
    write(&dir, "crates/binary", &format!("\0{GPL}"));
    assert_eq!(
        run(&dir, Some("main")),
        [
            "crates/a.rs:2: GNU General Public License",
            "crates/b.rs:3: SPDX-License-Identifier",
        ]
    );
    // With no `--base` and no `origin/main`, `main` is the base.
    assert_eq!(run(&dir, None).len(), 2);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_removed_line_and_a_renamed_files_old_lines_pass() {
    let body = "a line of the file\n".repeat(20);
    let held = format!("{GPL}{body}");
    let dir = repository("removed", &[("crates/a.rs", &held), ("crates/b.rs", &held)]);
    write(&dir, "crates/a.rs", &body);
    git(&dir, &["mv", "crates/b.rs", "crates/c.rs"]).expect("mv");
    commit(&dir);
    assert_eq!(run(&dir, Some("main")), Vec::<String>::new());
    // A line the rename's commit adds counts, under the new name.
    write(
        &dir,
        "crates/c.rs",
        &format!("{held}// Copyright (c) 2031 Someone\n"),
    );
    assert_eq!(
        run(&dir, Some("main")),
        ["crates/c.rs:22: a copyright notice"]
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_missing_allow_file_or_base_is_an_error() {
    let dir = repository("missing", &[]);
    assert_eq!(run(&dir, Some("no-such-rev")).len(), 1);
    std::fs::remove_file(dir.join(ALLOW)).expect("remove");
    let errors = run(&dir, Some("main"));
    assert!(errors[0].contains("can't be read"), "{errors:?}");
    let _ = std::fs::remove_dir_all(&dir);
}
