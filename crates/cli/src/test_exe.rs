//! A program a test writes and then runs, written so that it can run
//! (ticket 3931).
//!
//! Linux refuses to start a file that any process holds open for writing
//! (`ETXTBSY`, "Text file busy"). A test that wrote its program with
//! `fs::write` held it open for a moment, and a program another test
//! thread spawned in that moment took a copy of every open file at its
//! `fork`, that one included, until its own `exec`: run before then, the
//! program failed to start. A rename doesn't help, as the copy holds the
//! file whatever its name. So the file is written by a child process,
//! and this process never opens it for writing.
//!
//! `shuyi-cli`'s tests reach it as `crate::test_exe`; its integration
//! tests and `xtask`'s include this file with `#[path]`, so it declares
//! no module of its own. `test_exe_guard` fails a test that makes a file
//! executable any other way.

use std::path::Path;

/// Writes `bytes` at `path` with the permissions `mode` (on Unix), from a
/// child process: once it returns, no process holds the file open for
/// writing, and `path` can be run. A copy of a program is
/// `write_executable(to, &fs::read(from)?, 0o755)`.
pub fn write_executable(path: &Path, bytes: &[u8], mode: u32) {
    #[cfg(unix)]
    {
        use std::io::Write as _;
        use std::process::{Command, Stdio};

        let mut child = Command::new("sh")
            .args(["-c", r#"cat > "$1" && chmod "$2" "$1""#, "sh"])
            .arg(path)
            .arg(format!("{mode:o}"))
            .stdin(Stdio::piped())
            .spawn()
            .unwrap_or_else(|e| panic!("sh, to write {}: {e}", path.display()));
        let Some(mut input) = child.stdin.take() else {
            panic!("sh, to write {}: no standard input", path.display());
        };
        let written = input.write_all(bytes);
        // Dropping the pipe ends `cat`'s input.
        drop(input);
        let status = child
            .wait()
            .unwrap_or_else(|e| panic!("sh, to write {}: {e}", path.display()));
        written.unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert!(status.success(), "{}: sh {status}", path.display());
    }
    #[cfg(not(unix))]
    {
        let _ = mode;
        std::fs::write(path, bytes).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    }
}
