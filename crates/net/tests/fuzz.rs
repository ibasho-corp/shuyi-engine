//! The kept fuzz inputs of lockstep's messages, replayed on stable (ticket
//! 1140): every file of `tests/fuzz-regressions/` through
//! `fuzz::messages`, as the fuzz job runs them. An input the fuzz job found
//! a crash with is kept there once the crash is fixed (that folder's
//! `README.md`).

use std::path::Path;
use std::{fs, panic};

#[test]
#[cfg_attr(target_os = "wasi", ignore = "reads a folder and catches panics")]
fn fuzz_messages_takes_every_kept_input() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fuzz-regressions");
    let entries = fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    let mut files: Vec<_> = entries
        .map(|entry| entry.unwrap_or_else(|e| panic!("{e}")).path())
        .filter(|path| path.is_file() && path.file_name().is_some_and(|n| n != "README.md"))
        .collect();
    files.sort();
    assert!(!files.is_empty(), "no kept input in {}", dir.display());
    let failed: Vec<String> = files
        .iter()
        .filter(|path| {
            let bytes = fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            panic::catch_unwind(|| {
                shuyi_net::fuzz::messages(&bytes);
            })
            .is_err()
        })
        .map(|path| path.display().to_string())
        .collect();
    assert!(
        failed.is_empty(),
        "the messages driver panicked on {failed:?}"
    );
}
