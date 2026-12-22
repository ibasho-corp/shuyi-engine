//! `cargo xtask docs-rs [<crate>...]`: each engine crate documented as
//! docs.rs will document it (ticket 2872).
//!
//! docs.rs builds one crate as the root of its own build, offline, on a
//! nightly, with the features and `rustdoc-args` of its manifest's
//! `[package.metadata.docs.rs]`. So this copies the workspace's files to
//! [`TREE`], drops the root's `[patch.crates-io]`, and makes each crate's
//! copy the root of a workspace of its own: its manifest with the root's
//! `[workspace]` tables added, their paths from the crate's folder, and the
//! repository's `Cargo.lock` beside it. Then, crate by crate, `cargo fetch`
//! and `cargo +<NIGHTLY> rustdoc --lib --offline --locked` with its features,
//! `--cfg docsrs` and `-D warnings`, in one target folder ([`TARGET`]).
//! After `shuyi-platform` it checks that `Harness`'s page carries the label
//! of the `harness` feature.
//!
//! A feature of [`LEFT_OUT`] is emptied in its crate's copy, and the optional
//! dependencies only it names are removed: the feature stays declared, so its
//! `cfg` is no unknown one.
//!
//! `--features-flag` prints instead one `--features` value for the whole
//! workspace (`shuyi-core/std,…`), every crate's docs.rs list, which the
//! website's `/api/` is built with (`pages.yml`).
//!
//! The lists themselves are `API_CRATES`'s ([`mod@crate::api`]): a test holds
//! each manifest's to its crate's entry.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use toml_edit::{Array, DocumentMut, Item, Table, Value};

use crate::api::{API_CRATES, NIGHTLY, Runner};

/// Where the workspace is copied, under the repository's root.
pub const TREE: &str = "target/docs-rs/tree";
/// The one target folder every crate is documented in.
pub const TARGET: &str = "target/docs-rs/target";

/// What each manifest's docs.rs table gives rustdoc.
#[cfg(test)]
pub const RUSTDOC_ARGS: &[&str] = &["--cfg", "docsrs"];
/// The one target docs.rs builds each crate for.
#[cfg(test)]
pub const TARGETS: &[&str] = &["x86_64-unknown-linux-gnu"];

/// Each feature a crate's copy leaves out, with why: its crate, the feature,
/// the reason. The API check leaves out the same (`api/tests.rs`).
pub const LEFT_OUT: &[(&str, &str, &str)] = &[
    (
        "shuyi-app",
        "in-house-sound",
        "its optional dependencies bring CPAL beside quad-snd: only the root's patch allows both",
    ),
    (
        "shuyi",
        "in-house-sound",
        "it turns on `shuyi-app`'s, whose dependencies only the root's patch allows",
    ),
];

/// The crate whose page is checked for a label, the page, and the feature.
const LABELLED: (&str, &str, &str) = (
    "shuyi-platform",
    "shuyi_platform/harness/struct.Harness.html",
    "harness",
);

/// `cargo xtask docs-rs`'s options.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Options {
    /// The crates to document, or every crate of `API_CRATES`.
    pub crates: Vec<String>,
    /// `--features-flag`: print the workspace's `--features` value instead.
    pub features_flag: bool,
}

impl Options {
    /// The options in `args`, or `None` on anything else.
    pub fn parse(args: &[String]) -> Option<Self> {
        let mut options = Self::default();
        for arg in args {
            match arg.as_str() {
                "--features-flag" => options.features_flag = true,
                flag if flag.starts_with('-') => return None,
                name => options.crates.push(name.to_owned()),
            }
        }
        (!options.features_flag || options.crates.is_empty()).then_some(options)
    }
}

/// A manifest's `[package.metadata.docs.rs]`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DocsRs {
    pub features: Vec<String>,
    pub rustdoc_args: Vec<String>,
    pub targets: Vec<String>,
    /// `no-default-features = true`: docs.rs builds the list alone, without
    /// the crate's default features (ADR-0203).
    pub no_default_features: bool,
}

/// The docs.rs table of `manifest`, or `None` if it has none.
pub fn table(manifest: &str) -> Result<Option<DocsRs>, String> {
    let doc: DocumentMut = manifest.parse().map_err(|e| format!("{e}"))?;
    let Some(table) = doc
        .get("package")
        .and_then(|package| package.get("metadata"))
        .and_then(|metadata| metadata.get("docs"))
        .and_then(|docs| docs.get("rs"))
    else {
        return Ok(None);
    };
    let strings = |key: &str| -> Result<Vec<String>, String> {
        let Some(item) = table.get(key) else {
            return Ok(Vec::new());
        };
        let array = item
            .as_array()
            .ok_or_else(|| format!("`{key}` is no array"))?;
        array
            .iter()
            .map(|value| {
                value
                    .as_str()
                    .map(str::to_owned)
                    .ok_or_else(|| format!("`{key}` holds what is no string"))
            })
            .collect()
    };
    let no_default_features = match table.get("no-default-features") {
        None => false,
        Some(item) => item
            .as_bool()
            .ok_or("`no-default-features` is no boolean")?,
    };
    Ok(Some(DocsRs {
        features: strings("features")?,
        rustdoc_args: strings("rustdoc-args")?,
        targets: strings("targets")?,
        no_default_features,
    }))
}

/// The one `--features` value of `lists`, each crate's features named with
/// its crate (`shuyi-core/std`), in their order.
pub fn features_flag(lists: &[(String, Vec<String>)]) -> String {
    lists
        .iter()
        .flat_map(|(krate, features)| features.iter().map(move |f| format!("{krate}/{f}")))
        .collect::<Vec<_>>()
        .join(",")
}

/// The root manifest without its `[patch.crates-io]`.
pub fn without_patch(root_manifest: &str) -> Result<String, String> {
    let mut doc: DocumentMut = root_manifest
        .parse()
        .map_err(|e| format!("Cargo.toml: {e}"))?;
    if let Some(patch) = doc.get_mut("patch").and_then(Item::as_table_like_mut) {
        patch.remove("crates-io");
        if patch.is_empty() {
            doc.remove("patch");
        }
    }
    Ok(doc.to_string())
}

/// `manifest`, of the crate in `folder` (from the root, `crates/app`), as the
/// root of a workspace of its own: the root's `[workspace]` tables but its
/// members, each dependency's path from `folder`. Each feature of
/// `left_out` is emptied, and the optional dependencies only it names go.
pub fn own_root(
    manifest: &str,
    root_manifest: &str,
    folder: &str,
    left_out: &[&str],
) -> Result<String, String> {
    let root: DocumentMut = root_manifest
        .parse()
        .map_err(|e| format!("Cargo.toml: {e}"))?;
    let mut doc: DocumentMut = manifest
        .parse()
        .map_err(|e| format!("{folder}/Cargo.toml: {e}"))?;
    let mut workspace = root
        .get("workspace")
        .and_then(Item::as_table)
        .cloned()
        .ok_or("Cargo.toml has no `[workspace]`")?;
    workspace.remove("members");
    workspace.remove("exclude");
    workspace.remove("default-members");
    let up = "../".repeat(folder.split('/').filter(|part| !part.is_empty()).count());
    if let Some(dependencies) = workspace
        .get_mut("dependencies")
        .and_then(Item::as_table_like_mut)
    {
        for (_, dependency) in dependencies.iter_mut() {
            let Some(path) = dependency
                .as_table_like_mut()
                .and_then(|table| table.get_mut("path"))
            else {
                continue;
            };
            if let Some(from_root) = path.as_str() {
                *path = toml_edit::value(format!("{up}{from_root}"));
            }
        }
    }
    doc.insert("workspace", Item::Table(workspace));
    for feature in left_out {
        leave_out(&mut doc, feature).map_err(|e| format!("{folder}/Cargo.toml: {e}"))?;
    }
    Ok(doc.to_string())
}

/// Empties `feature`, and removes the optional dependencies it alone names
/// (`dep:<name>`) from every table of normal dependencies.
fn leave_out(doc: &mut DocumentMut, feature: &str) -> Result<(), String> {
    let features = doc
        .get_mut("features")
        .and_then(Item::as_table_mut)
        .ok_or_else(|| format!("no `[features]` to leave `{feature}` out of"))?;
    let named = |list: &Item| -> Vec<String> {
        list.as_array()
            .into_iter()
            .flat_map(Array::iter)
            .filter_map(Value::as_str)
            .filter_map(|word| word.strip_prefix("dep:"))
            .map(str::to_owned)
            .collect()
    };
    let own = named(
        features
            .get(feature)
            .ok_or_else(|| format!("no feature `{feature}`"))?,
    );
    let elsewhere: Vec<String> = features
        .iter()
        .filter(|(name, _)| *name != feature)
        .flat_map(|(_, list)| named(list))
        .collect();
    features.insert(feature, toml_edit::value(Array::new()));
    let gone: Vec<&String> = own.iter().filter(|dep| !elsewhere.contains(dep)).collect();
    let mut tables: Vec<&mut Table> = Vec::new();
    let (plain, targets) = {
        let root = doc.as_table_mut();
        let mut plain = None;
        let mut targets = None;
        for (key, item) in root.iter_mut() {
            match key.get() {
                "dependencies" => plain = item.as_table_mut(),
                "target" => targets = item.as_table_mut(),
                _ => {}
            }
        }
        (plain, targets)
    };
    tables.extend(plain);
    if let Some(targets) = targets {
        for (_, target) in targets.iter_mut() {
            if let Some(dependencies) = target
                .as_table_mut()
                .and_then(|target| target.get_mut("dependencies"))
                .and_then(Item::as_table_mut)
            {
                tables.push(dependencies);
            }
        }
    }
    for table in tables {
        for dep in &gone {
            let optional = table
                .get(dep.as_str())
                .and_then(Item::as_table_like)
                .and_then(|entry| entry.get("optional"))
                .and_then(Item::as_bool)
                == Some(true);
            if optional {
                table.remove(dep.as_str());
            }
        }
    }
    Ok(())
}

/// Whether `html` has a label of the crate feature `feature`, in either
/// number ("crate feature" or "crate features").
pub fn has_label(html: &str, feature: &str) -> bool {
    let code = format!("<code>{feature}</code>");
    html.match_indices("stab portability").any(|(at, _)| {
        let rest = &html[at..];
        let end = rest.find("</div>").unwrap_or(rest.len());
        let label = &rest[..end];
        label.contains("crate feature") && label.contains(&code)
    })
}

/// Rustdoc's first error in `stderr`: from its first `error` line up to the
/// next blank line, or the end of what it printed if it wrote none.
pub fn first_error(stderr: &str) -> String {
    let lines: Vec<&str> = stderr.lines().collect();
    let Some(start) = lines.iter().position(|line| line.starts_with("error")) else {
        let tail = lines.len().saturating_sub(20);
        return lines[tail..].join("\n");
    };
    lines[start..]
        .iter()
        .take_while(|line| !line.trim().is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join("\n")
}

/// Every crate's folder under `root`, from the root (`crates/app`), by name.
fn folders(root: &Path) -> Result<BTreeMap<String, String>, String> {
    let mut folders = BTreeMap::new();
    let crates = root.join("crates");
    let entries = fs::read_dir(&crates).map_err(|e| format!("{}: {e}", crates.display()))?;
    for entry in entries.flatten() {
        let Ok(text) = fs::read_to_string(entry.path().join("Cargo.toml")) else {
            continue;
        };
        let doc: DocumentMut = text.parse().map_err(|e| format!("{e}"))?;
        if let Some(name) = doc
            .get("package")
            .and_then(|package| package.get("name"))
            .and_then(Item::as_str)
        {
            let folder = format!("crates/{}", entry.file_name().to_string_lossy());
            folders.insert(name.to_owned(), folder);
        }
    }
    Ok(folders)
}

/// Each crate of `API_CRATES` named by `wanted` (every one if it is empty),
/// its folder and its docs.rs table, read under `root`.
fn chosen(root: &Path, wanted: &[String]) -> Result<Vec<(String, String, DocsRs)>, String> {
    let folders = folders(root)?;
    if let Some(unknown) = wanted
        .iter()
        .find(|name| !API_CRATES.iter().any(|krate| krate.name == name.as_str()))
    {
        return Err(format!("`{unknown}` is no crate of `API_CRATES`"));
    }
    let mut chosen = Vec::new();
    for krate in API_CRATES {
        if !wanted.is_empty() && !wanted.iter().any(|name| name == krate.name) {
            continue;
        }
        let folder = folders
            .get(krate.name)
            .ok_or_else(|| format!("`{}` has no folder under crates/", krate.name))?;
        let path = root.join(folder).join("Cargo.toml");
        let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let table = table(&text)
            .map_err(|e| format!("{folder}/Cargo.toml: {e}"))?
            .ok_or_else(|| format!("{folder}/Cargo.toml has no `[package.metadata.docs.rs]`"))?;
        chosen.push((krate.name.to_owned(), folder.clone(), table));
    }
    Ok(chosen)
}

/// The workspace's `--features` value: every crate's docs.rs list.
pub fn workspace_features(root: &Path) -> Result<String, String> {
    let lists: Vec<(String, Vec<String>)> = chosen(root, &[])?
        .into_iter()
        .map(|(name, _, table)| (name, table.features))
        .collect();
    Ok(features_flag(&lists))
}

/// Copies the files `git` lists (tracked, and untracked but not ignored)
/// from `root` to `tree`, which starts empty.
fn copy_tree(root: &Path, tree: &Path, runner: &dyn Runner) -> Result<(), String> {
    let listed = runner.run(
        root,
        "git",
        &[
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ],
    )?;
    if !listed.ok {
        return Err(format!("git ls-files: {}", listed.stderr.trim()));
    }
    if tree.exists() {
        fs::remove_dir_all(tree).map_err(|e| format!("{}: {e}", tree.display()))?;
    }
    for file in listed.stdout.split('\0').filter(|file| !file.is_empty()) {
        let from = root.join(file);
        // A tracked file deleted in the working tree is no file to copy.
        if !from.is_file() {
            continue;
        }
        let to = tree.join(file);
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        fs::copy(&from, &to).map_err(|e| format!("{file}: {e}"))?;
    }
    Ok(())
}

/// Makes the copy under `tree` ready: the root without its patch, and each
/// crate of `API_CRATES` the root of its own workspace, the lockfile beside
/// it. Every crate, not only those documented: a path dependency reads its
/// inherited fields from its own tables, as a published one has them.
fn prepare(tree: &Path) -> Result<(), String> {
    let root_path = tree.join("Cargo.toml");
    let root_manifest =
        fs::read_to_string(&root_path).map_err(|e| format!("{}: {e}", root_path.display()))?;
    let lock = tree.join("Cargo.lock");
    let folders = folders(tree)?;
    for krate in API_CRATES {
        let Some(folder) = folders.get(krate.name) else {
            continue;
        };
        let path = tree.join(folder).join("Cargo.toml");
        let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let left_out: Vec<&str> = LEFT_OUT
            .iter()
            .filter(|(name, _, _)| *name == krate.name)
            .map(|(_, feature, _)| *feature)
            .collect();
        let own = own_root(&text, &root_manifest, folder, &left_out)?;
        fs::write(&path, own).map_err(|e| format!("{}: {e}", path.display()))?;
        let beside = tree.join(folder).join("Cargo.lock");
        fs::copy(&lock, &beside).map_err(|e| format!("{}: {e}", beside.display()))?;
    }
    fs::write(&root_path, without_patch(&root_manifest)?)
        .map_err(|e| format!("{}: {e}", root_path.display()))
}

/// Documents each crate `wanted` names (every crate of `API_CRATES` if none)
/// as docs.rs will: what is wrong, if anything.
pub fn run(root: &Path, wanted: &[String], runner: &dyn Runner) -> Vec<String> {
    let crates = match chosen(root, wanted) {
        Ok(crates) => crates,
        Err(e) => return vec![e],
    };
    let tree = root.join(TREE);
    if let Err(e) = copy_tree(root, &tree, runner).and_then(|()| prepare(&tree)) {
        return vec![e];
    }
    let target: PathBuf = root.join(TARGET);
    let target = target.to_string_lossy().into_owned();
    let toolchain = format!("+{NIGHTLY}");
    let mut errors = Vec::new();
    for (name, folder, table) in &crates {
        let dir = tree.join(folder);
        eprintln!("docs-rs: {name}");
        let mut flags = table.rustdoc_args.join(" ");
        flags.push_str(" -D warnings");
        let env = [
            ("CARGO_TARGET_DIR", target.as_str()),
            ("RUSTDOCFLAGS", flags.as_str()),
            ("RUSTFLAGS", ""),
        ];
        let fetched = runner.run_with_env(&dir, "cargo", &[&toolchain, "fetch"], &env);
        match fetched {
            Ok(ran) if ran.ok => {}
            Ok(ran) => {
                errors.push(format!(
                    "{name}: cargo fetch failed:\n{}",
                    first_error(&ran.stderr)
                ));
                continue;
            }
            Err(e) => {
                errors.push(format!("{name}: {e}"));
                continue;
            }
        }
        let features = table.features.join(",");
        let mut args = vec![
            toolchain.as_str(),
            "rustdoc",
            "--lib",
            "--offline",
            "--locked",
        ];
        if table.no_default_features {
            args.push("--no-default-features");
        }
        if !features.is_empty() {
            args.extend(["--features", features.as_str()]);
        }
        match runner.run_with_env(&dir, "cargo", &args, &env) {
            Ok(ran) if ran.ok => {}
            Ok(ran) => {
                errors.push(format!(
                    "{name}: rustdoc failed as docs.rs would:\n{}",
                    first_error(&ran.stderr)
                ));
                continue;
            }
            Err(e) => {
                errors.push(format!("{name}: {e}"));
                continue;
            }
        }
        let (labelled, page, feature) = LABELLED;
        if name == labelled {
            let path = Path::new(&target).join("doc").join(page);
            match fs::read_to_string(&path) {
                Ok(html) if has_label(&html, feature) => {
                    eprintln!("docs-rs: {page} carries the `{feature}` label");
                }
                Ok(_) => errors.push(format!(
                    "{name}: {page} has no label naming the `{feature}` feature: is \
                     `#![cfg_attr(docsrs, feature(doc_cfg))]` in its crate root?"
                )),
                Err(e) => errors.push(format!("{name}: {}: {e}", path.display())),
            }
        }
    }
    errors
}

#[cfg(test)]
mod tests;
