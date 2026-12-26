//! `cargo xtask lint-copy` (ticket 3261): a member that copies the
//! workspace's lints instead of inheriting them keeps the copy equal.
//!
//! Cargo can't override one inherited lint, so a crate that needs one
//! level of its own (`unsafe_code = "deny"` where the workspace forbids
//! it) writes every `[lints.*]` table out. For every member of the root's
//! `members` whose `[lints]` is not `workspace = true`, each tool's table
//! must hold exactly `[workspace.lints]`'s entries at the same values,
//! apart from the entries [`ALLOWED`] names for that crate, which it must
//! still set. A member with no `[lints]` at all is not this check's.

use std::fs;
use std::path::Path;

use toml::{Table, Value};

use crate::links::display_path;

/// The entries a crate may set apart from the workspace: its package
/// name, the tool (`rust`, `clippy`) and the lint.
pub const ALLOWED: &[(&str, &str, &str)] = &[
    ("shuyi-alloc-count", "rust", "unsafe_code"),
    ("shuyi-app", "rust", "unsafe_code"),
    ("shuyi-playdate", "rust", "unsafe_code"),
    ("shuyi-sound-out", "clippy", "undocumented_unsafe_blocks"),
    ("shuyi-sound-out", "rust", "unsafe_code"),
];

const MANIFEST: &str = "Cargo.toml";

/// Checks every member under `repo_root` and returns each difference
/// (empty means every copy agrees).
pub fn run(repo_root: &Path) -> Vec<String> {
    let mut errors = Vec::new();
    let Some(root) = parse(repo_root, &repo_root.join(MANIFEST), &mut errors) else {
        return errors;
    };
    let Some(workspace) = root
        .get("workspace")
        .and_then(|w| w.get("lints"))
        .and_then(Value::as_table)
    else {
        errors.push(format!("{MANIFEST}: no `[workspace.lints]`"));
        return errors;
    };
    for file in members(repo_root, &root, &mut errors) {
        let Some(manifest) = parse(repo_root, &file, &mut errors) else {
            continue;
        };
        let name = display_path(repo_root, &file);
        errors.extend(check(&name, workspace, &manifest, ALLOWED));
    }
    errors
}

/// The differences of one member's `manifest` (shown as `name`) from the
/// `workspace` lints, `allowed` aside.
pub fn check(
    name: &str,
    workspace: &Table,
    manifest: &Table,
    allowed: &[(&str, &str, &str)],
) -> Vec<String> {
    let Some(lints) = manifest.get("lints").and_then(Value::as_table) else {
        return Vec::new();
    };
    if lints.get("workspace").and_then(Value::as_bool) == Some(true) {
        return Vec::new();
    }
    let package = manifest
        .get("package")
        .and_then(|p| p.get("name"))
        .and_then(Value::as_str)
        .unwrap_or_default();
    let is_allowed = |tool: &str, lint: &str| {
        allowed
            .iter()
            .any(|&(p, t, l)| p == package && t == tool && l == lint)
    };
    let empty = Table::new();
    let mut errors = Vec::new();
    let mut tools: Vec<&String> = workspace.keys().chain(lints.keys()).collect();
    tools.sort();
    tools.dedup();
    for tool in tools {
        let theirs = workspace
            .get(tool)
            .and_then(Value::as_table)
            .unwrap_or(&empty);
        let Some(ours) = lints.get(tool).and_then(Value::as_table) else {
            errors.push(format!(
                "{name}: `[lints.{tool}]` is missing, or not a table; it copies `[workspace.lints.{tool}]`"
            ));
            continue;
        };
        let mut entries: Vec<&String> = theirs.keys().chain(ours.keys()).collect();
        entries.sort();
        entries.dedup();
        for lint in entries {
            match (theirs.get(lint), ours.get(lint)) {
                (_, None) => errors.push(format!(
                    "{name}: `[lints.{tool}]` lacks `{lint}`, which `[workspace.lints.{tool}]` sets"
                )),
                (_, Some(_)) if is_allowed(tool, lint) => {}
                (None, Some(_)) => errors.push(format!(
                    "{name}: `[lints.{tool}]` sets `{lint}`, which `[workspace.lints.{tool}]` doesn't, and lint-copy's allowlist doesn't name it"
                )),
                (Some(want), Some(got)) if want != got => errors.push(format!(
                    "{name}: `[lints.{tool}]` sets `{lint} = {}`, the workspace `{lint} = {}`, and lint-copy's allowlist doesn't name it",
                    shown(got),
                    shown(want),
                )),
                _ => {}
            }
        }
    }
    errors
}

/// A lint's value as the error shows it: `"warn"`, or the fields of a
/// table.
fn shown(value: &Value) -> String {
    serde_json::to_string(value).unwrap_or_default()
}

/// The `Cargo.toml` of each of `root`'s `members`, sorted: a pattern
/// ending in `/*` is every folder under it that has one.
fn members(repo_root: &Path, root: &Table, errors: &mut Vec<String>) -> Vec<std::path::PathBuf> {
    let patterns = root
        .get("workspace")
        .and_then(|w| w.get("members"))
        .and_then(Value::as_array)
        .map_or_else(Vec::new, |m| {
            m.iter().filter_map(Value::as_str).collect::<Vec<_>>()
        });
    if patterns.is_empty() {
        errors.push(format!("{MANIFEST}: no `[workspace] members`"));
    }
    let mut files = Vec::new();
    for pattern in patterns {
        if let Some(dir) = pattern.strip_suffix("/*") {
            match fs::read_dir(repo_root.join(dir)) {
                Ok(entries) => files.extend(
                    entries
                        .filter_map(Result::ok)
                        .map(|entry| entry.path().join(MANIFEST))
                        .filter(|file| file.is_file()),
                ),
                Err(e) => errors.push(format!("{dir}: {e}")),
            }
        } else {
            files.push(repo_root.join(pattern).join(MANIFEST));
        }
    }
    files.sort();
    files
}

/// `file` parsed, or `None` with the error.
fn parse(repo_root: &Path, file: &Path, errors: &mut Vec<String>) -> Option<Table> {
    let name = display_path(repo_root, file);
    match fs::read_to_string(file).map_err(|e| e.to_string()) {
        Ok(text) => match toml::from_str(&text) {
            Ok(table) => Some(table),
            Err(e) => {
                errors.push(format!("{name}: {e}"));
                None
            }
        },
        Err(e) => {
            errors.push(format!("{name}: {e}"));
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WORKSPACE: &str = r#"
        [rust]
        unsafe_code = "forbid"
        missing_docs = "warn"

        [clippy]
        pedantic = { level = "warn", priority = -1 }
        todo = "warn"
    "#;

    const ALLOW: &[(&str, &str, &str)] = &[("demo", "rust", "unsafe_code")];

    fn errors(manifest: &str) -> Vec<String> {
        let workspace: Table = toml::from_str(WORKSPACE).unwrap();
        let manifest: Table = toml::from_str(manifest).unwrap();
        check("demo/Cargo.toml", &workspace, &manifest, ALLOW)
    }

    /// The copy, with its one allowed entry of its own.
    const COPY: &str = r#"
        [package]
        name = "demo"

        [lints.rust]
        unsafe_code = "deny"
        missing_docs = "warn"

        [lints.clippy]
        pedantic = { level = "warn", priority = -1 }
        todo = "warn"
    "#;

    #[test]
    fn a_crate_with_the_copy_passes() {
        assert_eq!(errors(COPY), Vec::<String>::new());
    }

    #[test]
    fn an_inheriting_crate_or_one_without_lints_passes() {
        let inherits = "[package]\nname = \"other\"\n[lints]\nworkspace = true\n";
        assert_eq!(errors(inherits), Vec::<String>::new());
        assert_eq!(
            errors("[package]\nname = \"other\"\n"),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_missing_entry_fails() {
        let got = errors(&COPY.replace("todo = \"warn\"", ""));
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(got[0].contains("lacks `todo`"), "{got:?}");
    }

    #[test]
    fn a_missing_table_fails() {
        let got = errors(&COPY[..COPY.find("[lints.clippy]").unwrap()]);
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(got[0].contains("`[lints.clippy]` is missing"), "{got:?}");
    }

    #[test]
    fn a_changed_level_fails() {
        let got = errors(&COPY.replace("missing_docs = \"warn\"", "missing_docs = \"allow\""));
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(got[0].contains("`missing_docs = \"allow\"`"), "{got:?}");
        let priority = COPY.replace("priority = -1", "priority = 0");
        assert_eq!(errors(&priority).len(), 1);
    }

    #[test]
    fn an_entry_the_allowlist_doesnt_name_fails() {
        let extra = COPY.replace("todo = \"warn\"", "todo = \"warn\"\ndbg_macro = \"warn\"");
        let got = errors(&extra);
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(got[0].contains("sets `dbg_macro`"), "{got:?}");
        // The allowed entry is the named crate's alone.
        let other = COPY.replace("name = \"demo\"", "name = \"other\"");
        let got = errors(&other);
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(got[0].contains("`unsafe_code = \"deny\"`"), "{got:?}");
    }

    #[test]
    fn an_allowed_entry_is_still_set() {
        let got = errors(&COPY.replace("unsafe_code = \"deny\"", ""));
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(got[0].contains("lacks `unsafe_code`"), "{got:?}");
    }

    #[test]
    fn the_repository_passes() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert_eq!(run(&root), Vec::<String>::new());
    }
}
