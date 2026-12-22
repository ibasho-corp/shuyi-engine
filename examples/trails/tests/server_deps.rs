//! The server build links no window, no audio and no `shuyi-app` (2789):
//! `cargo tree` of `trails` with only `server`, normal edges, every
//! target's dependencies. A crate of the window or the audio that a change
//! pulls into it fails here, naming it. Not on the web or under WASI: it
//! runs cargo.
#![cfg(not(target_family = "wasm"))]

use std::path::Path;
use std::process::Command;

/// The crates the server build must not link: the window, the audio, and
/// the macroquad backend.
const DENIED: &[&str] = &[
    "macroquad",
    "miniquad",
    "shuyi-app",
    "quad-snd",
    // The in-house sound's output: giving up the sound replacement takes
    // this line out (`tools/sound-parity/footprint.ron`).
    "shuyi-sound-out",
];

/// Each package of the server build's dependency tree, by name.
fn server_tree() -> Vec<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let args = [
        "tree",
        "--locked",
        "-p",
        "trails",
        "--no-default-features",
        "--features",
        "server",
        "-e",
        "normal",
        "--target",
        "all",
        "--prefix",
        "none",
        "--format",
        "{p}",
    ];
    let out = Command::new(env!("CARGO"))
        .args(args)
        .current_dir(root)
        .output()
        .unwrap_or_else(|e| panic!("cargo tree runs: {e}"));
    assert!(
        out.status.success(),
        "cargo tree: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout);
    let mut names: Vec<String> = (text.lines())
        .filter_map(|line| line.split_whitespace().next())
        .map(str::to_owned)
        .collect();
    names.sort_unstable();
    names.dedup();
    names
}

#[test]
fn the_server_build_links_no_window_and_no_audio() {
    let tree = server_tree();
    // The tree is the server's: not a build that left the feature out.
    for wanted in ["trails", "shuyi-server", "shuyi-net", "tokio"] {
        assert!(tree.iter().any(|n| n == wanted), "{wanted} in {tree:?}");
    }
    let linked: Vec<&str> = (DENIED.iter().copied())
        .filter(|denied| tree.iter().any(|n| n == denied))
        .collect();
    assert!(
        linked.is_empty(),
        "the server build links {linked:?}: `cargo tree -p trails --no-default-features --features server -e normal -i <crate>` says through what"
    );
}

#[test]
fn cargo_run_is_still_the_game_in_its_window() {
    // Two binaries, and `required-features` doesn't choose between them:
    // without `default-run`, `cargo run -p trails` can't pick one.
    let manifest = include_str!("../Cargo.toml");
    let bins = manifest.lines().filter(|l| l.trim() == "[[bin]]").count();
    assert!(bins >= 2, "{bins} binaries");
    assert!(
        manifest
            .lines()
            .any(|l| l.trim() == r#"default-run = "trails""#),
        "Cargo.toml has no `default-run = \"trails\"`"
    );
}
