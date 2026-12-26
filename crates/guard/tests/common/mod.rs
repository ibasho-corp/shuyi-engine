//! What the tests that run the repository's shell scripts share.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

/// The repository's root.
pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// `sh`: on Windows, Git's, beside `git`.
pub fn sh() -> PathBuf {
    if Command::new("sh").arg("-c").arg("exit 0").status().is_ok() {
        return PathBuf::from("sh");
    }
    let exec = Command::new("git")
        .arg("--exec-path")
        .output()
        .unwrap_or_else(|e| panic!("git doesn't run: {e}"));
    let exec = PathBuf::from(String::from_utf8_lossy(&exec.stdout).trim());
    // `<git>/mingw64/libexec/git-core`, and `<git>/bin/sh.exe`.
    let sh = exec
        .ancestors()
        .nth(3)
        .map_or_else(PathBuf::new, |git| git.join("bin").join("sh.exe"));
    assert!(sh.exists(), "no sh at {}", sh.display());
    sh
}

/// A new folder of the system's temporary folder, for one test.
pub fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("shuyi-guard-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    dir
}

/// What `command` gives when fed `input` on stdin.
pub fn run(command: &mut Command, input: &str) -> Output {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| panic!("{command:?} doesn't start: {e}"));
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(input.as_bytes())
            .unwrap_or_else(|e| panic!("its stdin: {e}"));
    }
    child
        .wait_with_output()
        .unwrap_or_else(|e| panic!("it doesn't end: {e}"))
}
