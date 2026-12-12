//! `cargo xtask tools-reuse <game>`: a game's tool program, built as
//! `cargo shuyi` builds it (the alias in `.cargo/config.toml`) and as the
//! MCP server's `start` builds it (`shuyi.ron`'s `game`), compiles no unit
//! that its `cargo test --workspace` didn't build (ticket 3943).
//!
//! CI's `templates` job runs it on each game `shuyi new` makes, right after
//! the game's tests. A new game's crate dev-depends on itself with the
//! `tools` feature, so its test build already has every unit its tools
//! need, with the same features: built from the package with `-p`, the
//! tools compile nothing (0 of 192 units on a grid game, 2026-12-12). A
//! template that loses this, or a stage whose crate the tests build with
//! other features, compiles the shared crates twice, as the engine's
//! hello-grid did before 3932 gave `shuyi.ron` its `workspace` field.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::Value;

/// One unit cargo built or found built: its package, target, kind and
/// features, and the files it made. Most files' names carry the unit's
/// hash; a program's copy (`examples/tools`) doesn't, so a unit is matched
/// by its label and a file together.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unit {
    /// `<package id> <target> <kind> [<features>]`: who it is.
    pub label: String,
    /// The files it made, with `/` separators.
    pub files: Vec<String>,
    /// Whether this build compiled it.
    pub compiled: bool,
}

/// The units of cargo's `--message-format json` output.
pub fn units(json: &str) -> Vec<Unit> {
    let unit = |message: Value| {
        let label = format!(
            "{} {} {} [{}]",
            message["package_id"].as_str().unwrap_or("?"),
            message["target"]["name"].as_str().unwrap_or("?"),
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
        Unit {
            label,
            files,
            compiled: message["fresh"] == false,
        }
    };
    (json.lines())
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|message| message["reason"] == "compiler-artifact")
        .map(unit)
        .collect()
}

/// The `cargo build` arguments of the `cargo shuyi` alias in a game's
/// `.cargo/config.toml` (`run <args> --`), or why there are none.
pub fn alias_build_args(config: &str) -> Result<Vec<String>, String> {
    let table: toml::Table = config.parse().map_err(|e| format!("{e}"))?;
    let alias = (table.get("alias").and_then(|alias| alias.get("shuyi")))
        .ok_or("it has no `shuyi` alias")?;
    let words: Vec<String> = match alias {
        toml::Value::String(line) => line.split_whitespace().map(str::to_owned).collect(),
        toml::Value::Array(words) => (words.iter())
            .map(|word| {
                word.as_str()
                    .map(str::to_owned)
                    .ok_or("a word that isn't text")
            })
            .collect::<Result<_, _>>()?,
        _ => return Err("its `shuyi` alias is neither text nor a list".to_owned()),
    };
    let Some(rest) = words.strip_prefix(&["run".to_owned()]) else {
        return Err(format!("its `shuyi` alias isn't `run …`: {words:?}"));
    };
    // The program's own arguments, after `--`, aren't cargo's; nor is `-q`
    // a build's choice.
    let cargo = rest.split(|word| word == "--").next().unwrap_or_default();
    let mut args = vec!["build".to_owned()];
    args.extend(
        (cargo.iter())
            .filter(|word| !matches!(word.as_str(), "-q" | "--quiet"))
            .cloned(),
    );
    Ok(args)
}

/// What a tools build `name` did wrong after the test build `tested`: each
/// unit it has that the test build hasn't (the same unit, with a file in
/// common: another hash, or other features, is another unit), and each it
/// compiled again.
pub fn compare(name: &str, tested: &[Unit], built: &[Unit]) -> Vec<String> {
    let files: BTreeSet<(&str, &str)> = (tested.iter())
        .flat_map(|unit| (unit.files.iter()).map(|file| (unit.label.as_str(), file.as_str())))
        .collect();
    let mut errors = Vec::new();
    let twice: Vec<&str> = (built.iter())
        .filter(|unit| {
            !(unit.files.iter()).any(|file| files.contains(&(unit.label.as_str(), file.as_str())))
        })
        .map(|unit| unit.label.as_str())
        .collect();
    if !twice.is_empty() {
        errors.push(format!(
            "{name}: {} of its {} units aren't in the test build, which has them with \
             other features or other dependencies:\n  {}",
            twice.len(),
            built.len(),
            twice.join("\n  ")
        ));
    }
    let compiled: Vec<&str> = (built.iter())
        .filter(|unit| unit.compiled)
        .map(|unit| unit.label.as_str())
        .collect();
    if !compiled.is_empty() {
        errors.push(format!(
            "{name}: compiles {} units again:\n  {}",
            compiled.len(),
            compiled.join("\n  ")
        ));
    }
    errors
}

/// Runs cargo with `args` in `dir`, as `shuyi` runs it, and reads its units.
fn cargo_units(dir: &Path, args: &[String]) -> Result<Vec<Unit>, String> {
    let output = shuyi_cli::cargo_command()
        .args(args)
        .arg("--message-format=json")
        .current_dir(dir)
        .output()
        .map_err(|e| format!("cargo {args:?}: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "cargo {args:?} in {}: {}",
            dir.display(),
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    let units = units(&String::from_utf8_lossy(&output.stdout));
    eprintln!(
        "cargo {}: {} units, {} compiled",
        args.join(" "),
        units.len(),
        units.iter().filter(|unit| unit.compiled).count()
    );
    Ok(units)
}

/// Checks the game in `dir`; the errors, none when its tools reuse its
/// test build. Its `cargo test --workspace` has run (this only reads it,
/// with `--locked` as the game's gates run it).
pub fn run(dir: &Path) -> Vec<String> {
    let test = ["test", "--workspace", "--locked", "--no-run"].map(str::to_owned);
    let tested = match cargo_units(dir, &test) {
        Ok(units) => units,
        Err(e) => return vec![e],
    };
    let mut builds = Vec::new();
    let config = dir.join(".cargo/config.toml");
    match std::fs::read_to_string(&config)
        .map_err(|e| e.to_string())
        .and_then(|text| alias_build_args(&text))
    {
        Ok(args) => builds.push(("`cargo shuyi` (the alias)", args)),
        Err(e) => return vec![format!("{}: {e}", config.display())],
    }
    match shuyi_cli::Project::load(dir) {
        Ok(project) => match project.config.game {
            Some(program) => builds.push((
                "shuyi.ron's `game` (the MCP server's start)",
                program.cargo_build_args(),
            )),
            None => return vec![format!("{}: its shuyi.ron names no `game`", dir.display())],
        },
        Err(e) => return vec![format!("{}: {e}", dir.display())],
    }
    let mut errors = Vec::new();
    for (name, mut args) in builds {
        args.push("--locked".to_owned());
        match cargo_units(dir, &args) {
            Ok(built) => errors.extend(compare(name, &tested, &built)),
            Err(e) => errors.push(e),
        }
    }
    errors
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unit(label: &str, file: &str, compiled: bool) -> Unit {
        Unit {
            label: label.to_owned(),
            files: vec![file.to_owned()],
            compiled,
        }
    }

    #[test]
    fn the_alias_becomes_a_build_of_the_same_program() {
        let config = "[alias]\nshuyi = \"run -q -p demo --example tools --features tools --\"\n";
        assert_eq!(
            alias_build_args(config).unwrap(),
            [
                "build",
                "-p",
                "demo",
                "--example",
                "tools",
                "--features",
                "tools"
            ]
        );
        let listed =
            "[alias]\nshuyi = [\"run\", \"--quiet\", \"--example\", \"tools\", \"--\", \"-x\"]\n";
        assert_eq!(
            alias_build_args(listed).unwrap(),
            ["build", "--example", "tools"]
        );
        assert!(alias_build_args("[alias]\nshuyi = \"build\"\n").is_err());
        assert!(alias_build_args("[alias]\n").is_err());
    }

    #[test]
    fn the_template_alias_reads() {
        let config = include_str!("../../../templates/shuyi-default/base/.cargo/config.toml");
        let args = alias_build_args(config).unwrap();
        assert_eq!(args[..2], ["build", "-p"], "{args:?}");
        assert!(
            args.windows(2).any(|pair| pair == ["--example", "tools"]),
            "{args:?}"
        );
    }

    #[test]
    fn units_read_cargos_messages() {
        let json = concat!(
            "{\"reason\":\"compiler-artifact\",\"package_id\":\"a 1.0\",\"target\":{\"kind\":[\"lib\"],\"name\":\"a\"},",
            "\"features\":[\"x\"],\"filenames\":[\"C:\\\\t\\\\liba-1.rlib\"],\"fresh\":false}\n",
            "{\"reason\":\"build-finished\",\"success\":true}\n",
            "not json\n",
        );
        assert_eq!(
            units(json),
            [unit("a 1.0 a lib [x]", "C:/t/liba-1.rlib", true)]
        );
    }

    #[test]
    fn a_build_passes_only_on_the_test_builds_units_as_they_were() {
        let tested = [
            unit("a lib []", "liba-1.rlib", true),
            unit("b lib []", "libb-1.rlib", true),
        ];
        let reused = compare("tools", &tested, &[unit("a lib []", "liba-1.rlib", false)]);
        assert_eq!(reused, Vec::<String>::new());
        // Other features: another hash, another file.
        let other = compare("tools", &tested, &[unit("a lib [x]", "liba-2.rlib", false)]);
        assert_eq!(other.len(), 1, "{other:?}");
        assert!(
            other[0].contains("a lib [x]") && other[0].contains("1 of its 1 units"),
            "{other:?}"
        );
        // The same file compiled again (its inputs changed).
        let again = compare("tools", &tested, &[unit("b lib []", "libb-1.rlib", true)]);
        assert_eq!(again.len(), 1, "{again:?}");
        assert!(again[0].contains("compiles 1 units again"), "{again:?}");
        // A program's copy has no hash in its name: the same file, built
        // fresh earlier with other features, is still another unit.
        let tested = [unit("d tools example []", "examples/tools", true)];
        let copy = compare(
            "tools",
            &tested,
            &[unit("d tools example [x]", "examples/tools", false)],
        );
        assert_eq!(copy.len(), 1, "{copy:?}");
        assert!(copy[0].contains("d tools example [x]"), "{copy:?}");
    }
}
