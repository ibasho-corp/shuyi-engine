//! The post-checkout hook's seed (ticket 3982), over a scratch repository
//! whose hooks are the repository's own `scripts/git-hooks`, with a fake
//! donor program in its main checkout's `target/debug/xtask.exe`: a
//! `git worktree add` runs it with `--into` the new worktree and records
//! the outcome in `target/.shuyi-seed`; a missing or failing donor still
//! leaves the worktree, and says why; a branch switch runs nothing. Off
//! Windows the hook seeds nothing.

// A program a test writes and runs (ticket 3931).
#[path = "../../cli/src/test_exe.rs"]
mod test_exe;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// A scratch folder holding the main checkout, `main`, and its worktrees;
/// removed when dropped.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("shuyi-post-checkout-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("main")).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
        let scratch = Self(dir);
        let main = scratch.main();
        git(&main, &["init", "-q", "--initial-branch=main"]);
        // `crates/xtask/../../scripts/git-hooks`, not `canonicalize`d: git
        // can't spawn a hook under a `\\?\` path.
        let hooks = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(2)
            .unwrap_or_else(|| panic!("no repository root"))
            .join("scripts")
            .join("git-hooks");
        let hooks = hooks.to_string_lossy();
        git(&main, &["config", "core.hooksPath", &hooks]);
        git(&main, &["commit", "-q", "--allow-empty", "-m", "a"]);
        scratch
    }

    fn main(&self) -> PathBuf {
        self.0.join("main")
    }

    /// `git worktree add`s `name` on a new branch of that name: its folder.
    fn add(&self, name: &str) -> PathBuf {
        git(
            &self.main(),
            &["worktree", "add", "-q", "-b", name, &format!("../{name}")],
        );
        self.0.join(name)
    }

    /// Writes the donor program: a shell script, which Git's `sh` runs
    /// whatever its name.
    fn donor(&self, script: &str) {
        let debug = self.main().join("target").join("debug");
        fs::create_dir_all(&debug).unwrap_or_else(|e| panic!("{}: {e}", debug.display()));
        let program = debug.join("xtask.exe");
        test_exe::write_executable(&program, script.as_bytes(), 0o755);
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Runs git in `dir`, asserting it succeeds: a hook that failed would fail
/// the checkout.
fn git(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap_or_else(|e| panic!("git doesn't run: {e}"));
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// The worktree's seed record, if the hook wrote one.
fn record(worktree: &Path) -> Option<String> {
    fs::read_to_string(worktree.join("target/.shuyi-seed")).ok()
}

#[cfg(windows)]
#[test]
fn a_new_worktree_is_seeded_from_the_main_checkouts_program() {
    let scratch = Scratch::new("seeded");
    // It records its arguments, relative to where it runs: the main
    // checkout.
    scratch.donor("#!/bin/sh\nprintf '%s\\n' \"$*\" > target/seed-args\n");
    let worktree = scratch.add("one");
    assert_eq!(record(&worktree).as_deref(), Some("seeded\n"));
    let args = fs::read_to_string(scratch.main().join("target/seed-args")).unwrap();
    let into = args
        .trim_end()
        .strip_prefix("seed-target --keep-lock --into ")
        .unwrap_or_else(|| panic!("{args}"));
    assert_eq!(
        fs::canonicalize(into).unwrap(),
        fs::canonicalize(&worktree).unwrap()
    );

    // A branch switch, in the worktree and in the main checkout, runs no
    // seed.
    fs::remove_file(scratch.main().join("target/seed-args")).unwrap();
    fs::remove_file(worktree.join("target/.shuyi-seed")).unwrap();
    git(&worktree, &["switch", "-q", "-c", "other"]);
    git(&scratch.main(), &["switch", "-q", "-c", "elsewhere"]);
    assert!(!scratch.main().join("target/seed-args").exists());
    assert_eq!(record(&worktree), None);
    assert_eq!(record(&scratch.main()), None);
}

// It reads `shuyi-cli`'s seed error, the full build's alone (ticket 3963).
#[cfg(all(windows, feature = "engine"))]
#[test]
fn a_seed_that_fails_or_has_no_program_leaves_the_worktree_and_says_why() {
    let scratch = Scratch::new("refused");

    let worktree = scratch.add("missing");
    assert!(worktree.join(".git").exists());
    assert_eq!(
        record(&worktree).as_deref(),
        Some("not seeded: no donor program\n")
    );

    // The first `error: ` line, as `report` prints it; the count line
    // after says nothing of why.
    let nothing = shuyi_cli::worktrees::seed::Error::NothingToSeed.to_string();
    scratch.donor(&format!(
        "#!/bin/sh\necho 'warning: a warning' >&2\necho \"error: {nothing}\" >&2\n\
         echo 'error: a second' >&2\necho 'seed-target: 2 error(s)' >&2\nexit 1\n"
    ));
    let worktree = scratch.add("empty");
    assert!(worktree.join(".git").exists());
    assert_eq!(
        record(&worktree).as_deref(),
        Some(format!("not seeded: {nothing}\n").as_str())
    );
    assert!(nothing.starts_with("nothing to seed: "), "{nothing}");

    // No `error: ` line: the exit code. An older program's refusal of
    // `--keep-lock` is such a failure.
    scratch.donor("#!/bin/sh\necho 'seed-target: unknown flag (--keep-lock)' >&2\nexit 2\n");
    let worktree = scratch.add("older");
    assert_eq!(record(&worktree).as_deref(), Some("not seeded: exited 2\n"));
}

#[cfg(not(windows))]
#[test]
fn off_windows_the_hook_seeds_nothing() {
    let scratch = Scratch::new("elsewhere");
    scratch.donor("#!/bin/sh\ntouch target/seed-ran\n");
    let worktree = scratch.add("one");
    assert_eq!(record(&worktree), None);
    assert!(!scratch.main().join("target/seed-ran").exists());
}
