//! `add rules`: the fenced rules crate, `crates/rules`, for a game that has
//! none. The fence's files are the template's grid part's, as this `shuyi`
//! embeds them, so there is one copy of each; only `lib.rs` is its own.
//! Everything is worked out before the first write, so a game that is
//! refused is left as it was.

use std::fs;
use std::path::Path;
use std::process::Command;

use toml_edit::{Array, DocumentMut, InlineTable, Item, Table, TableLike, Value};

use super::AddOutput;
use crate::contract::codes;
use crate::project::{Config, FILE};
use crate::template::{self, Answers, Fill};

/// The name `add` takes in place of a module's.
pub(super) const NAME: &str = "rules";

/// The grid part's rules crate, in the built-in template.
const PART: &str = "stages/top-down-grid/crates/rules";

/// The starting `lib.rs`.
const LIB: &str = include_str!("rules-lib.rs.tmpl");

/// Where the grid part's notes for agents stop being about the fence and starts
/// being about its stage.
const STAGE_TEXT: &str = "\n`Stage` is the scene's data";

/// A refusal or failure.
type Failure = (codes::Code, String);

/// A file of the grid part's rules crate, as text.
fn part(name: &str) -> Result<String, Failure> {
    let path = format!("{PART}/{name}");
    template::built_in_file(&path)
        .map(|bytes| String::from_utf8_lossy(bytes).into_owned())
        .ok_or_else(|| (codes::FILE, format!("the built-in template has no {path}")))
}

fn read(path: &Path) -> Result<String, Failure> {
    fs::read_to_string(path).map_err(|e| (codes::FILE, format!("{}: {e}", path.display())))
}

fn write(path: &Path, text: &str) -> Result<(), Failure> {
    let failed = |e: std::io::Error| (codes::FILE, format!("{}: {e}", path.display()));
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(failed)?;
    }
    fs::write(path, text).map_err(failed)
}

fn manifest(path: &Path) -> Result<DocumentMut, Failure> {
    read(path)?
        .parse()
        .map_err(|e| (codes::FILE, format!("{}: {e}", path.display())))
}

/// Why this command can't add to a game laid out as this one is.
fn laid_out(what: &str) -> Failure {
    (
        codes::PROJECT_FILE,
        format!(
            "{what}: `add rules` writes into the layout `shuyi new` makes (a workspace holding \
             crates/game, with [workspace.package], [workspace.lints] and the engine in \
             [workspace.dependencies]); nothing was changed"
        ),
    )
}

/// What `add rules` answers when `written` is what it wrote.
fn output(written: Vec<String>) -> AddOutput {
    AddOutput {
        module: NAME.to_owned(),
        feature: String::new(),
        changed: !written.is_empty(),
        skill: None,
        about: "crates/rules: the game's rules, pure and deterministic over TurnRules, fenced by \
                clippy and a layers test (crates/rules/AGENTS.md)."
            .to_owned(),
        alternatives_on: Vec::new(),
        beside: None,
        install: None,
        formats: None,
        written,
    }
}

/// The workspace's members, if `crates/game` is among them.
fn members(root: &DocumentMut) -> Option<Vec<String>> {
    let members: Vec<String> = root
        .get("workspace")?
        .get("members")?
        .as_array()?
        .iter()
        .filter_map(|m| m.as_str().map(str::to_owned))
        .collect();
    members
        .iter()
        .any(|m| m == "crates/*" || m == "crates/game")
        .then_some(members)
}

/// The dependency on the engine's crate `krate`, from where the game takes
/// `shuyi`.
fn engine_crate(shuyi: &Item, krate: &str) -> Option<Item> {
    let mut table = InlineTable::new();
    if let Some(version) = shuyi.as_str() {
        table.insert("version", Value::from(version));
    }
    if let Some(from) = shuyi.as_table_like() {
        for key in ["version", "git", "rev", "branch", "tag", "registry"] {
            if let Some(value) = from.get(key).and_then(Item::as_str) {
                table.insert(key, Value::from(value));
            }
        }
        if let Some(path) = from.get("path").and_then(Item::as_str) {
            let beside = Path::new(path).parent()?.join(krate);
            table.insert(
                "path",
                Value::from(beside.to_string_lossy().replace('\\', "/")),
            );
        }
    }
    (!table.is_empty()).then(|| Item::Value(Value::InlineTable(table)))
}

/// The root `Cargo.toml` with `crates/rules` a member and every dependency
/// the rules crate takes from the workspace.
fn workspace(mut root: DocumentMut, rules_manifest: &str) -> Result<String, Failure> {
    let members = members(&root).ok_or_else(|| laid_out("the workspace has no crates/game"))?;
    for table in ["package", "lints"] {
        if root.get("workspace").and_then(|w| w.get(table)).is_none() {
            return Err(laid_out(&format!("Cargo.toml has no [workspace.{table}]")));
        }
    }
    let shuyi = root
        .get("workspace")
        .and_then(|w| w.get("dependencies"))
        .and_then(|d| d.get("shuyi"))
        .cloned()
        .ok_or_else(|| laid_out("[workspace.dependencies] has no `shuyi`"))?;
    let grid: DocumentMut = template::built_in_file("stages/top-down-grid/Cargo.toml.tmpl")
        .and_then(|bytes| std::str::from_utf8(bytes).ok())
        .and_then(|text| text.parse().ok())
        .ok_or_else(|| (codes::FILE, "the grid part has no Cargo.toml".to_owned()))?;
    let rules: DocumentMut = rules_manifest
        .parse()
        .map_err(|e| (codes::FILE, format!("the grid part's rules: {e}")))?;
    if !members
        .iter()
        .any(|m| m == "crates/*" || m == "crates/rules")
        && let Some(list) = root["workspace"]["members"].as_array_mut()
    {
        list.push("crates/rules");
    }
    let dependencies = root["workspace"]["dependencies"]
        .as_table_like_mut()
        .ok_or_else(|| laid_out("[workspace.dependencies] is no table"))?;
    let wanted = rules.get("dependencies").and_then(Item::as_table_like);
    for (name, _) in wanted.into_iter().flat_map(TableLike::iter) {
        if dependencies.contains_key(name) {
            continue;
        }
        let item = match name.strip_prefix("shuyi-") {
            Some(krate) => engine_crate(&shuyi, krate),
            None => grid
                .get("workspace")
                .and_then(|w| w.get("dependencies"))
                .and_then(|d| d.get(name))
                .cloned(),
        };
        let item = item.ok_or_else(|| laid_out(&format!("no source for `{name}`")))?;
        dependencies.insert(name, item);
    }
    Ok(root.to_string())
}

/// The game crate's `Cargo.toml` depending on the rules `package`, its
/// `tools` feature turning their shapes on.
fn game_crate(mut game: DocumentMut, package: &str) -> Result<String, Failure> {
    let dependencies = game
        .entry("dependencies")
        .or_insert(Item::Table(Table::new()))
        .as_table_like_mut()
        .ok_or_else(|| laid_out("crates/game's [dependencies] is no table"))?;
    if dependencies.contains_key(NAME) {
        return Err(laid_out(
            "crates/game already has a dependency called `rules`",
        ));
    }
    let mut entry = InlineTable::new();
    entry.insert("package", Value::from(package));
    entry.insert("path", Value::from("../rules"));
    dependencies.insert(NAME, Item::Value(Value::InlineTable(entry)));
    let tools = game
        .get_mut("features")
        .and_then(|f| f.as_table_like_mut())
        .and_then(|f| f.get_mut("tools"))
        .and_then(Item::as_array_mut);
    if let Some(tools) = tools {
        let mut features: Array = tools.clone();
        features.push("rules/schema");
        *tools = features;
    }
    Ok(game.to_string())
}

/// The line that has the game crate's library name its new dependency, so
/// cargo doesn't call it unused before a screen calls the rules.
const NAMED: &str = "// The rules (`crates/rules`), which a screen calls as `rules::`.\n\
                     use ::rules as _;\n";

/// The game crate's `lib.rs` with [`NAMED`] before its first item, after
/// its inner docs and attributes.
fn named(lib: &str) -> String {
    let at = lib
        .split_inclusive('\n')
        .scan(0, |at, line| {
            let start = *at;
            *at += line.len();
            Some((start, line))
        })
        .find(|(_, line)| {
            ["use ", "pub ", "mod ", "#[", "///"]
                .iter()
                .any(|item| line.starts_with(item))
        })
        .map_or(lib.len(), |(at, _)| at);
    let (head, rest) = lib.split_at(at);
    let gap = if head.is_empty() || head.ends_with("\n\n") {
        ""
    } else {
        "\n"
    };
    let after = if rest.is_empty() { "" } else { "\n" };
    format!("{head}{gap}{NAMED}{after}{rest}")
}

/// Refuses a git checkout with changes not committed, so what the command
/// writes can be told apart and undone. A folder git doesn't hold passes,
/// with a limit that says so.
fn committed(game: &Path, limits: &mut Vec<String>) -> Result<(), Failure> {
    let status = Command::new("git")
        .args(["status", "--porcelain", "--", "."])
        .current_dir(game)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .output();
    match status {
        Ok(out) if out.status.success() && out.stdout.is_empty() => Ok(()),
        Ok(out) if out.status.success() => Err((
            codes::FILE,
            "the game has changes not committed: commit or stash them, then run `add rules` \
             again; nothing was changed"
                .to_owned(),
        )),
        _ => {
            limits.push(
                "git didn't answer for this folder, so uncommitted changes weren't checked"
                    .to_owned(),
            );
            Ok(())
        }
    }
}

/// Whether the `crates/rules` of `game` is a fenced rules crate already
/// wired in: named by `shuyi.ron`'s `rules`, with its fence's files, and
/// the game crate's `rules`.
fn wired(game: &Path, config: &Config) -> bool {
    let dir = game.join("crates/rules");
    let package = manifest(&dir.join("Cargo.toml")).ok().and_then(|doc| {
        let name = doc.get("package")?.get("name")?.as_str()?;
        Some(name.to_owned())
    });
    let used = manifest(&game.join("crates/game/Cargo.toml"))
        .is_ok_and(|doc| doc.get("dependencies").and_then(|d| d.get(NAME)).is_some());
    package.is_some_and(|package| config.rules.contains(&package))
        && used
        && dir.join("clippy.toml").is_file()
        && dir.join("tests/layers.rs").is_file()
}

/// `add rules` on the game at `game`.
pub(super) fn add(game: &Path) -> Result<(AddOutput, Vec<String>), Failure> {
    let project = game.join(FILE);
    let project_text = read(&project)?;
    let config =
        Config::parse(&project_text).map_err(|e| (codes::PROJECT_FILE, format!("{FILE}: {e}")))?;
    let dir = game.join("crates/rules");
    if dir.exists() {
        if wired(game, &config) {
            return Ok((
                output(Vec::new()),
                vec![
                    "crates/rules was there already: nothing was read in it but its wiring".into(),
                ],
            ));
        }
        return Err((
            codes::FILE,
            "crates/rules is there already, and it isn't the fenced crate `add rules` writes: it \
             was left as it was, and nothing was changed"
                .to_owned(),
        ));
    }
    let root = manifest(&game.join("Cargo.toml"))?;
    let game_manifest = game.join("crates/game/Cargo.toml");
    if !game_manifest.is_file() {
        return Err(laid_out("there is no crates/game/Cargo.toml"));
    }
    let game_doc = manifest(&game_manifest)?;
    let crate_name = game_doc
        .get("package")
        .and_then(|p| p.get("name"))
        .and_then(Item::as_str)
        .ok_or_else(|| laid_out("crates/game has no package name"))?
        .to_owned();
    let package = format!("{crate_name}-rules");

    let mut fill = Fill::default();
    fill.name.clone_from(&crate_name);
    fill.crate_name = crate_name;
    let rules_manifest = template::fill(
        "Cargo.toml.tmpl",
        &part("Cargo.toml.tmpl")?,
        &fill,
        &Answers::default(),
    )
    .map_err(|e| (codes::FILE, e.to_string()))?;
    let agents = part("AGENTS.md")?;
    let agents = agents
        .split_once(STAGE_TEXT)
        .map_or(agents.as_str(), |(fence, _)| fence);
    let shuyi_ron = template::ron_merge::merge(
        &project_text,
        &format!("(\n    rules: \"{package}\",\n    check_keys: (\n        rust: [\"crates/rules/src\"],\n    ),\n)\n"),
    )
    .map_err(|(at, why)| laid_out(&format!("{FILE} already says otherwise at `{at}`: {why}")))?;

    let mut files = vec![
        ("crates/rules/Cargo.toml", rules_manifest.clone()),
        ("crates/rules/clippy.toml", part("clippy.toml")?),
        ("crates/rules/tests/layers.rs", part("tests/layers.rs")?),
        ("crates/rules/AGENTS.md", agents.to_owned()),
        ("crates/rules/CLAUDE.md", part("CLAUDE.md")?),
        ("crates/rules/src/lib.rs", LIB.to_owned()),
        ("Cargo.toml", workspace(root, &rules_manifest)?),
        ("crates/game/Cargo.toml", game_crate(game_doc, &package)?),
        (FILE, shuyi_ron),
    ];
    let lib = "crates/game/src/lib.rs";
    if game.join(lib).is_file() {
        files.push((lib, named(&read(&game.join(lib))?)));
    }
    let mut limits = vec![
        "no screen plays the rules yet: crates/game depends on them, and calls them when you \
         write it"
            .to_owned(),
    ];
    committed(game, &mut limits)?;
    for (path, text) in &files {
        write(&game.join(path), text)?;
    }
    let written = files.iter().map(|(path, _)| (*path).to_owned()).collect();
    Ok((output(written), limits))
}

#[cfg(test)]
mod tests;
