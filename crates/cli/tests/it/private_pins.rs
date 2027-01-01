//! The template's private files' action checks the private files out and
//! merges a game's pin files with the engine's own `shuyi`, whatever state the
//! game's program is in: its steps, run as CI runs them, and what their
//! public log may say.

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
    // The private repository on GitHub is the one in `dir`.
    let remote = dir.join("remote").to_string_lossy().replace('\\', "/");
    let remote = format!("file:///{}", remote.trim_start_matches('/'));
    let rev = fs::read_to_string(dir.join("private.rev")).unwrap_or_default();
    let pins = dir.join("private.d").is_dir().to_string();
    let output = command(bash(), dir)
        .args(["-c", &script])
        .env("REPOSITORY", "o/g-assets")
        .env("REV", rev.trim())
        .env("PINS", pins)
        .env("GIT_CONFIG_COUNT", "1")
        .env("GIT_CONFIG_KEY_0", format!("url.{remote}.insteadOf"))
        .env("GIT_CONFIG_VALUE_0", "git@github.com:o/g-assets.git")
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

/// The private repository's words: its base commit's subject, a branch of no
/// pin file, and a tag.
const SUBJECT: &str = "the-butler-did-it";
const BRANCH: &str = "the-villain-is-the-brother";
const TAG: &str = "the-second-ending";

/// Runs the action's checkout in `dir`, which must work and name nothing of
/// the private repository.
fn check_out(dir: &Path) {
    let (passed, said) = run(dir, "Check out the private files");
    assert!(passed, "{said}");
    for word in [SUBJECT, BRANCH, TAG, "title.txt", "artist", "writer"] {
        assert!(!said.contains(word), "the log names {word}: {said}");
    }
    assert!(dir.join("private/files/title.txt").is_file(), "{said}");
    assert!(!dir.join("private-files-key").exists(), "it left the key");
}

/// A game in `dir` whose program can't be built, its private checkout at the
/// base pin, and a pin file of each of the branches `artist` and `writer`,
/// each of which wrote the file `changes` names for it.
fn pinned_game(dir: &Path, changes: [&str; 2]) {
    let remote = dir.join("remote");
    fs::create_dir_all(remote.join("files")).unwrap_or_else(|e| panic!("{e}"));
    git(&remote, &["init", "-q", "--initial-branch=main"]);
    git(&remote, &["config", "commit.gpgsign", "false"]);
    git(&remote, &["config", "uploadpack.allowFilter", "true"]);
    let commit = |file: &str, text: &str| {
        fs::write(remote.join("files").join(file), text).unwrap_or_else(|e| panic!("{e}"));
        git(&remote, &["add", "--all"]);
        git(&remote, &["commit", "-q", "-m", text]);
        git(&remote, &["rev-parse", "HEAD"])
    };
    let base = commit("title.txt", SUBJECT);
    // What no step may name: a branch no pin file holds, and a tag.
    git(&remote, &["branch", BRANCH]);
    git(&remote, &["tag", TAG]);
    fs::create_dir_all(dir.join("private.d")).unwrap_or_else(|e| panic!("{e}"));
    fs::write(dir.join("private.rev"), &base).unwrap_or_else(|e| panic!("{e}"));
    for (branch, file) in ["artist", "writer"].into_iter().zip(changes) {
        git(&remote, &["switch", "-q", "-c", branch, "main"]);
        let head = commit(file, branch);
        fs::write(dir.join(format!("private.d/{branch}.rev")), head)
            .unwrap_or_else(|e| panic!("{e}"));
    }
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
    check_out(&dir);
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
    check_out(&dir);
    let (passed, said) = run(&dir, "Merge the pin files");
    assert!(!passed, "{said}");
    assert!(said.contains("Its output is withheld"), "{said}");
    assert!(!said.contains("secret-ending"), "{said}");
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_action_checks_out_a_game_with_no_change_in_flight_and_names_nothing() {
    let dir = scratch("action-checkout");
    pinned_game(&dir, ["artist.txt", "writer.txt"]);
    fs::remove_dir_all(dir.join("private.d")).unwrap_or_else(|e| panic!("{e}"));
    check_out(&dir);
    let private = dir.join("private");
    assert_eq!(git(&private, &["rev-list", "--count", "HEAD"]), "1");
    fs::remove_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
}

/// The steps of the YAML `value`, wherever they are in it.
fn steps_in<'a>(value: &'a serde_norway::Value, steps: &mut Vec<&'a serde_norway::Value>) {
    if let Some(map) = value.as_mapping() {
        if map.contains_key("uses") {
            steps.push(value);
        }
        map.values().for_each(|value| steps_in(value, steps));
    }
    if let Some(items) = value.as_sequence() {
        for item in items {
            steps_in(item, steps);
        }
    }
}

/// The YAML files under `dir`.
fn yaml_under(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap_or_else(|e| panic!("{e}")) {
        let path = entry.unwrap_or_else(|e| panic!("{e}")).path();
        if path.is_dir() {
            yaml_under(&path, found);
        } else if path.extension() == Some(OsStr::new("yml")) {
            found.push(path);
        }
    }
}

/// actions/checkout names branches, tags and commit subjects in the public
/// log, so no template step hands it another repository or a key.
#[test]
fn no_template_step_checks_out_the_private_files_with_actions_checkout() {
    let templates = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../templates");
    let mut files = Vec::new();
    yaml_under(&templates, &mut files);
    let mut checkouts = 0;
    for file in files {
        let text = fs::read_to_string(&file).unwrap_or_else(|e| panic!("{e}"));
        // A file with a template's placeholder in a key's place isn't YAML.
        let Ok(yaml) = serde_norway::from_str::<serde_norway::Value>(&text) else {
            assert!(!text.contains("actions/checkout"), "{}", file.display());
            continue;
        };
        let mut steps = Vec::new();
        steps_in(&yaml, &mut steps);
        for step in steps {
            let uses = step["uses"].as_str().unwrap_or_default();
            if !uses.starts_with("actions/checkout@") {
                continue;
            }
            checkouts += 1;
            for input in ["repository", "ssh-key"] {
                assert!(
                    step["with"][input].is_null(),
                    "{}: actions/checkout with {input}",
                    file.display()
                );
            }
        }
    }
    assert!(checkouts > 0, "no checkout step found");
}
