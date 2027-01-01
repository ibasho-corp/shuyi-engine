//! What the running server was built from, and whether a workspace's own
//! server could answer otherwise (ADR-0223).
//!
//! `.mcp.json` starts the server with `cargo run`, which builds it from
//! its checkout's files as they are when it starts. So at start the server
//! records its [`Origin`]: the commit its checkout's [`INPUTS`] were at,
//! or nothing when they differed from it then (built dirty), when `cargo
//! run` didn't start it (a program started directly may be older than its
//! checkout), or when git can't say. A worktree whose inputs are that
//! commit's, none untracked, would build the same server: its own starts at
//! the first call that needs it, not at the roots' answer
//! ([`super::Forwarding::differs`]).

use std::fs;
use std::path::Path;
use std::process::{Command, Output, Stdio};

/// What a `shuyi` server's build reads, and what starting it runs, from
/// the top of its checkout: a worktree that differs from the server's
/// build on none of them lists the same tools and serves the same docs.
pub const INPUTS: [&str; 19] = [
    "Cargo.toml",
    "Cargo.lock",
    "crates",
    // What `crates/cli/build.rs` embeds, and the examples it walks to
    // write the `examples` table.
    "templates/shuyi-default",
    "skills",
    "site/content/learn",
    "docs/guides",
    "site/snippets",
    "site/tutorial",
    "examples",
    // What the crates' `include_str!` and `include_bytes!` read.
    "docs/modules.ron",
    "site/data/how-do-i.toml",
    "site/data/engine-terms.toml",
    "LICENSE-MIT",
    "LICENSE-APACHE",
    // What starting it reads: its words, cargo's settings, its compiler,
    // and every project's file, whose `command` starts a project's server
    // in place of `.mcp.json`'s (`super::words`).
    ".mcp.json",
    ".cargo/config.toml",
    "rust-toolchain.toml",
    ":(glob)**/shuyi.ron",
];

/// The folders of what builds and a game's tools write, under each input
/// whose table `build.rs` writes without them (`**/target/**`,
/// `**/dist/**`, `**/.sentry-native/**`): an untracked path in one is none
/// of the inputs. Under any other input, such as `skills`, whose table
/// embeds every file, it is one.
const BUILD_OUTPUT: [(&str, &[&str]); 3] = [
    ("examples/", &["target", "dist", ".sentry-native"]),
    ("site/tutorial/", &["target", "dist", ".sentry-native"]),
    ("site/snippets/", &["target"]),
];

/// Whether the untracked path `path` (from the checkout's top) is a
/// build's output that no table embeds ([`BUILD_OUTPUT`]).
fn built(path: &str) -> bool {
    BUILD_OUTPUT.iter().any(|(under, folders)| {
        path.strip_prefix(under)
            .is_some_and(|rest| rest.split('/').any(|folder| folders.contains(&folder)))
    })
}

/// What a server was built from.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Origin {
    /// The commit its checkout's inputs were at when it started: none if
    /// they differed from it (built dirty), `cargo run` didn't start it,
    /// or git couldn't say.
    commit: Option<String>,
}

impl Origin {
    /// This program's: the checkout cargo built it in, when `cargo run`
    /// started it, which built it from that checkout just before. Cargo
    /// tells the program it runs the package's folder; one started
    /// otherwise (installed, or a build run directly) may be older than its
    /// checkout, and has no origin.
    pub fn of_this_program() -> Self {
        let run_in = std::env::var_os("CARGO_MANIFEST_DIR");
        Self::of_program(Path::new(env!("CARGO_MANIFEST_DIR")), run_in.as_deref())
    }

    /// The origin of a program built from the package at `built_in`, whose
    /// `CARGO_MANIFEST_DIR` at run time is `run_in`: its checkout's if
    /// `cargo run` of that package started it, else none.
    fn of_program(built_in: &Path, run_in: Option<&std::ffi::OsStr>) -> Self {
        if !run_in.is_some_and(|run_in| same_folder(Path::new(run_in), built_in)) {
            return Self::default();
        }
        Self::of(&built_in.join("../.."))
    }

    /// The origin of a server built now in `checkout`: its `HEAD`, if the
    /// inputs there are `HEAD`'s and none is untracked. None if they
    /// aren't, or `checkout` isn't the top of a git checkout (an installed
    /// program's sources, in a folder no repository's or in one of a
    /// repository above them).
    pub fn of(checkout: &Path) -> Self {
        let top = said(checkout, &["rev-parse", "--show-toplevel"]);
        if !top.is_some_and(|top| same_folder(Path::new(&top), checkout)) {
            return Self::default();
        }
        let commit = said(checkout, &["rev-parse", "--verify", "HEAD"])
            .filter(|_| unchanged(checkout, "HEAD"));
        Self { commit }
    }

    /// The commit it was built from, if it was built clean from one.
    pub fn commit(&self) -> Option<&str> {
        self.commit.as_deref()
    }

    /// Whether the server the workspace at `worktree` builds could differ
    /// from this one: its inputs differ from the commit this one was built
    /// from, tracked or untracked, or this one was built dirty, or git
    /// can't say.
    pub fn differs(&self, worktree: &Path) -> bool {
        self.commit
            .as_deref()
            .is_none_or(|commit| !unchanged(worktree, commit))
    }
}

/// Whether the inputs in the working tree at `dir` are `commit`'s, with
/// none untracked: false if git can't say. An ignored file is one too, as
/// the embedder reads what git ignores, but a build's output isn't
/// ([`BUILD_OUTPUT`]).
fn unchanged(dir: &Path, commit: &str) -> bool {
    let diff = [
        &["diff", "--quiet", "--no-ext-diff", commit, "--"][..],
        &INPUTS,
    ]
    .concat();
    let untracked = [&["ls-files", "--others", "--directory", "--"][..], &INPUTS].concat();
    git(dir, &diff).is_some_and(|output| output.status.success())
        && said(dir, &untracked).is_some_and(|listed| listed.lines().all(built))
}

/// What `git <args>` in `dir` printed, trimmed, if it succeeded.
fn said(dir: &Path, args: &[&str]) -> Option<String> {
    let output = git(dir, args).filter(|output| output.status.success())?;
    Some(String::from_utf8(output.stdout).ok()?.trim().to_owned())
}

/// `git <args>` run in `dir`, on the repository there whatever the
/// environment names: none if it didn't run.
fn git(dir: &Path, args: &[&str]) -> Option<Output> {
    Command::new("git")
        .args(args)
        .current_dir(dir)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()
}

/// Whether `a` and `b` name one folder.
fn same_folder(a: &Path, b: &Path) -> bool {
    let canonical = |path: &Path| fs::canonicalize(path).ok().map(super::plain);
    canonical(a).is_some_and(|a| Some(a) == canonical(b))
}

#[cfg(test)]
mod tests;
