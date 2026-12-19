//! The guard: no test makes a file executable in its own process. A test that wrote a program with `fs::write` and ran it could
//! fail with "Text file busy" when another test thread's `fork` held the
//! file open (`crate::test_exe` says how). Every such write goes through
//! `test_exe::write_executable`, and this test reads every Rust file of
//! the repository for one that doesn't: a mode literal with an execute
//! bit, or a copy of a program cargo built, in test code. Test code is a
//! test file, what follows a file's first `#[cfg(test)]`, and a module a
//! file declares under `#[cfg(test)]` (`#[cfg(test)] mod name;`), whose
//! own file says nothing of tests. A call may spread over a few lines;
//! a mode held in a variable escapes it.

// Ticket 3931.

use std::fs;
use std::path::{Component, Path, PathBuf};

/// The folders whose Rust files are read, from the repository's root.
pub(crate) const ROOTS: &[&str] = &["crates", "examples", "templates", "fuzz"];

/// The files left out: the helper, and this guard, whose tests hold the
/// lines it finds.
const LEFT_OUT: &[&str] = &["test_exe.rs", "test_exe_guard.rs"];

/// Why `line` writes a program the unsafe way, or `None`.
fn unsafe_write(line: &str) -> Option<&'static str> {
    unsafe_calls(line).first().map(|&(_, why)| why)
}

/// Each call in `text` that writes a program the unsafe way: where it
/// starts, and why.
fn unsafe_calls(text: &str) -> Vec<(usize, &'static str)> {
    let mut calls = Vec::new();
    for call in ["from_mode(", "set_mode(", ".mode("] {
        for (at, _) in text.match_indices(call) {
            if octal(&text[at + call.len()..]).is_some_and(|mode| mode & 0o111 != 0) {
                calls.push((at, "sets an execute bit in this process"));
            }
        }
    }
    for (at, _) in text.match_indices(r#"copy(env!("CARGO_BIN_EXE_"#) {
        calls.push((at, "copies a program in this process"));
    }
    calls.sort_unstable();
    calls
}

/// How many lines one call may spread over and still be found.
const SPAN: usize = 4;

/// The unsafe writes of `lines` (numbered as `test_lines` gives them),
/// with why: each line is read with up to `SPAN - 1` lines after it, so a
/// call spread over lines is found too, and reported on the line it
/// starts.
fn unsafe_writes(lines: &[(usize, &str)]) -> Vec<(usize, &'static str)> {
    let mut found = Vec::new();
    for (index, (number, line)) in lines.iter().enumerate() {
        let end = (index + SPAN).min(lines.len());
        let joined: String = lines[index..end]
            .iter()
            .map(|(_, line)| line.trim())
            .collect();
        let first = line.trim().len();
        found.extend(
            unsafe_calls(&joined)
                .into_iter()
                .filter(|&(at, _)| at < first)
                .map(|(_, why)| (*number, why)),
        );
    }
    found
}

/// The octal literal `text` starts with (`0o755`, `0o7_55`), if any.
fn octal(text: &str) -> Option<u32> {
    let digits = text.trim_start().strip_prefix("0o")?;
    let end = digits
        .find(|c: char| !(c.is_digit(8) || c == '_'))
        .unwrap_or(digits.len());
    u32::from_str_radix(&digits[..end].replace('_', ""), 8).ok()
}

/// Whether all of `path` is test code: a `tests.rs` or `*_tests.rs`, a
/// file in a `tests` folder, or a module's file or folder in `modules`
/// (those `test_modules` found).
fn is_test_file(path: &Path, modules: &[PathBuf]) -> bool {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    let path = tidy(path);
    name == "tests.rs"
        || name.ends_with("_tests.rs")
        || path.components().any(|c| c.as_os_str() == "tests")
        || modules.iter().any(|module| path.starts_with(tidy(module)))
}

/// `path` with its `.` and `..` worked out, so two spellings compare equal.
fn tidy(path: &Path) -> PathBuf {
    let mut tidy = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir if tidy.file_name().is_some() => {
                tidy.pop();
            }
            other => tidy.push(other),
        }
    }
    tidy
}

/// The files and folders of the modules the file `path` declares under
/// `#[cfg(test)]`: `name.rs` and `name/` where its modules live, or the
/// file a `#[path]` names.
pub(crate) fn test_modules(path: &Path, text: &str) -> Vec<PathBuf> {
    let dir = path.parent().unwrap_or_else(|| Path::new(""));
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    let children = if matches!(name, "lib.rs" | "main.rs" | "mod.rs") {
        dir.to_path_buf()
    } else {
        dir.join(path.file_stem().unwrap_or_default())
    };
    let mut modules = Vec::new();
    let (mut testing, mut at) = (false, None::<String>);
    for line in text.lines() {
        let mut rest = line.trim();
        // The attributes before an item, on its line or the lines above.
        while rest.starts_with("#[") {
            let end = rest.find(']').map_or(rest.len(), |end| end + 1);
            let attribute = &rest[..end];
            testing |=
                attribute.starts_with("#[cfg(test)") || attribute.starts_with("#[cfg(all(test");
            if let Some(file) = attribute.strip_prefix("#[path = \"") {
                at = file.split('"').next().map(str::to_string);
            }
            rest = rest[end..].trim_start();
        }
        if rest.is_empty() || rest.starts_with("//") {
            continue;
        }
        let item = rest
            .strip_prefix("pub(crate) ")
            .or_else(|| rest.strip_prefix("pub "))
            .unwrap_or(rest);
        if let (true, Some(module)) = (
            testing,
            item.strip_prefix("mod ").and_then(|m| m.strip_suffix(';')),
        ) {
            if let Some(file) = at.take() {
                modules.push(dir.join(file));
            } else {
                modules.push(children.join(format!("{module}.rs")));
                modules.push(children.join(module));
            }
        }
        (testing, at) = (false, None);
    }
    modules
}

/// The lines of `text` that are test code, numbered from 1: all of a test
/// file (`is_test_file`), or what follows another file's first
/// `#[cfg(test)]`.
pub(crate) fn test_lines<'a>(
    path: &Path,
    text: &'a str,
    modules: &[PathBuf],
) -> Vec<(usize, &'a str)> {
    let mut testing = is_test_file(path, modules);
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
/// folder. A folder or an entry it can't read fails the guard: a file
/// left unread would pass it.
pub(crate) fn rust_files(dir: &Path, files: &mut Vec<PathBuf>) {
    let entries = fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    for entry in entries {
        let entry = entry.unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        let kind = entry
            .file_type()
            .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        if kind.is_dir() {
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
        let dir = root.join(dir);
        // A root this checkout lacks holds nothing to read.
        if dir.exists() {
            rust_files(&dir, &mut files);
        }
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
    let texts: Vec<(&PathBuf, String)> = files
        .iter()
        .map(|file| {
            let bytes = fs::read(file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
            (file, String::from_utf8_lossy(&bytes).into_owned())
        })
        .collect();
    let modules: Vec<PathBuf> = texts
        .iter()
        .flat_map(|(file, text)| test_modules(file, text))
        .collect();
    let mut found = Vec::new();
    for (file, text) in &texts {
        let name = file.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if LEFT_OUT.contains(&name) {
            continue;
        }
        let shown = file.strip_prefix(&root).unwrap_or(file).display();
        for (number, why) in unsafe_writes(&test_lines(file, text, &modules)) {
            found.push(format!("{shown}:{number}: {why}"));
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
fn a_call_spread_over_lines_is_found_once_on_its_first_line() {
    let text = "fn copies() {\n    fs::copy(\n        env!(\"CARGO_BIN_EXE_shuyi\"),\n        &exe,\n    )\n    .unwrap();\n\
        let p = Permissions::from_mode(\n        0o755,\n    );\n    set(Permissions::from_mode(0o750));\n\
        let quiet = Permissions::from_mode(\n        0o644,\n    );\n}\n";
    let lines: Vec<(usize, &str)> = text.lines().enumerate().map(|(i, l)| (i + 1, l)).collect();
    assert_eq!(
        unsafe_writes(&lines),
        [
            (2, "copies a program in this process"),
            (7, "sets an execute bit in this process"),
            (10, "sets an execute bit in this process"),
        ]
    );
}

#[test]
fn test_code_is_a_test_file_or_what_follows_cfg_test() {
    let text = "fn run() { from_mode(0o755) }\n#[cfg(test)]\nmod tests {\n    x\n}\n";
    let lines = test_lines(Path::new("crates/a/src/lib.rs"), text, &[]);
    assert_eq!(lines.first(), Some(&(2, "#[cfg(test)]")));
    assert_eq!(lines.len(), 4);
    let modules = [
        PathBuf::from("crates/a/src/check.rs"),
        PathBuf::from("crates/a/src/check"),
    ];
    for path in [
        "crates/a/src/b/tests.rs",
        "crates/a/src/git_tests.rs",
        "crates/a/tests/it/main.rs",
        "crates/a/src/check.rs",
        "crates/a/src/./check/fixture.rs",
    ] {
        assert_eq!(
            test_lines(Path::new(path), text, &modules).len(),
            5,
            "{path}"
        );
    }
    assert_eq!(
        test_lines(Path::new("crates/a/src/checks.rs"), text, &modules).len(),
        4
    );
}

#[test]
fn a_module_declared_under_cfg_test_is_test_code_wherever_its_file_is() {
    let main = "mod build;\n#[cfg(test)]\nmod rerun;\n// A comment.\n#[cfg(test)] pub(crate) mod fake;\n\
        #[cfg(test)]\n#[path = \"../../b/src/helper.rs\"]\nmod helper;\n#[cfg(test)]\nmod tests {\n}\n";
    let found = test_modules(Path::new("crates/x/src/main.rs"), main);
    let expected: Vec<PathBuf> = [
        "crates/x/src/rerun.rs",
        "crates/x/src/rerun",
        "crates/x/src/fake.rs",
        "crates/x/src/fake",
        "crates/x/src/../../b/src/helper.rs",
    ]
    .iter()
    .map(PathBuf::from)
    .collect();
    assert_eq!(found, expected);
    // A module of a file that isn't `mod.rs` lives in a folder of its name.
    let ids = "pub fn next() {}\n#[cfg(test)]\npub(crate) mod git_tests;\n";
    let found = test_modules(Path::new("crates/x/src/ids.rs"), ids);
    assert_eq!(found[0], PathBuf::from("crates/x/src/ids/git_tests.rs"));
    // The writer of #874 (ticket 3927), in such a module, is found.
    let rerun =
        "fn decide() {\n    fs::set_permissions(&gh, Permissions::from_mode(0o700)).unwrap();\n}\n";
    let path = Path::new("crates/x/src/rerun.rs");
    let modules = test_modules(Path::new("crates/x/src/main.rs"), main);
    let lines = test_lines(path, rerun, &modules);
    assert!(lines.iter().any(|(_, line)| unsafe_write(line).is_some()));
    assert_eq!(test_lines(path, rerun, &[]), []);
}
