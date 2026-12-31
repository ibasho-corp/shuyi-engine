//! The template's private files' action merges a game's pin files with the
//! engine's own `shuyi`, whatever state the game's program is in: its two
//! steps, run as CI runs them.

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::scratch;
use crate::test_exe::write_executable;

/// Git's own bash on Windows, where a bare `bash` may be WSL's.
fn bash() -> PathBuf {
    if cfg!(windows) {
        let exec = git(Path::new("."), &["--exec-path"]);
        // <Git>/mingw64/libexec/git-core.
        if let Some(git) = Path::new(&exec).ancestors().nth(3) {
            return git.join("bin").join("bash.exe");
        }
    }
    PathBuf::from("bash")
}

/// `program`, in `dir`: the git it runs works on the repository there,
/// whatever one the environment names, as the pre-push hook's does.
fn command(program: impl AsRef<OsStr>, dir: &Path) -> Command {
    let mut command = Command::new(program);
    command.current_dir(dir);
    for name in [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_INDEX_FILE",
        "GIT_COMMON_DIR",
        "GIT_OBJECT_DIRECTORY",
    ] {
        command.env_remove(name);
    }
    command
}

/// `git <args>` in `dir`, which must work.
fn git(dir: &Path, args: &[&str]) -> String {
    let output = command("git", dir)
        .args(args)
        .envs([
            ("GIT_AUTHOR_NAME", "tester"),
            ("GIT_AUTHOR_EMAIL", "tester@localhost"),
            ("GIT_COMMITTER_NAME", "tester"),
            ("GIT_COMMITTER_EMAIL", "tester@localhost"),
        ])
        .output()
        .unwrap_or_else(|e| panic!("git: {e}"));
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "git {args:?}: {said}");
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

/// The script of the action's step `name`.
fn step(name: &str) -> String {
    let action = Path::new(env!("CARGO_MANIFEST_DIR")).join(
        "../../templates/shuyi-default/private-files/.github/actions/private-files/action.yml",
    );
    let action = fs::read_to_string(action).unwrap_or_else(|e| panic!("{e}"));
    let action: serde_norway::Value =
        serde_norway::from_str(&action.replace("\r\n", "\n")).unwrap_or_else(|e| panic!("{e}"));
    let steps = action["runs"]["steps"].as_sequence();
    steps
        .and_then(|steps| steps.iter().find(|step| step["name"] == name))
        .and_then(|step| step["run"].as_str())
        .unwrap_or_else(|| panic!("no step {name:?}"))
        .to_owned()
}

/// Runs the step `name` in `dir`, with a `cargo` that writes its arguments
/// to `cargo.txt` in place of building: whether it passed, and all it said.
fn run(dir: &Path, name: &str) -> (bool, String) {
    let bin = dir.join("bin");
    let tools = Path::new(env!("CARGO_BIN_EXE_shuyi")).with_file_name("");
    let script = format!("PATH=\"$PWD/bin:$PATH\"\n{}", step(name));
    fs::create_dir_all(&bin).unwrap_or_else(|e| panic!("{e}"));
    write_executable(&bin.join("rustup"), b"#!/bin/sh\n", 0o755);
    let cargo = b"#!/bin/sh\necho \"$@\" > cargo.txt\n";
    write_executable(&bin.join("cargo"), cargo, 0o755);
    let output = command(bash(), dir)
        .args(["-c", &script])
        .env("RUNNER_TEMP", dir)
        .env("GITHUB_OUTPUT", dir.join("output.txt"))
        .env("KEY", "no key")
        .env("TOOLS", tools)
        .output()
        .unwrap_or_else(|e| panic!("{e}"));
    let said = [output.stdout, output.stderr].concat();
    let said = String::from_utf8_lossy(&said).into_owned();
    (output.status.success(), said)
}

#[test]
fn the_action_installs_the_shuyi_cargo_lock_pins() {
    let dir = scratch("action-tools");
    let build = "Build the engine's shuyi";
    fs::create_dir_all(dir.join("scripts")).unwrap();
    fs::write(dir.join("scripts/install-rust.sh"), "").unwrap();
    let lock = |source: &str| {
        let lock = format!(
            "version = 4\n\n[[package]]\nname = \"serde\"\nversion = \"1.0.0\"\n\
             source = \"registry+https://github.com/rust-lang/crates.io-index\"\n\n\
             [[package]]\nname = \"shuyi-cli\"\nversion = \"0.1.1\"\n{source}\
             dependencies = [\n \"serde\",\n]\n\n[[package]]\nname = \"zip\"\n\
             version = \"2.0.0\"\nsource = \"registry+https://example.org\"\n"
        );
        fs::write(dir.join("Cargo.lock"), lock).unwrap();
    };
    for (source, installed) in [
        (
            "source = \"registry+https://github.com/rust-lang/crates.io-index\"\n",
            " shuyi-cli@0.1.1",
        ),
        (
            "source = \"git+https://github.com/ibasho-corp/shuyi-engine?branch=main#0123abc\"\n",
            " --git https://github.com/ibasho-corp/shuyi-engine --rev 0123abc shuyi-cli",
        ),
    ] {
        lock(source);
        let (passed, said) = run(&dir, build);
        assert!(passed, "{said}");
        let cargo = fs::read_to_string(dir.join("cargo.txt")).unwrap();
        assert!(cargo.starts_with("install --locked "), "{cargo}");
        assert!(cargo.trim_end().ends_with(installed), "{cargo}");
    }
    // An engine by its path has no source.
    lock("");
    let (passed, said) = run(&dir, build);
    assert!(
        !passed && said.contains("::error::Cargo.lock names no"),
        "{said}"
    );
    fs::remove_dir_all(&dir).unwrap();
}

/// A game in `dir` whose program can't be built, its private checkout at the
/// base pin, and a pin file of each of the branches `artist` and `writer`,
/// each of which wrote the file `changes` names for it.
fn pinned_game(dir: &Path, changes: [&str; 2]) {
    let remote = dir.join("remote");
    fs::create_dir_all(remote.join("files")).unwrap_or_else(|e| panic!("{e}"));
    git(&remote, &["init", "-q", "--initial-branch=main"]);
    git(&remote, &["config", "commit.gpgsign", "false"]);
    let commit = |file: &str, text: &str| {
        fs::write(remote.join("files").join(file), text).unwrap_or_else(|e| panic!("{e}"));
        git(&remote, &["add", "--all"]);
        git(&remote, &["commit", "-q", "-m", text]);
        git(&remote, &["rev-parse", "HEAD"])
    };
    let base = commit("title.txt", "title");
    fs::create_dir_all(dir.join("private.d")).unwrap_or_else(|e| panic!("{e}"));
    fs::write(dir.join("private.rev"), &base).unwrap_or_else(|e| panic!("{e}"));
    for (branch, file) in ["artist", "writer"].into_iter().zip(changes) {
        git(&remote, &["switch", "-q", "-c", branch, "main"]);
        let head = commit(file, branch);
        fs::write(dir.join(format!("private.d/{branch}.rev")), head)
            .unwrap_or_else(|e| panic!("{e}"));
    }
    // As actions/checkout leaves it.
    git(dir, &["clone", "-q", "remote", "private"]);
    git(&dir.join("private"), &["checkout", "-q", "--detach", &base]);

    // What the step runs through, as the base template has it.
    let gate = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../templates/shuyi-default/base/scripts/gate.sh");
    fs::create_dir_all(dir.join("scripts")).unwrap_or_else(|e| panic!("{e}"));
    fs::copy(gate, dir.join("scripts/gate.sh")).unwrap_or_else(|e| panic!("{e}"));
    fs::write(dir.join("Cargo.toml"), "this game can't be built").unwrap_or_else(|e| panic!("{e}"));
    fs::write(
        dir.join("shuyi.ron"),
        r#"(
    command: "cargo shuyi",
    game: (package: "game", example: "tools", features: ["tools"]),
    private_assets: (
        checkout: "private",
        pin_file: "private.rev",
        pin_dir: "private.d",
        folders: ["files", "docs"],
    ),
)"#,
    )
    .unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn the_action_merges_the_pin_files_of_a_game_that_cant_be_built() {
    let dir = scratch("action-pins");
    pinned_game(&dir, ["artist.txt", "writer.txt"]);
    let private = dir.join("private");
    let (passed, said) = run(&dir, "Merge the pin files");
    assert!(passed, "{said}");
    for file in ["title.txt", "artist.txt", "writer.txt"] {
        assert!(private.join("files").join(file).is_file(), "{file}: {said}");
    }
    assert!(!dir.join("cargo.txt").exists(), "it ran cargo");
    assert!(!dir.join("private-files-key").exists(), "it left the key");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_action_names_no_private_file_when_the_pins_conflict() {
    let dir = scratch("action-conflict");
    pinned_game(&dir, ["secret-ending.txt", "secret-ending.txt"]);
    let (passed, said) = run(&dir, "Merge the pin files");
    assert!(!passed, "{said}");
    assert!(said.contains("Its output is withheld"), "{said}");
    assert!(!said.contains("secret-ending"), "{said}");
    fs::remove_dir_all(&dir).unwrap();
}
