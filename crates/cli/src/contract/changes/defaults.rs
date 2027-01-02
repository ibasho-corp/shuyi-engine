//! Where a game turns the default features of a crate off without a feature
//! they gained. The engine says each such gain on a
//! `Behaviour:` line of one fixed form (`` default features gain `<feature>` ``,
//! alone or followed by `: <more>`; `tickets/README.md`), which `cargo xtask
//! api` asks for, and this reads the game's `Cargo.toml` files for it.

use std::collections::{BTreeMap, BTreeSet};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use toml_edit::{Document, TableLike};

use super::Line;
use super::walk::Source;

/// A line of the game's `Cargo.toml` that turns a crate's default features
/// off and doesn't name a feature they gained.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
// `#[non_exhaustive]` (ADR-0039, kind 6): an answer's part, which may grow.
#[non_exhaustive]
pub struct DefaultSite {
    /// The `Cargo.toml`, from the game's root, `/`-separated.
    pub file: String,
    /// The 1-based line that holds `default-features = false`.
    pub line: u32,
    /// The engine crate (`shuyi`).
    #[serde(rename = "crate")]
    pub krate: String,
    /// The feature its default features gained.
    pub feature: String,
}

/// The feature `text` (a `Behaviour:` line's, after its crates) says the
/// default features gained. A lost one has no site: a game that names it
/// keeps it. `xtask` has its own reader of the form, and both are tested on
/// the examples of `tickets/README.md`.
pub(super) fn gained(text: &str) -> Option<&str> {
    let rest = text.trim().strip_prefix("default features gain `")?;
    let (feature, more) = rest.split_once('`')?;
    (more.is_empty() || more.starts_with(':')).then_some(feature)
}

/// A dependency on a crate that has its default features off.
struct Off {
    file: String,
    line: u32,
    krate: String,
    /// The features it names, with those a workspace's member adds.
    features: BTreeSet<String>,
}

/// The dependencies of the game's `Cargo.toml` files that have their
/// default features off.
pub(super) struct Dependencies(Vec<Off>);

impl Dependencies {
    /// Reads the `Cargo.toml` files of `sources`. One that isn't TOML has
    /// none: `cargo` says so better.
    pub(super) fn read(sources: &[Source]) -> Self {
        let manifests: Vec<_> = sources
            .iter()
            .filter(|s| s.path.rsplit('/').next() == Some("Cargo.toml"))
            .filter_map(|s| Some((s, Document::parse(s.text.as_str()).ok()?)))
            .collect();
        let mut workspace: BTreeMap<String, Off> = BTreeMap::new();
        for (source, doc) in &manifests {
            let table = doc
                .get("workspace")
                .and_then(|w| w.get("dependencies"))
                .and_then(|d| d.as_table_like());
            for (key, item) in table.into_iter().flat_map(TableLike::iter) {
                if let Some(off) = item.as_table_like().and_then(|t| off(source, key, t)) {
                    workspace.insert(key.to_owned(), off);
                }
            }
        }
        let mut found = Vec::new();
        for (source, doc) in &manifests {
            let root = doc.as_table();
            let targets = root
                .get("target")
                .and_then(|t| t.as_table_like())
                .into_iter()
                .flat_map(TableLike::iter)
                .filter_map(|(_, target)| target.as_table_like());
            let tables = std::iter::once(root as &dyn TableLike)
                .chain(targets)
                .flat_map(TableLike::iter)
                .filter(|(name, _)| name.ends_with("dependencies"))
                .filter_map(|(_, table)| table.as_table_like());
            for (key, item) in tables.flat_map(TableLike::iter) {
                let Some(dependency) = item.as_table_like() else {
                    // A version alone keeps the default features.
                    continue;
                };
                if dependency
                    .get("workspace")
                    .and_then(toml_edit::Item::as_bool)
                    == Some(true)
                {
                    if let Some(shared) = workspace.get_mut(key) {
                        shared.features.extend(features(dependency));
                    }
                } else if let Some(off) = off(source, key, dependency) {
                    found.push(off);
                }
            }
        }
        found.extend(workspace.into_values());
        found.sort_by(|a, b| (&a.file, a.line).cmp(&(&b.file, b.line)));
        Self(found)
    }

    /// The sites of `lines`, an entry's `Behaviour:` lines: each dependency
    /// on a crate a line names that lacks the feature it says was gained,
    /// by file and line.
    pub(super) fn sites(&self, lines: &[Line]) -> Vec<DefaultSite> {
        let gains: Vec<(Vec<&str>, &str)> = lines
            .iter()
            .filter_map(|line| {
                let crates = line.crates.iter().map(|c| c.trim_matches('`')).collect();
                Some((crates, gained(&line.text)?))
            })
            .collect();
        let mut sites = Vec::new();
        for off in &self.0 {
            let mut said = BTreeSet::new();
            for (crates, feature) in &gains {
                if crates.contains(&off.krate.as_str())
                    && !off.features.contains(*feature)
                    && said.insert(*feature)
                {
                    sites.push(DefaultSite {
                        file: off.file.clone(),
                        line: off.line,
                        krate: off.krate.clone(),
                        feature: (*feature).to_owned(),
                    });
                }
            }
        }
        sites
    }
}

/// The features `dependency` names.
fn features(dependency: &dyn TableLike) -> impl Iterator<Item = String> {
    dependency
        .get("features")
        .and_then(|f| f.as_array())
        .into_iter()
        .flatten()
        .filter_map(|f| f.as_str().map(str::to_owned))
}

/// `dependency`, named `key` in `source`, if its default features are off.
fn off(source: &Source, key: &str, dependency: &dyn TableLike) -> Option<Off> {
    let default = dependency.get("default-features")?;
    if default.as_bool() != Some(false) {
        return None;
    }
    let before = source.text.get(..default.span()?.start)?;
    Some(Off {
        file: source.path.clone(),
        line: u32::try_from(before.matches('\n').count() + 1).unwrap_or(u32::MAX),
        krate: dependency
            .get("package")
            .and_then(|p| p.as_str())
            .unwrap_or(key)
            .to_owned(),
        features: features(dependency).collect(),
    })
}
