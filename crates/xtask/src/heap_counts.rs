//! The guard of ticket 3929: no test of the workspace counts the heap's
//! calls with the global counter's whole-process reading. A test always
//! has another thread beside it (the test harness's main thread, which
//! allocates while the test runs), so an exact count of the process's
//! calls fails when that thread's work lands inside the window: on Linux
//! CI, "a render allocated", 4 for 0 (PR #870). A test counts its own
//! thread's calls with `global::thread_reading` instead.

use std::fs;
use std::path::{Path, PathBuf};

/// What a test must not name: built here, so this file never names it.
const WHOLE_PROCESS: &str = concat!("global::", "reading");
/// A `use` group of the `global` module, which may name it too.
const GROUP: &str = concat!("global::", "{");

/// The folders whose test files are read, from the repository's root.
const ROOTS: &[&str] = &["crates", "examples", "templates"];

/// Whether `path` is a test file: under a `tests` folder, or a
/// `tests.rs` or `*_tests.rs`.
fn is_test_file(path: &Path) -> bool {
    path.extension().is_some_and(|e| e == "rs")
        && (path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n == "tests.rs" || n.ends_with("_tests.rs"))
            || path.components().any(|c| c.as_os_str() == "tests"))
}

/// Every `.rs` file under `dir`, `target` folders left out.
fn rust_files(dir: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path.file_name().is_some_and(|n| n != "target") {
                rust_files(&path, found);
            }
        } else if path.extension().is_some_and(|e| e == "rs") {
            found.push(path);
        }
    }
}

/// Whether `line` names the whole-process reading: by its path (a call,
/// or a `use` of it), or in a `use` group of `global`.
fn names_whole_process(line: &str) -> bool {
    if line.contains(WHOLE_PROCESS) {
        return true;
    }
    line.split(GROUP).skip(1).any(|group| {
        let group = group.split('}').next().unwrap_or(group);
        group
            .split(|c: char| c == ',' || c.is_whitespace())
            .any(|name| name == "reading")
    })
}

/// The tests under `root`'s [`ROOTS`] that name the whole-process
/// reading, each with its first line that does, as `path:line` with `/`
/// between its folders. A test file is read whole; any other file from
/// its first `#[cfg(test)]` on, so its own code may read the process's
/// counts and its inline tests may not.
pub fn offenders(root: &Path) -> Vec<String> {
    let mut files = Vec::new();
    for dir in ROOTS {
        rust_files(&root.join(dir), &mut files);
    }
    files.sort();
    files
        .iter()
        .filter_map(|path| {
            let text = fs::read_to_string(path).ok()?;
            let lines: Vec<&str> = text.lines().collect();
            let from = if is_test_file(path.strip_prefix(root).unwrap_or(path)) {
                0
            } else {
                lines.iter().position(|l| l.trim() == "#[cfg(test)]")?
            };
            let line = from + lines[from..].iter().position(|l| names_whole_process(l))?;
            let shown = path.strip_prefix(root).unwrap_or(path).display();
            let shown = shown.to_string().replace('\\', "/");
            Some(format!("{shown}:{}", line + 1))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_test_counts_every_threads_calls() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let found = offenders(&root);
        assert!(
            found.is_empty(),
            "a test counts the whole process's heap calls, which the test harness's \
             own thread adds to: count this thread's with `global::thread_reading` \
             (ticket 3929): {found:?}"
        );
    }

    #[test]
    fn a_test_file_that_reads_the_whole_process_is_found() {
        let dir = std::env::temp_dir().join(format!("xtask-heap-counts-{}", std::process::id()));
        let tests = dir.join("crates/a/tests");
        fs::create_dir_all(&tests).unwrap();
        let src = dir.join("crates/a/src");
        fs::create_dir_all(&src).unwrap();
        let call = format!("    let n = {WHOLE_PROCESS}().unwrap().allocs;\n");
        let imported = format!("use shuyi_alloc_count::{GROUP}rows, reading}};\nfn f() {{}}\n");
        fs::write(tests.join("imported.rs"), imported).unwrap();
        // Its own code may read the process's counts; its inline tests may not.
        let inline = format!("{call}\n#[cfg(test)]\n{call}");
        fs::write(src.join("inline.rs"), inline).unwrap();
        fs::write(tests.join("alloc.rs"), format!("fn f() {{\n{call}}}\n")).unwrap();
        fs::write(
            tests.join("fine.rs"),
            "fn f() { global::thread_reading(); }\n",
        )
        .unwrap();
        fs::write(src.join("tests.rs"), format!("\n\n{call}")).unwrap();
        fs::write(src.join("chain_tests.rs"), &call).unwrap();
        fs::write(src.join("lib.rs"), &call).unwrap();
        let found = offenders(&dir);
        fs::remove_dir_all(&dir).unwrap();
        assert_eq!(
            found,
            [
                "crates/a/src/chain_tests.rs:1",
                "crates/a/src/inline.rs:4",
                "crates/a/src/tests.rs:3",
                "crates/a/tests/alloc.rs:2",
                "crates/a/tests/imported.rs:1"
            ]
        );
    }
}
