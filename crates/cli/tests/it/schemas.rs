//! The contract's JSON schemas (ADR-0022 §5, ADR-0150, ADR-0320): the files
//! checked in under `schemas/` are what the types generate, and the last
//! line of `schemas/versions.json` is [`VERSION`]'s. A change that breaks a
//! client raises the version by one and adds its line; any other adds none,
//! so two of them share no file but the schemas they both change. `cargo
//! xtask contract` tells which it is, and CI's `api` job holds it.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use shuyi_cli::contract::{VERSION, VersionLine, fingerprint, schemas};

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("schemas")
}

/// The schemas checked in, by file name.
fn checked_in() -> io::Result<BTreeMap<String, String>> {
    let mut files = BTreeMap::new();
    for entry in fs::read_dir(dir())? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name != "versions.json" {
            let text = fs::read_to_string(entry.path())?;
            files.insert(name, text.replace("\r\n", "\n"));
        }
    }
    Ok(files)
}

/// The schemas the types generate, by file name.
fn generated() -> BTreeMap<String, String> {
    schemas().into_iter().map(|f| (f.name, f.text)).collect()
}

/// The files that differ between what is checked in and what the types
/// generate, one missing on either side included.
fn stale(checked_in: &BTreeMap<String, String>, types: &BTreeMap<String, String>) -> Vec<String> {
    let mut names: Vec<&String> = checked_in.keys().chain(types.keys()).collect();
    names.sort();
    names.dedup();
    names
        .into_iter()
        .filter(|name| checked_in.get(*name) != types.get(*name))
        .cloned()
        .collect()
}

/// What is wrong with the `lines` of `versions.json` for a contract at
/// `version`. `current` is the schemas' fingerprint, which only the line a
/// raise must add names.
fn lines_error(lines: &[VersionLine], version: u32, current: &str) -> Option<String> {
    let Some(last) = lines.last() else {
        return Some("versions.json lists no version".to_owned());
    };
    if last.version != version {
        return Some(format!(
            "contract::VERSION is {version}, and the last line of schemas/versions.json is \
             version {}: a raise adds {{\"version\": {version}, \"fingerprint\": \"{current}\"}}, \
             and only a change that breaks a client raises it (`cargo xtask contract` lists \
             what breaks)",
            last.version
        ));
    }
    lines.windows(2).find_map(|pair| {
        let (before, after) = (&pair[0], &pair[1]);
        if after.version != before.version && after.version != before.version + 1 {
            return Some(format!(
                "versions.json's version {} follows {}: a raise is by one",
                after.version, before.version
            ));
        }
        (after.fingerprint == before.fingerprint).then(|| {
            format!(
                "versions.json's line after version {}'s repeats its fingerprint",
                before.version
            )
        })
    })
}

#[test]
fn the_checked_in_schemas_are_what_the_types_generate() {
    let stale = stale(&checked_in().unwrap(), &generated());
    assert!(
        stale.is_empty(),
        "under schemas/, not what the contract's types generate: {stale:?}. Regenerate them with \
         `cargo shuyi schema --out crates/cli/schemas` from the repository's root, and delete a \
         schema of no operation"
    );
}

#[test]
fn a_schema_changed_missing_or_of_no_operation_is_stale() {
    let types = generated();
    let mut files = types.clone();
    assert_eq!(stale(&files, &types), Vec::<String>::new());
    files
        .get_mut("run.output.json")
        .expect("run has an answer")
        .push(' ');
    files.remove("run.input.json");
    files.insert("gone.input.json".to_owned(), "{}".to_owned());
    assert_eq!(
        stale(&files, &types),
        ["gone.input.json", "run.input.json", "run.output.json"]
    );
}

#[test]
fn the_contracts_version_has_its_line() {
    let text = fs::read_to_string(dir().join("versions.json")).unwrap();
    let lines: Vec<VersionLine> = serde_json::from_str(&text).unwrap();
    let error = lines_error(&lines, VERSION, &fingerprint(&schemas()));
    assert_eq!(error, None);
}

#[test]
fn a_raise_needs_its_line_and_other_changes_need_none() {
    let line = |version: u32, fingerprint: &str| -> VersionLine {
        serde_json::from_value(serde_json::json!({
            "version": version,
            "fingerprint": fingerprint,
        }))
        .unwrap()
    };
    let kept = [line(61, "aa"), line(62, "bb"), line(62, "cc")];
    // The schemas changed since the last line, and the version didn't.
    assert_eq!(lines_error(&kept, 62, "dd"), None);

    let error = lines_error(&kept, 63, "dd").expect("a raise with no line fails");
    assert!(
        error.contains("{\"version\": 63, \"fingerprint\": \"dd\"}"),
        "{error}"
    );
    let raised = [line(62, "cc"), line(63, "dd")];
    assert_eq!(lines_error(&raised, 63, "dd"), None);
    assert!(lines_error(&raised, 62, "dd").is_some());

    let error = lines_error(&[line(61, "aa"), line(63, "bb")], 63, "bb").unwrap();
    assert!(error.contains("63 follows 61"), "{error}");
    let error = lines_error(&[line(62, "aa"), line(61, "bb")], 61, "bb").unwrap();
    assert!(error.contains("61 follows 62"), "{error}");
    let error = lines_error(&[line(62, "aa"), line(63, "aa")], 63, "aa").unwrap();
    assert!(error.contains("repeats"), "{error}");
    assert!(lines_error(&[], 62, "aa").is_some());
}
