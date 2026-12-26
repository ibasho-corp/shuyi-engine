use super::*;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

/// A scratch repository: `main` with a commit, a `pr` branch off it with
/// one, then `main` moved on with one more. `pr` is checked out. With
/// `conflict`, `main`'s new commit and `pr`'s write the same file.
fn scratch(name: &str, conflict: bool) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("xtask-pr-base-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let write = |file: &str, text: &str| fs::write(dir.join(file), text).unwrap();
    write("start.txt", "start\n");
    run(&dir, &["init", "-q", "-b", "main"]);
    run(&dir, &["add", "-A"]);
    commit(&dir, "start");
    run(&dir, &["switch", "-q", "-c", "pr"]);
    write("shared.txt", "the PR's\n");
    write("pr.txt", "pr\n");
    run(&dir, &["add", "-A"]);
    commit(&dir, "the PR");
    run(&dir, &["switch", "-q", "main"]);
    if conflict {
        write("shared.txt", "main's\n");
    }
    write("main.txt", "main\n");
    run(&dir, &["add", "-A"]);
    commit(&dir, "main moves on");
    run(&dir, &["switch", "-q", "pr"]);
    dir
}

fn git_out(dir: &Path, args: &[&str]) -> std::process::Output {
    Command::new("git")
        .args([
            "-c",
            "user.name=xtask",
            "-c",
            "user.email=xtask@example.com",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap()
}

fn run(dir: &Path, args: &[&str]) -> String {
    let out = git_out(dir, args);
    assert!(
        out.status.success(),
        "git {}: {}",
        args.join(" "),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

fn commit(dir: &Path, message: &str) {
    run(dir, &["commit", "-q", "-m", message]);
}

#[test]
fn a_merge_stopped_on_a_conflict_counts_from_the_bases_tip() {
    let dir = scratch("conflict", true);
    // It stops on the conflict and exits non-zero.
    let merged = git_out(&dir, &["merge", "--no-commit", "--no-ff", "main"]);
    assert!(
        !merged.status.success(),
        "the merge should stop on its conflict"
    );
    let tip = run(&dir, &["rev-parse", "main"]);
    assert_eq!(pr_base(&dir, "main").unwrap(), tip);
    // `HEAD`'s own base is still the old one.
    assert_eq!(
        head_base(&dir, "main").unwrap(),
        run(&dir, &["rev-parse", "main~1"])
    );
    // `pr-size` counts the PR's files, not the one `main` brings.
    let (files, _) = crate::pr_size::files_of(&dir, "main", crate::pr_size::Tree::Working).unwrap();
    let mut names: Vec<&str> = files.iter().map(|(path, _)| path.as_str()).collect();
    names.sort_unstable();
    assert_eq!(names, ["pr.txt", "shared.txt"]);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_merge_waiting_with_no_conflict_counts_from_the_bases_tip() {
    let dir = scratch("clean", false);
    run(&dir, &["merge", "-q", "--no-commit", "--no-ff", "main"]);
    let tip = run(&dir, &["rev-parse", "main"]);
    assert_eq!(pr_base(&dir, "main").unwrap(), tip);
    // `gates` and `docs-rules` read the PR's files, not `main.txt`.
    let ours = ["pr.txt", "shared.txt"];
    let during = crate::gates::changed(&dir, "main").unwrap();
    assert_eq!(during.paths, ours);
    assert!(during.dirty);
    let mut docs = crate::docs_rules::changed_files(&dir, "main", None).unwrap();
    docs.sort();
    assert_eq!(docs, ours);
    // After the commit, the plain merge base says the same, and so do they.
    commit(&dir, "merge main");
    assert_eq!(pr_base(&dir, "main").unwrap(), tip);
    let after = crate::gates::changed(&dir, "main").unwrap();
    assert_eq!(after.paths, ours);
    assert!(!after.dirty);
    let mut committed = crate::docs_rules::changed_files(&dir, "main", Some("HEAD")).unwrap();
    committed.sort();
    assert_eq!(committed, ours);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn with_no_merge_pending_it_is_the_merge_base_with_head() {
    let dir = scratch("none", false);
    let expected = run(&dir, &["merge-base", "main", "HEAD"]);
    assert_eq!(pr_base(&dir, "main").unwrap(), expected);
    assert_eq!(head_base(&dir, "main").unwrap(), expected);
    let _ = fs::remove_dir_all(&dir);
}

/// The calls of `merge-base` with `HEAD` that don't go through
/// [`pr_base`]: a file, the trimmed line holding `"merge-base"`, and why
/// it is not a working-tree diff. A new call, even in one of these files,
/// fails the guard.
const ALLOWED: &[(&str, &str, &str)] = &[
    (
        "pr_base.rs",
        r#"let mut args = vec!["merge-base", base, "HEAD"];"#,
        "the one place: it adds each MERGE_HEAD",
    ),
    (
        "pr_base.rs",
        r#"Ok(git(repo_root, &["merge-base", base, "HEAD"])?"#,
        "head_base: a count of what the commit HEAD holds",
    ),
    (
        "api.rs",
        r#"None => run_ok(runner, root, "git", &["merge-base", "HEAD", "main"])?"#,
        "base_revision: the API gate compares committed trees",
    ),
    (
        "adr_index.rs",
        r#"let base = git(root, &["merge-base", "HEAD", main])?;"#,
        "guard_base: committed history only",
    ),
    (
        "docs_rules.rs",
        r#"Some(head) => git(repo_root, &["merge-base", base, head])?"#,
        "changed_files with a head: committed trees",
    ),
];

/// Whether `line` names `HEAD` or `head` as a word.
fn names_head(line: &str) -> bool {
    line.contains("\"HEAD\"")
        || line
            .split(|c: char| !(c.is_alphanumeric() || c == '_'))
            .any(|word| word == "head" || word == "HEAD")
}

/// The lines of `text` (a `.rs` file named `file`) that call `merge-base`
/// with `HEAD` and are not on [`ALLOWED`]: comments and the item after
/// each `#[cfg(test)]` are skipped.
fn bad_calls(file: &str, text: &str) -> Vec<String> {
    let lines: Vec<&str> = text.lines().collect();
    let mut found = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i].trim();
        if line.starts_with("#[cfg(test)]") {
            i = after_item(&lines, i + 1);
            continue;
        }
        if line.starts_with("//") || !line.contains("\"merge-base\"") {
            i += 1;
            continue;
        }
        let near = lines[i..lines.len().min(i + 3)]
            .iter()
            .any(|l| !l.trim().starts_with("//") && names_head(l));
        let allowed = ALLOWED
            .iter()
            .any(|(f, call, _)| *f == file && *call == line);
        if near && !allowed {
            found.push(format!("{file}:{}: {line}", i + 1));
        }
        i += 1;
    }
    found
}

/// The index of the line after the item starting at `start`: a line ending
/// in `;`, or a block up to its matching closing brace.
fn after_item(lines: &[&str], start: usize) -> usize {
    let mut depth = 0i32;
    let mut opened = false;
    for (i, line) in lines.iter().enumerate().skip(start) {
        let code = line.split("//").next().unwrap_or("");
        for c in code.chars() {
            match c {
                '{' => {
                    depth += 1;
                    opened = true;
                }
                '}' => depth -= 1,
                _ => {}
            }
        }
        if (opened && depth <= 0) || (!opened && code.trim_end().ends_with(';')) {
            return i + 1;
        }
    }
    lines.len()
}

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            if path.file_name().is_some_and(|n| n != "tests") {
                sources(&path, out);
            }
        } else if path.extension().is_some_and(|e| e == "rs")
            && path.file_name().is_some_and(|n| n != "tests.rs")
        {
            out.push(path);
        }
    }
}

/// Every working-tree diff against a merge base with `HEAD` in xtask goes
/// through [`pr_base`] (ticket 3940): a new call elsewhere counts a
/// pending merge as the PR's.
#[test]
fn no_merge_base_with_head_bypasses_pr_base() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    sources(&src, &mut files);
    assert!(
        files.len() > 20,
        "the scan found too few sources: {files:?}"
    );
    let mut bad = Vec::new();
    let mut seen = Vec::new();
    for path in &files {
        let name = path
            .strip_prefix(&src)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        let text = fs::read_to_string(path).unwrap();
        bad.extend(bad_calls(&name, &text));
        for (file, call, _) in ALLOWED {
            if *file == name && text.lines().any(|l| l.trim() == *call) {
                seen.push((*file, *call));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "a `merge-base` with HEAD outside `pr_base` (use `pr_base::pr_base`, or add it to ALLOWED with why it compares committed trees):\n{}",
        bad.join("\n")
    );
    for (file, call, _) in ALLOWED {
        assert!(
            seen.contains(&(*file, *call)),
            "ALLOWED names a call that is gone: {file}: {call}"
        );
    }
}

#[test]
fn the_scan_catches_a_planted_call_in_any_file() {
    let planted = "fn f() {\n    let from = git(root, &[\"merge-base\", base, \"HEAD\"])?;\n}\n";
    assert_eq!(bad_calls("gates.rs", planted).len(), 1);
    // In an allowed file, a call not on the list fails too.
    assert_eq!(bad_calls("api.rs", planted).len(), 1);
    // Over three lines, `head` as a variable.
    let spread = "let base = git(\n    &[\"merge-base\",\n      base, head])?;\n";
    assert_eq!(bad_calls("tickets.rs", spread).len(), 1);
    // A test item is skipped, and the scan goes on after it.
    let after_test = format!(
        "#[cfg(test)]\nconst X: &[&str] = &[\"a\"];\n{planted}#[cfg(test)]\nmod tests {{\n    {planted}\n}}\n"
    );
    assert_eq!(bad_calls("gates.rs", &after_test).len(), 1);
    // A comment is no call, nor a merge-base without HEAD.
    assert_eq!(
        bad_calls("x.rs", "// git merge-base base HEAD \"merge-base\"\n"),
        Vec::<String>::new()
    );
    assert_eq!(
        bad_calls("x.rs", "git(&[\"merge-base\", a, b])\n"),
        Vec::<String>::new()
    );
}

#[test]
fn a_merge_head_that_cant_be_read_is_an_error_not_no_merge() {
    let dir = scratch("unreadable", false);
    // A directory where the file goes: it exists, and can't be read.
    fs::create_dir_all(dir.join(".git").join("MERGE_HEAD")).unwrap();
    let git = |args: &[&str]| Ok(run(&dir, args) + "\n");
    let error = pr_base(&dir, "main").unwrap_err();
    assert!(error.contains("can't be read"), "{error}");
    assert!(unreadable_merge_head(&dir, &git).is_some());
    fs::remove_dir_all(dir.join(".git").join("MERGE_HEAD")).unwrap();
    assert_eq!(unreadable_merge_head(&dir, &git), None);
    let _ = fs::remove_dir_all(&dir);
}
