//! The tool programs of the engine's own games, built from the engine's
//! workspace (`game.workspace` in their `shuyi.ron`), reuse the crates the
//! workspace's test build made: the tests that play them through `shuyi`
//! compile nothing of the engine again (ticket 3932). Built with `-p`, the
//! game's features alone turned on, about 60 crates were compiled a second
//! time with other features (170 s on a Windows runner).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde_json::Value;
use shuyi_cli::Project;

/// The engine's workspace.
fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// What cargo did running `args` in `dir`, as `shuyi` runs it
/// ([`shuyi_cli::cargo_command`]): each unit it built or found built, its
/// package, kind and features, and the files it made, whose names carry
/// the unit's hash, so a unit built again with other features or other
/// dependencies makes other files; and the units it compiled.
fn units(dir: &Path, args: &[String]) -> (Vec<(String, Vec<String>)>, Vec<String>) {
    let output = shuyi_cli::cargo_command()
        .args(args)
        .arg("--message-format=json")
        .current_dir(dir)
        .output()
        .unwrap_or_else(|e| panic!("cargo {args:?}: {e}"));
    assert!(
        output.status.success(),
        "cargo {args:?} in {}: {}",
        dir.display(),
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let messages: Vec<Value> = (stdout.lines())
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|message| message["reason"] == "compiler-artifact")
        .collect();
    // What it compiled, for the log of a slow run.
    let compiled: Vec<String> = (messages.iter())
        .filter(|message| message["fresh"] == false)
        .filter_map(|message| message["package_id"].as_str().map(str::to_owned))
        .collect();
    eprintln!(
        "cargo {args:?} in {}: {} units, {} compiled: {compiled:?}",
        dir.display(),
        messages.len(),
        compiled.len()
    );
    let unit = |message: Value| {
        let label = format!(
            "{} {} [{}]",
            message["package_id"].as_str().unwrap_or("?"),
            message["target"]["kind"][0].as_str().unwrap_or("?"),
            (message["features"].as_array().into_iter().flatten())
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join(","),
        );
        let files = (message["filenames"].as_array().into_iter().flatten())
            .filter_map(Value::as_str)
            .map(|file| file.replace('\\', "/"))
            .collect();
        (label, files)
    };
    (messages.into_iter().map(unit).collect(), compiled)
}

/// The folders of the workspace's members whose `shuyi.ron` names the
/// member itself as its tool program: the games of the engine's workspace.
fn games() -> Vec<PathBuf> {
    let output = shuyi_cli::cargo_command()
        .args(["metadata", "--no-deps", "--format-version=1"])
        .current_dir(workspace())
        .output()
        .unwrap_or_else(|e| panic!("cargo metadata: {e}"));
    let metadata: Value =
        serde_json::from_slice(&output.stdout).unwrap_or_else(|e| panic!("cargo metadata: {e}"));
    let members = metadata["packages"].as_array().into_iter().flatten();
    let game = |package: &Value| {
        let manifest = Path::new(package["manifest_path"].as_str()?);
        let dir = manifest.parent()?;
        let project = Project::load(dir).ok()?;
        let program = project.config.game?;
        (package["name"] == program.package.as_str()).then(|| dir.to_path_buf())
    };
    members.filter_map(game).collect()
}

#[test]
fn the_workspaces_games_build_their_tools_from_its_test_build() {
    // The check reads the workspace's test build, which only CI's test job
    // (`cargo nextest run --workspace`) has made when it runs: under
    // `cargo test -p shuyi-cli` it would build the rest of the workspace's
    // tests itself, 8 to 9 GB more at its peak (ticket 3978).
    if std::env::var_os("SHUYI_WORKSPACE_TESTS").is_none_or(|value| value != "1") {
        eprintln!("skipped: the workspace's test build is CI's (SHUYI_WORKSPACE_TESTS=1 runs it)");
        return;
    }
    let games = games();
    let names: Vec<_> = games.iter().filter_map(|dir| dir.file_name()).collect();
    assert!(
        names.iter().any(|name| *name == "hello-grid"),
        "the workspace's games: {names:?}"
    );
    // The workspace's test build, as `cargo nextest run --workspace` makes
    // it: CI's test job sets SHUYI_WORKSPACE_TESTS on that step, where the
    // build exists already, so this only reads it. Run without the
    // variables cargo set for this test, as that build was.
    let test = ["test", "--workspace", "--no-run"].map(str::to_owned);
    let tested: BTreeSet<String> = (units(&workspace(), &test).0.into_iter())
        .flat_map(|(_, files)| files)
        .collect();
    for dir in games {
        let project = Project::load(&dir).unwrap_or_else(|e| panic!("{e}"));
        let program = project.config.game.unwrap();
        assert!(
            program.workspace.is_some(),
            "{}: a game of the engine's workspace builds its tools from it \
             (`workspace` in its shuyi.ron's `game`)",
            dir.display()
        );
        let (built, compiled) = units(&dir, &program.cargo_build_args());
        let twice: Vec<String> = (built.into_iter())
            .filter(|(_, files)| !files.iter().any(|file| tested.contains(file)))
            .map(|(label, _)| label)
            .collect();
        assert!(
            twice.is_empty(),
            "{}: its tool program's build compiles {} units again that the \
             workspace's test build has with other features or other \
             dependencies:\n{}",
            dir.display(),
            twice.len(),
            twice.join("\n")
        );
        // Nor compiles again one it shares, as a build whose inputs differ
        // (its variables) would.
        assert!(
            compiled.is_empty(),
            "{}: its tool program's build compiles again units the workspace's \
             test build made: {compiled:?}",
            dir.display()
        );
    }
}

#[test]
fn shuyi_runs_cargo_without_the_variables_cargo_set_for_it() {
    // Cargo runs this test with its package's variables, as it runs
    // `shuyi` under `cargo shuyi`.
    assert!(std::env::var_os("CARGO_PKG_NAME").is_some());
    let command = shuyi_cli::cargo_command();
    let removed: Vec<String> = (command.get_envs())
        .filter(|(_, value)| value.is_none())
        .map(|(name, _)| name.to_string_lossy().to_uppercase())
        .collect();
    for name in ["CARGO_PKG_NAME", "CARGO_PKG_VERSION", "CARGO_MANIFEST_DIR"] {
        assert!(removed.iter().any(|r| r == name), "{name}: {removed:?}");
    }
    assert!(!removed.iter().any(|r| r == "CARGO"), "{removed:?}");
}
