//! Guard: a new read of a storage joins the model of `failed_reads.rs` (or
//! the crash marker's, in `shuyi-platform`) or says here why a failed one
//! loses nothing. It reads the two crates' sources, so it needs `std`.
#![cfg(feature = "std")]

use std::path::Path;

use crate::prelude::*;

/// Why a read may stand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Why {
    /// A model fails its read and plays on.
    Model,
    /// What a failed read does instead.
    Because(&'static str),
}
use Why::{Because, Model};

const FORWARDS: Why = Because("forwards the call, error and all");
const NO_STORAGE: Why = Because("reads no storage: a type of its own, whose read is listed");
const A_TEST: Why = Because("the suite every storage must pass, for tests");
const ANOTHER: Why = Because("the level select's progress, which ticket 2878 changes");
const EXPORT: Why = Because("an export: an error stops it, and it writes nothing");
const IMPORT: Why = Because("an import or its undo: an error stops it before it writes more");
const MOVE: Why = Because("the move from before profiles: a failed one is tried again");

/// Every read: its file, what it is given (without spaces), how many
/// there are, and why it may stand.
const READS: &[(&str, &str, usize, Why)] = &[
    ("ui/src/ctx.rs", "SETTINGS_KEY", 1, Model),
    ("ui/src/ctx.rs", "KEYBINDINGS_KEY", 1, Model),
    ("ui/src/ctx.rs", "DEBUG_VIEW_KEY", 1, Model),
    ("ui/src/profiles.rs", "PROFILES_KEY", 1, Model),
    ("ui/src/tips.rs", "TIPS_SEEN_KEY", 1, Model),
    ("ui/src/storage/kept.rs", "&self.key", 2, Model),
    ("platform/src/crash.rs", "OFFERED_KEY", 1, Model),
    (
        "ui/src/ctx.rs",
        "key",
        1,
        Because("the layout saved: the player is asked again, and nothing is written"),
    ),
    ("ui/src/profiles.rs", "key", 1, MOVE),
    ("ui/src/profiles.rs", "&id.key(key)", 1, MOVE),
    (
        "ui/src/profiles.rs",
        "&full_key(self.profile,key)?",
        4,
        FORWARDS,
    ),
    ("ui/src/storage/faulty.rs", "key", 2, FORWARDS),
    (
        "ui/src/saves.rs",
        "&self.header_key(slot)",
        2,
        Because("a slot's header: the save beside it is a KeptSave, in the model"),
    ),
    (
        "ui/src/saves.rs",
        "&key",
        1,
        Because("compares a save just read with its header, and writes nothing"),
    ),
    ("ui/src/saves.rs", "self.storage", 2, NO_STORAGE),
    ("ui/src/storage/kept.rs", "storage", 1, NO_STORAGE),
    ("ui/src/screens/save_slots.rs", "slot", 2, NO_STORAGE),
    (
        "ui/src/screens/save_slots.rs",
        "ctx,slot,false",
        1,
        NO_STORAGE,
    ),
    (
        "ui/src/screens/save_slots.rs",
        "ctx,slot,true",
        1,
        NO_STORAGE,
    ),
    (
        "ui/src/tick.rs",
        "input.presses(),input.released(),input.held()",
        1,
        NO_STORAGE,
    ),
    ("ui/src/screens/levels.rs", "key", 1, ANOTHER),
    ("ui/src/storage/bundle.rs", "&key", 1, EXPORT),
    ("ui/src/storage/bundle.rs", "&entry.key", 1, IMPORT),
    ("ui/src/storage/bundle.rs", "JOURNAL_KEY", 1, IMPORT),
    ("ui/src/storage/bundle.rs", "backup", 1, IMPORT),
    ("ui/src/storage/key_files.rs", "&bak_name(key)", 1, FORWARDS),
    ("ui/src/storage/key_files.rs", "&name", 1, FORWARDS),
    (
        "ui/src/storage/key_files.rs",
        "&dest",
        1,
        Because("the copy before a write: an error stops the write"),
    ),
    ("ui/src/storage.rs", "\"missing\"", 1, A_TEST),
    ("ui/src/storage.rs", "\"save-slot-1\"", 3, A_TEST),
    ("ui/src/storage.rs", "bad", 1, A_TEST),
    (
        "platform/src/crash.rs",
        "&key",
        1,
        Because("a report's text: one that doesn't read isn't offered, and stays"),
    ),
    (
        "platform/src/session.rs",
        "&key",
        1,
        Because("a session's copy of the store, which says it isn't complete"),
    ),
];

/// The calls that read a storage.
const CALLS: [&str; 4] = [
    ".read(",
    ".read_previous(",
    "Storage::read(",
    "Storage::read_previous(",
];

/// The line and the arguments of each read in `source` given any, its
/// comments and the test module at its end left out, however its lines
/// are broken.
fn reads(source: &str) -> Vec<(usize, String)> {
    let mut squashed = String::new();
    // The line each byte of `squashed` is from.
    let mut lines = Vec::new();
    let mut before = "";
    for (n, line) in (1..).zip(source.lines().map(str::trim)) {
        if before == "#[cfg(test)]" && line.contains("mod ") && line.ends_with('{') {
            break;
        }
        before = line;
        if !line.starts_with("//") {
            squashed.extend(line.split_whitespace());
            lines.resize(squashed.len(), n);
        }
    }
    let mut found = Vec::new();
    for call in CALLS {
        for (at, _) in squashed.match_indices(call) {
            let start = at + call.len();
            let mut depth = 1;
            let end = squashed[start..].find(|c| {
                match c {
                    '(' => depth += 1,
                    ')' => depth -= 1,
                    _ => {}
                }
                depth == 0
            });
            let args = &squashed[start..start + end.unwrap()];
            if !args.is_empty() {
                let args = args.trim_end_matches(',').to_owned();
                found.push((lines[start - 1], args));
            }
        }
    }
    found.sort();
    found
}

/// A read: its file from `crates/`, its line and its arguments.
type Read = (String, usize, String);

/// Each read under `dir`, outside the test files.
fn scan(dir: &Path, crates: &Path, found: &mut Vec<Read>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let stem = path.file_stem().unwrap().to_string_lossy();
        // `power_cut.rs` is a part of the suite every storage must pass.
        if stem.ends_with("tests") || stem == "power_cut" {
            continue;
        }
        if path.is_dir() {
            scan(&path, crates, found);
        } else if path.extension().is_some_and(|e| e == "rs") {
            let name = path.strip_prefix(crates).unwrap();
            let name = name.to_string_lossy().replace('\\', "/");
            let source = std::fs::read_to_string(&path).unwrap();
            let reads = reads(&source).into_iter();
            found.extend(reads.map(|(line, args)| (name.clone(), line, args)));
        }
    }
}

fn crates() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

#[test]
fn every_read_of_a_storage_is_in_a_model_or_has_a_reason() {
    let mut found = Vec::new();
    for dir in ["ui/src", "platform/src"] {
        scan(&crates().join(dir), crates(), &mut found);
    }
    let times = |file: &str, args: &str| {
        let same = found.iter().filter(|f| f.0 == file && f.2 == args);
        same.count()
    };
    let new: Vec<String> = found
        .iter()
        .filter(|(file, _, args)| {
            let listed = READS.iter().find(|r| r.0 == file && r.1 == args);
            listed.is_none_or(|r| r.2 < times(file, args))
        })
        .map(|(file, line, args)| format!("crates/{file}:{line} reads `{args}`"))
        .collect();
    assert!(
        new.is_empty(),
        "what does the game write after one of these reads fails? Add it to the model in \
         crates/ui/src/ctx/tests/failed_reads.rs, or say in READS why it loses nothing: {new:#?}"
    );
    let gone: Vec<_> = READS.iter().filter(|r| times(r.0, r.1) < r.2).collect();
    assert!(
        gone.is_empty(),
        "READS lists reads that are gone: {gone:#?}"
    );
}

#[test]
fn a_read_is_found_however_its_lines_are_broken() {
    let source = "//! s.read(DOC)\nlet offered = storage\n    .read(OFFERED_KEY)\n    .ok();\n\
                  let a = clock.read();\n// s.read(COMMENT)\n\
                  match self.storage.computer().read(DEBUG_VIEW_KEY) {\n\
                  s.read_previous(\n    &f(a, b),\n);\nStorage::read(s, K);\n\
                  #[cfg(test)]\nmod tests {\n s.read(TEST)";
    let found = reads(source);
    let found: Vec<(usize, &str)> = found.iter().map(|(n, a)| (*n, a.as_str())).collect();
    let expected = [
        (3, "OFFERED_KEY"),
        (7, "DEBUG_VIEW_KEY"),
        (8, "&f(a,b)"),
        (11, "s,K"),
    ];
    assert_eq!(found, expected);
}

#[test]
fn the_reads_of_the_marker_and_the_debug_view_are_found() {
    for (file, key) in [
        ("platform/src/crash.rs", "OFFERED_KEY"),
        ("ui/src/ctx.rs", "DEBUG_VIEW_KEY"),
    ] {
        let source = std::fs::read_to_string(crates().join(file)).unwrap();
        assert!(reads(&source).iter().any(|(_, args)| args == key), "{key}");
        assert!(READS.contains(&(file, key, 1, Model)), "{key}");
    }
}
