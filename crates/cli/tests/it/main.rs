//! `shuyi` on projects: the binary itself on scratch projects, its MCP
//! server driven over stdio against Hello, Grid, its preview server
//! played over HTTP against Hello, Grid, the toy
//! game's tools (`frame-png`, `lang-status`) as its tool program runs
//! them, the contract's checked-in schemas, `docs/contract.md` and the
//! README against the contract, the skill pack against `check-skills`, and
//! the games of several perspectives (`perspectives`), and the render
//! card's sorted sprites as `frame-png` paints them (`draw_order`), the
//! player's message log as it paints it (`message_log`), and
//! the tool types a game builds, built as a game builds them
//! (`growing_types`), a new game given a language by a folder in its
//! files (`languages`), a game whose engine comes from a registry
//! (`registry`), and the questions `docs` answers (`discovery`).

mod binary;
mod blender;
mod builds;
mod discovery;
mod docs;
mod doctor;
mod draw_order;
mod exported;
mod growing_types;
mod held;
mod hud;
mod languages;
mod leaks;
mod mcp;
mod message_log;
mod modules;
mod perspectives;
mod preview;
mod private_pins;
mod registry;
mod rules;
mod schemas;
mod skills;
mod targets;
// A program a test writes and runs: the crate's helper (ticket 3931).
#[path = "../../src/test_exe.rs"]
mod test_exe;
mod toy;

use std::path::PathBuf;
use std::process::Command;

/// A fresh empty folder under the system temp folder.
pub fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("shuyi-it-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    dir
}

/// Whether a coverage run (`cargo llvm-cov`) sets the variable `name` for
/// the builds under it, or it is one a build of a test's own must not take
/// from the engine's.
fn of_a_coverage_run(name: &str) -> bool {
    matches!(
        name,
        "LLVM_PROFILE_FILE"
            | "RUSTFLAGS"
            | "CARGO_ENCODED_RUSTFLAGS"
            | "RUSTDOCFLAGS"
            | "CARGO_ENCODED_RUSTDOCFLAGS"
            | "RUSTC_WRAPPER"
            | "RUSTC_WORKSPACE_WRAPPER"
            | "CARGO_TARGET_DIR"
    ) || name.contains("LLVM_COV")
}

/// Takes those variables off `command`. A test that builds a program of its
/// own, such as a made game, would otherwise instrument it and have its
/// programs write into the run's profiles, where one torn file fails the
/// whole report ("file header is corrupt").
pub fn without_coverage(command: &mut Command) -> &mut Command {
    for (name, _) in std::env::vars_os() {
        if of_a_coverage_run(&name.to_string_lossy()) {
            command.env_remove(&name);
        }
    }
    command
}

#[test]
fn a_build_of_a_tests_own_takes_nothing_of_a_coverage_run() {
    for set_by_it in [
        "LLVM_PROFILE_FILE",
        "RUSTFLAGS",
        "RUSTC_WRAPPER",
        "CARGO_LLVM_COV",
        "__CARGO_LLVM_COV_RUSTC_WRAPPER",
        "CARGO_TARGET_DIR",
    ] {
        assert!(of_a_coverage_run(set_by_it), "{set_by_it}");
    }
    for kept in ["PATH", "CARGO", "CARGO_HOME", "RUSTUP_TOOLCHAIN"] {
        assert!(!of_a_coverage_run(kept), "{kept}");
    }
}

/// `items` as owned arguments.
pub fn args(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_owned()).collect()
}
