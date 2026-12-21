//! `scripts/sha256.sh`'s `check_sha256` (ticket 4243), which the scripts
//! that install CI's tools check a download with, run by the system's own
//! `bash` and checksum tool: the right digest passes, and a wrong one, or
//! a file that isn't there, fails.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The SHA-256 of `hello\n`.
const HELLO: &str = "5891b5b522d5df086d0ff0b110fbd9d21bb4fc7163af34d08286a2e846f6be03";

/// The repository's root.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap_or_else(|| panic!("no repository root"))
        .to_path_buf()
}

/// `bash`: on Windows Git's own (never WSL's), found beside git.
fn bash() -> PathBuf {
    if cfg!(windows) {
        let output = Command::new("git")
            .arg("--exec-path")
            .output()
            .unwrap_or_else(|e| panic!("git doesn't run: {e}"));
        let exec = String::from_utf8_lossy(&output.stdout).into_owned();
        // `<Git>/mingw64/libexec/git-core`.
        let bash = Path::new(exec.trim())
            .ancestors()
            .nth(3)
            .unwrap_or_else(|| panic!("git's exec path {exec} has no root"))
            .join("bin/bash.exe");
        assert!(bash.is_file(), "no {}", bash.display());
        return bash;
    }
    PathBuf::from("bash")
}

/// Whether `check_sha256 <file> <sha256>` passes, and what it wrote to
/// stderr. `text` is the file's, or `None` for no file.
fn check(name: &str, text: Option<&str>, sha256: &str) -> (bool, String) {
    let dir = std::env::temp_dir().join(format!("shuyi-sha256-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    if let Some(text) = text {
        fs::write(dir.join("download"), text).unwrap_or_else(|e| panic!("download: {e}"));
    }
    // As the scripts do: under `set -euo pipefail`, sourced by path.
    let output = Command::new(bash())
        .args([
            "-c",
            "set -euo pipefail; source scripts/sha256.sh; check_sha256 \"$1\" \"$2\"; echo passed >&2",
            "check",
        ])
        .arg(dir.join("download").to_string_lossy().replace('\\', "/"))
        .arg(sha256)
        .current_dir(root())
        .output()
        .unwrap_or_else(|e| panic!("bash doesn't run: {e}"));
    let _ = fs::remove_dir_all(&dir);
    (
        output.status.success(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

#[test]
fn the_right_digest_passes() {
    let (passed, stderr) = check("right", Some("hello\n"), HELLO);
    assert!(passed && stderr.contains("passed"), "{stderr}");
}

#[test]
fn a_wrong_digest_fails_naming_both() {
    let wrong = HELLO.replace('5', "6");
    let (passed, stderr) = check("wrong", Some("hello\n"), &wrong);
    assert!(!passed && !stderr.contains("passed"), "{stderr}");
    assert!(
        stderr.contains(&format!("has the SHA-256 {HELLO}, not {wrong}")),
        "{stderr}"
    );
    // A changed file under the right digest fails the same way.
    let (passed, stderr) = check("changed", Some("hello!\n"), HELLO);
    assert!(
        !passed && stderr.contains(&format!(", not {HELLO}")),
        "{stderr}"
    );
}

#[test]
fn a_file_that_isnt_there_fails() {
    let (passed, stderr) = check("missing", None, HELLO);
    assert!(!passed && !stderr.contains("passed"), "{stderr}");
}
