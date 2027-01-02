//! The template's private files' action checks the private files out and
//! merges a game's pin files with the engine's own `shuyi`, whatever state the
//! game's program is in, and a new game's CI holds its pins to their rules:
//! their steps, run as CI runs them, and what their public log may say.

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

/// Runs `script` in `dir` as CI's bash does, with `envs` and `bin/` first on
/// its `PATH`: whether it passed, and all it said.
fn bash_step(dir: &Path, script: &str, envs: &[(&str, &str)]) -> (bool, String) {
    // GitHub's `bash` stops at the first failing command.
    let script = format!("set -eo pipefail\nPATH=\"$PWD/bin:$PATH\"\n{script}");
    let output = command(bash(), dir)
        .args(["-c", &script])
        .envs(envs.iter().copied())
        .env("RUNNER_TEMP", dir)
        .env("GITHUB_OUTPUT", dir.join("output.txt"))
        .output()
        .unwrap_or_else(|e| panic!("{e}"));
    let said = [output.stdout, output.stderr].concat();
    let said = String::from_utf8_lossy(&said).into_owned();
    (output.status.success(), said)
}

/// `path` as a `file://` URL.
fn file_url(path: &Path) -> String {
    let path = path.to_string_lossy().replace('\\', "/");
    format!("file:///{}", path.trim_start_matches('/'))
}

/// Runs the step `name` in `dir`, with a `cargo` that writes its arguments
/// to `cargo.txt` in place of building: whether it passed, and all it said.
fn run(dir: &Path, name: &str) -> (bool, String) {
    let bin = dir.join("bin");
    let tools = Path::new(env!("CARGO_BIN_EXE_shuyi")).with_file_name("");
    fs::create_dir_all(&bin).unwrap_or_else(|e| panic!("{e}"));
    write_executable(&bin.join("rustup"), b"#!/bin/sh\n", 0o755);
    let cargo = b"#!/bin/sh\necho \"$@\" > cargo.txt\n";
    write_executable(&bin.join("cargo"), cargo, 0o755);
    // The private repository on GitHub is the one in `dir`.
    let insteadof = format!("url.{}.insteadOf", file_url(&dir.join("remote")));
    let rev = fs::read_to_string(dir.join("private.rev")).unwrap_or_default();
    let pins = dir.join("private.d").is_dir().to_string();
    let tools = tools.to_string_lossy();
    bash_step(
        dir,
        &step(name),
        &[
            ("REPOSITORY", "o/g-assets"),
            ("REV", rev.trim()),
            ("HISTORY", &pins),
            ("GIT_CONFIG_COUNT", "1"),
            ("GIT_CONFIG_KEY_0", &insteadof),
            ("GIT_CONFIG_VALUE_0", "git@github.com:o/g-assets.git"),
            ("KEY", "no key"),
            ("TOOLS", &tools),
        ],
    )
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

/// A `shuyi.ron` of a game with private files and pin files.
const PRIVATE_ASSETS: &str = r#"(
    command: "cargo shuyi",
    game: (package: "game", example: "tools", features: ["tools"]),
    private_assets: (
        checkout: "private",
        pin_file: "private.rev",
        pin_dir: "private.d",
        folders: ["files", "docs"],
    ),
)"#;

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
    fs::write(dir.join("shuyi.ron"), PRIVATE_ASSETS).unwrap_or_else(|e| panic!("{e}"));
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

/// The step `name` of the base template's `ci.yml`: its script and its `if`.
fn ci_step(name: &str) -> (String, String) {
    let ci = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../templates/shuyi-default/base/.github/workflows/ci.yml");
    let ci = fs::read_to_string(ci).unwrap_or_else(|e| panic!("{e}"));
    let ci: serde_norway::Value =
        serde_norway::from_str(&ci.replace("\r\n", "\n")).unwrap_or_else(|e| panic!("{e}"));
    let steps = ci["jobs"]["gates"]["steps"].as_sequence();
    let step = steps
        .and_then(|steps| steps.iter().find(|step| step["name"] == name))
        .unwrap_or_else(|| panic!("no step {name:?}"));
    let text = |key: &str| step[key].as_str().unwrap_or_default().to_owned();
    (text("run"), text("if"))
}

/// A game's repository at `dir`/game, its private one at `dir`/remote: the
/// private `main` is `old`, then `base`, which `private.rev` names, then
/// `newer`, and the branch `artist` starts at `base`.
struct Pinned {
    dir: PathBuf,
    old: String,
    newer: String,
    artist: String,
}

impl Pinned {
    fn new(name: &str) -> Self {
        let dir = scratch(name);
        let (remote, game) = (dir.join("remote"), dir.join("game"));
        for repository in [&remote, &game] {
            fs::create_dir_all(repository.join("files")).unwrap_or_else(|e| panic!("{e}"));
            git(repository, &["init", "-q", "--initial-branch=main"]);
            git(repository, &["config", "commit.gpgsign", "false"]);
        }
        git(&remote, &["config", "uploadpack.allowFilter", "true"]);
        let private = |file: &str| {
            commit(&remote, &format!("files/{file}"), file);
            git(&remote, &["rev-parse", "HEAD"])
        };
        let old = private("old.txt");
        let base = private("base.txt");
        git(&remote, &["switch", "-q", "-c", "artist"]);
        let artist = private("artist.txt");
        git(&remote, &["switch", "-q", "main"]);
        let newer = private("newer.txt");
        fs::write(game.join("shuyi.ron"), PRIVATE_ASSETS).unwrap_or_else(|e| panic!("{e}"));
        commit(&game, "private.rev", &base);
        Self {
            dir,
            old,
            newer,
            artist,
        }
    }

    /// A checkout of the pull request `name`, which writes `text` into
    /// `file`, as CI's is: its merge into `main`, `depth` commits deep.
    fn pull_request(&self, name: &str, file: &str, text: &str, depth: u8) -> PathBuf {
        let game = self.dir.join("game");
        let (head, merge) = (format!("pr-{name}"), format!("merge-{name}"));
        git(&game, &["switch", "-q", "-c", &head, "main"]);
        commit(&game, file, text);
        git(&game, &["switch", "-q", "-c", &merge, "main"]);
        git(&game, &["merge", "-q", "--no-ff", "-m", name, &head]);
        git(&game, &["switch", "-q", "main"]);
        let ci = self.dir.join(name);
        let from = file_url(&game);
        let depth = format!("--depth={depth}");
        let to = ci.to_string_lossy();
        git(
            &self.dir,
            &["clone", "-q", &depth, "--branch", &merge, &from, &to],
        );
        ci
    }

    /// Runs the action's plan in `ci` as a pull request's run with the key
    /// does, then its checkout: whether it asked for the whole history.
    fn private_files(&self, ci: &Path) -> bool {
        let envs = [
            ("HAS_KEY", "true"),
            ("PR", "true"),
            ("FORK_PR", "false"),
            ("DEPENDABOT_PR", "false"),
        ];
        let (passed, said) = plan(ci, &envs);
        assert!(passed, "{said}");
        let output = fs::read_to_string(ci.join("output.txt")).unwrap_or_default();
        let history = output.lines().any(|line| line == "history=true");
        let rev = fs::read_to_string(ci.join("private.rev")).unwrap_or_default();
        let (passed, said) = bash_step(
            ci,
            &step("Check out the private files"),
            &[
                ("REPOSITORY", "o/g-assets"),
                ("REV", rev.trim()),
                ("HISTORY", if history { "true" } else { "false" }),
                ("KEY", "no key"),
                ("GIT_CONFIG_COUNT", "1"),
                (
                    "GIT_CONFIG_KEY_0",
                    &format!("url.{}.insteadOf", file_url(&self.dir.join("remote"))),
                ),
                ("GIT_CONFIG_VALUE_0", "git@github.com:o/g-assets.git"),
            ],
        );
        assert!(passed, "{said}");
        history
    }
}

/// Writes `text` into `file` of the repository `dir`, and commits it.
fn commit(dir: &Path, file: &str, text: &str) {
    let path = dir.join(file);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap_or_else(|e| panic!("{e}"));
    }
    fs::write(path, text).unwrap_or_else(|e| panic!("{e}"));
    git(dir, &["add", "--all"]);
    git(dir, &["commit", "-q", "-m", text]);
}

/// The action's plan in `dir`, with `envs` telling it what run this is.
fn plan(dir: &Path, envs: &[(&str, &str)]) -> (bool, String) {
    let common = [
        ("REQUIRED", "true"),
        ("OWNER", "o"),
        ("URL", "https://github.com/o/g-assets.git"),
    ];
    let envs = [&common[..], envs].concat();
    bash_step(dir, &step("Decide what this run checks out"), &envs)
}

/// The `ci.yml` step that checks the pins, run in `ci` with no key left: its
/// `cargo shuyi` is this build's `shuyi`.
fn check_pins(ci: &Path) -> (bool, String) {
    let bin = ci.join("bin");
    fs::create_dir_all(&bin).unwrap_or_else(|e| panic!("{e}"));
    let cargo = b"#!/bin/sh\nshift\nexec \"$SHUYI\" \"$@\"\n";
    write_executable(&bin.join("cargo"), cargo, 0o755);
    let shuyi = env!("CARGO_BIN_EXE_shuyi").replace('\\', "/");
    let (script, _) = ci_step("The private pins keep their rules");
    let envs = [("SHUYI", shuyi.as_str()), ("GIT_SSH_COMMAND", "false")];
    bash_step(ci, &script, &envs)
}

/// A pull request that moves the base pin back fails, and one that leaves
/// it, moves it forward or adds its own pin file passes (ticket 4744).
#[test]
fn a_games_ci_holds_its_private_pins_to_their_rules() {
    let game = Pinned::new("ci-pins");
    let cases = [
        ("back", "private.rev", &game.old, false),
        ("forward", "private.rev", &game.newer, true),
        ("pin", "private.d/artist.rev", &game.artist, true),
    ];
    for (name, file, text, right) in cases {
        let ci = game.pull_request(name, file, text, 2);
        assert!(game.private_files(&ci), "{name}: no history");
        let (passed, said) = check_pins(&ci);
        assert_eq!(passed, right, "{name}: {said}");
        assert_eq!(said.contains("moves back"), !right, "{name}: {said}");
    }
    // Nothing moved: the checkout stays one commit deep.
    let ci = game.pull_request("code", "code.txt", "code", 2);
    assert!(!game.private_files(&ci), "it asked for the history");
    let count = git(&ci.join("private"), &["rev-list", "--count", "HEAD"]);
    assert_eq!(count, "1");
    let (passed, said) = check_pins(&ci);
    assert!(passed, "{said}");
    // A checkout too shallow to say what the pin was gets the history.
    let ci = game.pull_request("shallow", "code.txt", "code", 1);
    assert!(game.private_files(&ci), "no history");
    fs::remove_dir_all(&game.dir).unwrap_or_else(|e| panic!("{e}"));
}

/// A fork's pull request and Dependabot's have no private checkout, and a
/// game with no private files has no action: the step passes, or doesn't run.
#[test]
fn a_run_without_the_private_files_checks_no_pins() {
    let game = Pinned::new("ci-pins-no-key");
    for (name, who) in [("fork", "FORK_PR"), ("dependabot", "DEPENDABOT_PR")] {
        let ci = game.pull_request(name, "private.rev", &game.old, 2);
        let mut envs = vec![
            ("HAS_KEY", "false"),
            ("PR", "true"),
            ("FORK_PR", "false"),
            ("DEPENDABOT_PR", "false"),
        ];
        envs.retain(|(key, _)| *key != who);
        envs.push((who, "true"));
        let (passed, said) = plan(&ci, &envs);
        assert!(passed, "{said}");
        assert!(!ci.join("output.txt").exists(), "it planned a checkout");
        let (passed, said) = check_pins(&ci);
        assert!(passed, "{name}: {said}");
        assert!(said.contains("aren't checked"), "{name}: {said}");
    }
    let (_, when) = ci_step("The private pins keep their rules");
    assert_eq!(
        when,
        "github.event_name == 'pull_request' && \
         hashFiles('.github/actions/private-files/action.yml') != ''"
    );
    fs::remove_dir_all(&game.dir).unwrap_or_else(|e| panic!("{e}"));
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
