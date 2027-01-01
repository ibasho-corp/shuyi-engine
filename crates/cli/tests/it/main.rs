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
mod languages;
mod leaks;
mod mcp;
mod message_log;
mod modules;
mod perspectives;
mod preview;
mod private_pins;
mod registry;
mod schemas;
mod skills;
mod targets;
// A program a test writes and runs: the crate's helper (ticket 3931).
#[path = "../../src/test_exe.rs"]
mod test_exe;
mod toy;

use std::path::PathBuf;

/// A fresh empty folder under the system temp folder.
pub fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("shuyi-it-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    dir
}

/// `items` as owned arguments.
pub fn args(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_owned()).collect()
}
