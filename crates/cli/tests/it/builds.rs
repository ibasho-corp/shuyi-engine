//! The tool programs of the engine's own games, built from the engine's
//! workspace (`game.workspace` in their `shuyi.ron`), reuse the crates the
//! workspace's test build made: the tests that play them through `shuyi`
//! compile nothing of the engine again (ticket 3932). Built with `-p`, the
//! game's features alone turned on, about 60 crates were compiled a second
//! time with other features (170 s on a Windows runner).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;
use shuyi_cli::Project;

/// The engine's workspace.
fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Each unit cargo built (or found built) running `args` in `dir`: its
/// package, kind and features, and the files it made, whose names carry
/// the unit's hash, so a unit built again with other features or other
/// dependencies makes other files.
fn units(dir: &Path, args: &[String]) -> Vec<(String, Vec<String>)> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let output = Command::new(cargo)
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
    let messages = stdout.lines().filter_map(|line| {
        let message: Value = serde_json::from_str(line).ok()?;
        (message["reason"] == "compiler-artifact").then_some(message)
    });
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
    messages.map(unit).collect()
}

/// The folders of the workspace's members whose `shuyi.ron` names the
/// member itself as its tool program: the games of the engine's workspace.
fn games() -> Vec<PathBuf> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let output = Command::new(cargo)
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
    let games = games();
    let names: Vec<_> = games.iter().filter_map(|dir| dir.file_name()).collect();
    assert!(
        names.iter().any(|name| *name == "hello-grid"),
        "the workspace's games: {names:?}"
    );
    // The workspace's test build, as `cargo nextest run --workspace` and
    // `cargo test --workspace` make it: built already when the tests run
    // there, so this only reads it.
    let test = ["test", "--workspace", "--no-run"].map(str::to_owned);
    let tested: BTreeSet<String> = (units(&workspace(), &test).into_iter())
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
        let twice: Vec<String> = (units(&dir, &program.cargo_build_args()).into_iter())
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
    }
}
