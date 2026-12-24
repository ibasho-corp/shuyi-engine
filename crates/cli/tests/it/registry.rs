//! `new`, `modules` and `add` on a game whose engine comes from a registry,
//! as every game's does once the engine is on crates.io (ADR-0261): a
//! folder in place of crates.io holds the engine's crates as they are
//! packaged, and every outside crate, and nothing reaches the network.
//!
//! The packages are not this test's to make: `cargo xtask package-files`
//! writes into the checkout, and the folder is over half a gigabyte. So it
//! runs where `SHUYI_REGISTRY_TESTS` names the folder of the `.crate` files
//! `cargo package` made (CI's `checks` job), and there anything missing is a
//! failure. Elsewhere it is skipped, and says how to run it.

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::Instant;

use serde_json::Value;
use shuyi_cli::catalog::Catalog;
use shuyi_cli::contract::new::{Engine, NewInput, new};

use crate::scratch;

/// The variable that names the packages' folder.
const PACKAGES: &str = "SHUYI_REGISTRY_TESTS";

fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// What `command` did, which must succeed.
fn done(command: &mut Command) -> Output {
    let output = command
        .output()
        .unwrap_or_else(|e| panic!("{command:?}: {e}"));
    assert!(
        output.status.success(),
        "{command:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

/// `result`, of reading or writing at `path`, which must have worked.
fn at<T>(path: &Path, result: std::io::Result<T>) -> T {
    result.unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// A directory source at `dir`: every outside crate of the engine's
/// `Cargo.lock`, for every target, and the engine's own, unpacked from
/// `packages`.
fn registry(dir: &Path, packages: &Path) {
    done(
        shuyi_cli::cargo_command()
            .args(["vendor", "--quiet", "--locked", "--versioned-dirs"])
            .arg(dir)
            .env("CARGO_NET_OFFLINE", "true")
            .current_dir(workspace()),
    );
    let entries = at(packages, fs::read_dir(packages));
    let mut unpacked = 0;
    for file in entries.flatten().map(|entry| entry.path()) {
        if file.extension() != Some(OsStr::new("crate")) {
            continue;
        }
        let name = file.file_name().unwrap_or_default();
        // By its name, in the folder: a tar may read `C:` as a host.
        let copy = dir.join(name);
        at(&file, fs::copy(&file, &copy));
        done(Command::new("tar").arg("-xzf").arg(name).current_dir(dir));
        at(&copy, fs::remove_file(&copy));
        let sums = dir
            .join(file.file_stem().unwrap_or_default())
            .join(".cargo-checksum.json");
        at(&sums, fs::write(&sums, r#"{"files":{},"package":null}"#));
        unpacked += 1;
    }
    assert!(unpacked > 10, "{unpacked} crates in {}", packages.display());
}

/// `shuyi <args> --json` on the game at `game`: its answer.
fn shuyi(game: &Path, args: &[&str]) -> Value {
    let output = Command::new(env!("CARGO_BIN_EXE_shuyi"))
        .args(args)
        .arg("--json")
        .env("CARGO_NET_OFFLINE", "true")
        .current_dir(game)
        .output()
        .unwrap_or_else(|e| panic!("shuyi {args:?}: {e}"));
    serde_json::from_slice(&output.stdout)
        .unwrap_or_else(|e| panic!("{args:?}: {e}: {}", String::from_utf8_lossy(&output.stderr)))
}

/// The names in the list `field` of `answer`'s result.
fn names(answer: &Value, field: &str) -> Vec<String> {
    let list = answer["result"][field].as_array();
    list.unwrap_or_else(|| panic!("{answer}"))
        .iter()
        .filter_map(|item| item["name"].as_str().or(item.as_str()))
        .map(str::to_owned)
        .collect()
}

/// A game of one crate at `game`, whose `shuyi` is the dependency `line`,
/// with the folder `source` in place of crates.io.
fn one_crate_game(game: &Path, line: &str, source: &Path) {
    for folder in ["src", ".cargo", ".claude/skills"] {
        let folder = game.join(folder);
        at(&folder, fs::create_dir_all(&folder));
    }
    let manifest = format!(
        "[package]\nname = \"game\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n\
         [dependencies]\n{line}\n\n[workspace]\n"
    );
    let config = format!(
        "[source.crates-io]\nreplace-with = \"folder\"\n\n[source.folder]\ndirectory = '{}'\n",
        source.display()
    );
    for (file, text) in [
        ("src/lib.rs", ""),
        ("shuyi.ron", "()\n"),
        ("Cargo.toml", &manifest),
        (".cargo/config.toml", &config),
    ] {
        let file = game.join(file);
        at(&file, fs::write(&file, text));
    }
}

#[test]
fn a_game_on_an_engine_from_a_registry_lists_its_modules_and_turns_one_on() {
    let Some(packages) = std::env::var_os(PACKAGES) else {
        eprintln!(
            "skipped: it reads the engine's packages. To run it: `cargo xtask package-files`, \
             `cargo package` of every crate `cargo xtask check-publish --order` lists, with \
             `--no-verify --allow-dirty --target-dir <dir>`, then {PACKAGES}=<dir>/package"
        );
        return;
    };
    let root = scratch("registry");
    let source = root.join("registry");
    let started = Instant::now();
    registry(&source, Path::new(&packages));
    eprintln!("the registry folder was made in {:?}", started.elapsed());

    // The line `new` writes on this release.
    let mut input = NewInput::new("made").template("blank");
    input.engine = Engine::Release {
        version: env!("CARGO_PKG_VERSION").to_owned(),
        commit: "a".repeat(40),
    };
    let made = new(&root, &input);
    assert!(made.ok, "{made:?}");
    let manifest = fs::read_to_string(root.join("made/Cargo.toml")).unwrap();
    let line = manifest
        .lines()
        .find(|line| line.starts_with("shuyi = "))
        .unwrap();
    assert_eq!(line, format!("shuyi = \"{}\"", env!("CARGO_PKG_VERSION")));
    let game = root.join("game");
    one_crate_game(&game, line, &source);

    let before = shuyi(&game, &["modules"]);
    assert_eq!(before["ok"], true, "{before}");
    let engine = before["result"]["engine"].as_str().unwrap();
    assert!(engine.contains("/registry/shuyi-"), "{engine}");
    let checkout = Catalog::read(&workspace()).unwrap();
    let expected: Vec<&str> = checkout.modules.iter().map(|m| m.name.as_str()).collect();
    assert_eq!(names(&before, "modules"), expected);
    assert_eq!(
        before["result"]["concerns"],
        serde_json::to_value(&checkout.concerns.concerns).unwrap()
    );
    assert_eq!(names(&before, "on"), Vec::<String>::new());

    let added = shuyi(&game, &["add", "net"]);
    assert_eq!(added["ok"], true, "{added}");
    assert_eq!(added["result"]["changed"], true);
    assert_eq!(added["result"]["skill"], ".claude/skills/shuyi-net");
    assert!(game.join(".claude/skills/shuyi-net/SKILL.md").is_file());
    // Its crate and its outside crates resolve, which the lock didn't name.
    let after = shuyi(&game, &["modules"]);
    assert_eq!(after["ok"], true, "{after}");
    assert_eq!(names(&after, "on"), ["shuyi-net"]);
    let lock = fs::read_to_string(game.join("Cargo.lock")).unwrap();
    assert!(lock.contains("name = \"shuyi-net\""), "{lock}");

    // Without one outside crate it fails naming it, and asks no network.
    let serde = fs::read_dir(&source)
        .unwrap()
        .flatten()
        .map(|entry| entry.path())
        .find(|dir| {
            let name = dir.file_name().unwrap_or_default().to_string_lossy();
            name.strip_prefix("serde-")
                .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
        })
        .unwrap();
    fs::remove_dir_all(serde).unwrap();
    fs::remove_file(game.join("Cargo.lock")).unwrap();
    let failed = shuyi(&game, &["modules"]);
    assert_eq!(failed["ok"], false, "{failed}");
    let error = failed["error"].as_str().unwrap();
    assert!(
        error.contains("no matching package named `serde` found"),
        "{error}"
    );
    assert!(!error.contains("index.crates.io"), "{error}");
    fs::remove_dir_all(&root).unwrap();
}
