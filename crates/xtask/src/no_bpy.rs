//! `cargo xtask check-bpy` (ticket 4007, ADR-0227 §5): no file of the
//! engine imports Blender's Python API, `bpy`. The Blender Foundation
//! holds that a script calling it is a work based on Blender, under the
//! GPL, and the engine ships nothing under a copyleft license (ADR-0002
//! §8). A game's Blender scripts are the game's own files; the engine runs
//! them (`shuyi blender run`) and its skill describes the API in prose and
//! single calls, never a program.
//!
//! It reads every file git tracks or would add (`git ls-files --cached
//! --others --exclude-standard`), as text, and fails each line that
//! imports it: `import bpy` (alone or in a list, `import os, bpy`),
//! `from bpy …`, `__import__("bpy")` and `importlib.import_module("bpy")`,
//! wherever on the line they start a statement (after a space, a `;` or
//! a quote, so a `python -c "import bpy"` in a script counts). Inside an
//! inline code span (between backticks on its line) it is prose naming
//! the line, and passes; a fenced block's line is a program's, and
//! fails. This file and its tests, which
//! hold the forms they find, are left out. `cargo xtask gates --fast`
//! runs it, so the pre-push hook and CI's `tickets` job both do.

use std::fs;
use std::path::Path;
use std::process::Command;

/// The files left out: this check and its tests.
const LEFT_OUT: &[&str] = &["crates/xtask/src/no_bpy.rs", "crates/xtask/src/no_bpy/"];

/// The calls that import a module by its name in a string.
const BY_NAME: &[&str] = &["__import__(", "import_module("];

/// Whether `word`, the start of a module's dotted name, is `bpy` or one of
/// its submodules.
fn is_bpy(word: &str) -> bool {
    let name: String = word
        .chars()
        .take_while(|&c| c.is_ascii_alphanumeric() || c == '_' || c == '.')
        .collect();
    name == "bpy" || name.starts_with("bpy.")
}

/// Whether the text before `at` in `line` lets a statement start there:
/// the line's start, a space, a `;`, a quote or a `(`.
fn starts_statement(line: &str, at: usize) -> bool {
    line[..at]
        .chars()
        .next_back()
        .is_none_or(|c| c.is_whitespace() || matches!(c, ';' | '"' | '\'' | '('))
}

/// Whether `at` in `line` is inside an inline code span: prose naming a
/// line, not the line.
fn in_code_span(line: &str, at: usize) -> bool {
    line[..at].matches('`').count() % 2 == 1
}

/// Whether `line` imports `bpy`.
pub fn imports_bpy(line: &str) -> bool {
    for (at, _) in line.match_indices("import ") {
        if !starts_statement(line, at) || in_code_span(line, at) {
            continue;
        }
        let names = &line[at + "import ".len()..];
        let names = names.split([';', '"', '\'']).next().unwrap_or_default();
        if names
            .split(',')
            .any(|name| is_bpy(name.trim_start().trim_start_matches('(')))
        {
            return true;
        }
    }
    for (at, _) in line.match_indices("from ") {
        let rest = &line[at + "from ".len()..];
        let module = rest.split_whitespace().next().unwrap_or_default();
        let then = rest.trim_start().get(module.len()..).unwrap_or_default();
        let named = is_bpy(module) && then.trim_start().starts_with("import");
        if named && starts_statement(line, at) && !in_code_span(line, at) {
            return true;
        }
    }
    BY_NAME.iter().any(|call| {
        line.match_indices(call).any(|(at, _)| {
            if in_code_span(line, at) {
                return false;
            }
            let argument = line[at + call.len()..].trim_start();
            let argument = argument.trim_start_matches(['"', '\'']);
            is_bpy(argument)
                && argument
                    .get(3..)
                    .is_some_and(|rest| rest.starts_with(['"', '\'', '.']))
        })
    })
}

/// Each line of `text`, from `file`, that imports `bpy`, as an error.
pub fn check(file: &str, text: &str) -> Vec<String> {
    (1..)
        .zip(text.lines())
        .filter(|(_, line)| imports_bpy(line))
        .map(|(at, line)| {
            format!(
                "{file}:{at}: imports Blender's API (`{}`): a script that calls it is GPL, and \
                 the engine ships none (ADR-0227). Describe the call in prose, or keep the \
                 script in the game",
                line.trim()
            )
        })
        .collect()
}

/// Whether `file`, from the root, is left out.
fn left_out(file: &str) -> bool {
    LEFT_OUT.iter().any(|out| {
        out.strip_suffix('/').map_or(file == *out, |folder| {
            file.starts_with(&format!("{folder}/"))
        })
    })
}

/// Runs the check over the files git tracks or would add under `root`;
/// empty means none imports `bpy`.
pub fn run(root: &Path) -> Vec<String> {
    let listed = Command::new("git")
        .args([
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ])
        .current_dir(root)
        .output();
    let listed = match listed {
        Ok(out) if out.status.success() => String::from_utf8_lossy(&out.stdout).into_owned(),
        Ok(out) => {
            return vec![format!(
                "git ls-files: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            )];
        }
        Err(e) => return vec![format!("git ls-files: {e}")],
    };
    let mut errors = Vec::new();
    for file in listed.split('\0').filter(|f| !f.is_empty() && !left_out(f)) {
        // A file deleted but not yet staged, or not text: nothing to read.
        let Ok(text) = fs::read_to_string(root.join(file)) else {
            continue;
        };
        errors.extend(check(file, &text));
    }
    errors
}

#[cfg(test)]
mod tests;
