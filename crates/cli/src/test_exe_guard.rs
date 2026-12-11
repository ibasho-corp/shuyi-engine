//! The guard of ticket 3931: no test makes a file executable in its own
//! process. A test that wrote a program with `fs::write` and ran it could
//! fail with "Text file busy" when another test thread's `fork` held the
//! file open (`crate::test_exe` says how). Every such write goes through
//! `test_exe::write_executable`, and this test reads every Rust file of
//! the repository for one that doesn't: a mode literal with an execute
//! bit, or a copy of a program cargo built, in test code. A mode held in
//! a variable escapes it.

use std::fs;
use std::path::{Path, PathBuf};

/// The folders whose Rust files are read, from the repository's root.
const ROOTS: &[&str] = &["crates", "examples", "templates", "fuzz"];

/// The files left out: the helper, and this guard, whose tests hold the
/// lines it finds.
const LEFT_OUT: &[&str] = &["test_exe.rs", "test_exe_guard.rs"];

/// Why `line` writes a program the unsafe way, or `None`.
fn unsafe_write(line: &str) -> Option<&'static str> {
    for call in ["from_mode(", "set_mode(", ".mode("] {
        let mut rest = line;
        while let Some(at) = rest.find(call) {
            rest = &rest[at + call.len()..];
            if octal(rest).is_some_and(|mode| mode & 0o111 != 0) {
                return Some("sets an execute bit in this process");
            }
        }
    }
    if line.contains(r#"copy(env!("CARGO_BIN_EXE_"#) {
        return Some("copies a program in this process");
    }
    None
}

/// The octal literal `text` starts with (`0o755`, `0o7_55`), if any.
fn octal(text: &str) -> Option<u32> {
    let digits = text.trim_start().strip_prefix("0o")?;
    let end = digits
        .find(|c: char| !(c.is_digit(8) || c == '_'))
        .unwrap_or(digits.len());
    u32::from_str_radix(&digits[..end].replace('_', ""), 8).ok()
}

/// Whether all of `path` is test code: a `tests.rs` or `*_tests.rs`, or a
/// file in a `tests` folder.
fn is_test_file(path: &Path) -> bool {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    name == "tests.rs"
        || name.ends_with("_tests.rs")
        || path.components().any(|c| c.as_os_str() == "tests")
}

/// The lines of `text` that are test code, numbered from 1: all of a test
/// file, or what follows another file's first `#[cfg(test)]`.
fn test_lines<'a>(path: &Path, text: &'a str) -> Vec<(usize, &'a str)> {
    let mut testing = is_test_file(path);
    let mut lines = Vec::new();
    for (index, line) in text.lines().enumerate() {
        testing |= line.contains("#[cfg(test)]") || line.contains("#[cfg(all(test");
        if testing {
            lines.push((index + 1, line));
        }
    }
    lines
}

/// Every `.rs` file under `dir`, but in a build's output or a hidden
/// folder.
fn rust_files(dir: &Path, files: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if path.is_dir() {
            if name != "target" && !name.starts_with('.') {
                rust_files(&path, files);
            }
        } else if name.ends_with(".rs") {
            files.push(path);
        }
    }
}

#[test]
fn no_test_writes_a_program_in_its_own_process() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    for dir in ROOTS {
        rust_files(&root.join(dir), &mut files);
    }
    // The walk reached the writers ticket 3931 moved to the helper.
    for writer in [
        "crates/cli/src/export/launcher/tests.rs",
        "crates/cli/tests/it/binary.rs",
        "crates/xtask/src/ids/git_tests.rs",
    ] {
        assert!(
            files.iter().any(|f| f.ends_with(writer)),
            "{writer} wasn't read"
        );
    }
    let mut found = Vec::new();
    for file in &files {
        let name = file.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if LEFT_OUT.contains(&name) {
            continue;
        }
        let bytes = fs::read(file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
        let text = String::from_utf8_lossy(&bytes);
        let shown = file.strip_prefix(&root).unwrap_or(file).display();
        for (number, line) in test_lines(file, &text) {
            if let Some(why) = unsafe_write(line) {
                found.push(format!("{shown}:{number}: {why}"));
            }
        }
    }
    assert!(
        found.is_empty(),
        "a test makes a program in its own process, which can fail to start \
         with \"Text file busy\" when another test's fork holds it open: \
         write it with `test_exe::write_executable` (ticket 3931)\n{}",
        found.join("\n")
    );
}

#[test]
fn the_reader_finds_an_execute_bit_or_a_copied_program_and_nothing_else() {
    for line in [
        "fs::set_permissions(&p, fs::Permissions::from_mode(0o755)).unwrap();",
        "fs::set_permissions(&p, Permissions::from_mode( 0o7_50 ))",
        "permissions.set_mode(0o700);",
        "OpenOptions::new().write(true).mode(0o111).open(&p)",
        "x.mode(0o644); y.mode(0o755)",
        r#"fs::copy(env!("CARGO_BIN_EXE_shuyi"), &exe).unwrap();"#,
        r#"std::fs::copy(env!("CARGO_BIN_EXE_other"), &to)"#,
    ] {
        assert!(unsafe_write(line).is_some(), "{line}");
    }
    for line in [
        "fs::set_permissions(&p, fs::Permissions::from_mode(0o644)).unwrap();",
        "permissions.set_mode(mode);",
        "assert_eq!(mode(\"hello-grid\") & 0o777, 0o750);",
        "fs::copy(&from, &to).unwrap();",
        r#"Command::new(env!("CARGO_BIN_EXE_shuyi"))"#,
        "crate::test_exe::write_executable(&hook, script.as_bytes(), 0o755);",
    ] {
        assert_eq!(unsafe_write(line), None, "{line}");
    }
}

#[test]
fn test_code_is_a_test_file_or_what_follows_cfg_test() {
    let text = "fn run() { from_mode(0o755) }\n#[cfg(test)]\nmod tests {\n    x\n}\n";
    let lines = test_lines(Path::new("crates/a/src/lib.rs"), text);
    assert_eq!(lines.first(), Some(&(2, "#[cfg(test)]")));
    assert_eq!(lines.len(), 4);
    for path in [
        "crates/a/src/b/tests.rs",
        "crates/a/src/git_tests.rs",
        "crates/a/tests/it/main.rs",
    ] {
        assert_eq!(test_lines(Path::new(path), text).len(), 5, "{path}");
    }
}
