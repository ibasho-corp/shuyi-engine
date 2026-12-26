//! The kept fuzz inputs, replayed on stable (ticket 2020): every file of
//! `tests/fuzz-regressions/formats/` through `fuzz::formats`, and of
//! `tests/fuzz-regressions/pack/` through `fuzz::pack`, as the fuzz job
//! runs them. An input the fuzz job found a crash with is kept there once
//! the crash is fixed (that folder's `README.md`).

use std::path::Path;
use std::{fs, panic};

/// Every file of `fuzz-regressions/<target>/` but a README, by name, in
/// name order.
fn kept(target: &str) -> Vec<(String, Vec<u8>)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fuzz-regressions")
        .join(target);
    let entries = fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    let mut files: Vec<(String, Vec<u8>)> = entries
        .map(|entry| {
            let path = entry.unwrap_or_else(|e| panic!("{e}")).path();
            let name = path
                .file_name()
                .map_or_default(|n| n.to_string_lossy().into_owned());
            (name, path)
        })
        .filter(|(name, path)| name != "README.md" && path.is_file())
        .map(|(name, path)| {
            let bytes = fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            (name, bytes)
        })
        .collect();
    files.sort();
    files
}

/// Runs every kept input of `target` through `driver`, and fails naming
/// each one it panicked on.
fn replay<T>(target: &str, driver: fn(&[u8]) -> T) {
    let files = kept(target);
    assert!(!files.is_empty(), "no kept input in {target}/");
    let failed: Vec<&str> = files
        .iter()
        .filter(|(_, bytes)| panic::catch_unwind(|| driver(bytes)).is_err())
        .map(|(name, _)| name.as_str())
        .collect();
    assert!(
        failed.is_empty(),
        "the {target} driver panicked on {failed:?}"
    );
}

#[test]
fn fuzz_formats_takes_every_kept_input() {
    replay("formats", shuyi_assets::fuzz::formats);
}

#[test]
fn fuzz_pack_takes_every_kept_input() {
    replay("pack", shuyi_assets::fuzz::pack);
}
