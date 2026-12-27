//! `cargo xtask release-api`: a release's public API checked against each
//! crate's last version on crates.io, before anything is published (ticket
//! 2028, ADR-0265). `release.yml` runs it on the tag; the PR check is
//! [`mod@crate::api`]'s.

use std::collections::HashSet;
use std::fmt;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::api::{self, API_CRATES, ApiCrate, Bump, Finding, Runner};
use crate::{changelog, publish};

#[cfg(test)]
mod tests;

/// The command's options.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Options {
    /// `--version <X.Y.Z>`: the release's version, or the workspace's.
    pub version: Option<String>,
    /// `--summary <file>`: append the summary's Markdown to this file.
    pub summary: Option<PathBuf>,
}

impl Options {
    /// The options in `args`, or `None` on anything else.
    pub fn parse(args: &[String]) -> Option<Self> {
        let mut options = Self::default();
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            match (arg.as_str(), rest.next()) {
                ("--version", Some(value)) => options.version = Some(value.clone()),
                ("--summary", Some(value)) => options.summary = Some(PathBuf::from(value)),
                _ => return None,
            }
        }
        Some(options)
    }
}

/// A plain `X.Y.Z`, ordered as Cargo orders it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

impl Version {
    /// `text` as `X.Y.Z`, or `None` on anything else: a pre-release and
    /// build metadata too.
    pub fn parse(text: &str) -> Option<Self> {
        let number = |part: &str| {
            let plain = !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
            plain.then(|| part.parse::<u64>().ok()).flatten()
        };
        let mut parts = text.split('.');
        let version = Self {
            major: number(parts.next()?)?,
            minor: number(parts.next()?)?,
            patch: number(parts.next()?)?,
        };
        parts.next().is_none().then_some(version)
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// What `cargo-semver-checks` is told the step from the baseline to the
/// release is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReleaseType {
    Major,
    Minor,
    Patch,
}

impl ReleaseType {
    pub fn word(self) -> &'static str {
        match self {
            Self::Major => "major",
            Self::Minor => "minor",
            Self::Patch => "patch",
        }
    }
}

/// The step from `baseline` to `release` by Cargo's rules: the leftmost
/// non-zero part of the baseline acts as the major.
pub fn release_type(baseline: Version, release: Version) -> ReleaseType {
    let new_major = release.major != baseline.major;
    let new_minor = release.minor != baseline.minor;
    if baseline.major > 0 {
        match (new_major, new_minor) {
            (true, _) => ReleaseType::Major,
            (false, true) => ReleaseType::Minor,
            (false, false) => ReleaseType::Patch,
        }
    } else if baseline.minor == 0 || new_major || new_minor {
        ReleaseType::Major
    } else {
        ReleaseType::Patch
    }
}

/// The smallest version after `baseline` that may hold what asks for `bump`.
pub fn needed(baseline: Version, bump: Bump) -> Version {
    let Version {
        major,
        minor,
        patch,
    } = baseline;
    let (major, minor, patch) = match bump {
        Bump::Major if major > 0 => (major + 1, 0, 0),
        Bump::Major if minor > 0 => (0, minor + 1, 0),
        Bump::Minor if major > 0 => (major, minor + 1, 0),
        _ => (major, minor, patch + 1),
    };
    Version {
        major,
        minor,
        patch,
    }
}

/// One line of a crate's file in the index.
#[derive(Deserialize)]
struct Entry {
    vers: String,
    #[serde(default)]
    yanked: bool,
    #[serde(default)]
    features: serde_json::Map<String, serde_json::Value>,
    #[serde(default)]
    features2: serde_json::Map<String, serde_json::Value>,
    #[serde(default)]
    deps: Vec<Dep>,
}

#[derive(Deserialize)]
struct Dep {
    name: String,
    #[serde(default)]
    optional: bool,
}

impl Entry {
    /// The features of the published manifest, as `cargo metadata` would
    /// name them: an optional dependency is one too, unless a feature names
    /// it as `dep:`.
    fn declared(&self) -> HashSet<String> {
        let tables = || self.features.iter().chain(&self.features2);
        let named: HashSet<&str> = tables()
            .filter_map(|(_, values)| values.as_array())
            .flatten()
            .filter_map(|value| value.as_str()?.strip_prefix("dep:"))
            .collect();
        let implicit = self
            .deps
            .iter()
            .filter(|dep| dep.optional && !named.contains(dep.name.as_str()))
            .map(|dep| dep.name.clone());
        tables()
            .map(|(name, _)| name.clone())
            .chain(implicit)
            .collect()
    }
}

/// A published version a release is compared with.
#[derive(Debug, PartialEq, Eq)]
pub struct Baseline {
    pub version: Version,
    /// The features its manifest has.
    pub features: HashSet<String>,
}

/// The newest version in `index` below `release` that is not yanked, not a
/// pre-release and not 0.0.0 (a name holder), if there is one.
pub fn baseline(index: &str, release: Version) -> Result<Option<Baseline>, String> {
    let holder = Version {
        major: 0,
        minor: 0,
        patch: 0,
    };
    let mut newest: Option<Baseline> = None;
    for line in index.lines().filter(|line| !line.trim().is_empty()) {
        let entry: Entry =
            serde_json::from_str(line).map_err(|e| format!("a line of the index: {e}"))?;
        let Some(version) = Version::parse(&entry.vers) else {
            continue;
        };
        if entry.yanked
            || version == holder
            || version >= release
            || newest.as_ref().is_some_and(|best| best.version >= version)
        {
            continue;
        }
        newest = Some(Baseline {
            version,
            features: entry.declared(),
        });
    }
    Ok(newest)
}

/// What one crate's check came to.
#[derive(Debug)]
enum Row {
    /// One of [`api::UNCHECKED`], with why.
    Unchecked(&'static str),
    /// No published version below the release's.
    New,
    Checked {
        baseline: Version,
        release_type: ReleaseType,
        findings: Vec<Finding>,
        asks: Option<Bump>,
    },
    /// No verdict: the errors say why.
    Failed,
}

/// What the command printed and decided.
#[derive(Debug, Default)]
pub struct Outcome {
    pub summary: String,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    pub notices: Vec<String>,
}

impl Outcome {
    fn failed(error: String) -> Self {
        Self {
            errors: vec![error],
            ..Self::default()
        }
    }
}

/// The release's version: `--version`'s, or the workspace's.
fn release_version(root: &Path, options: &Options) -> Result<Version, String> {
    let text = if let Some(version) = &options.version {
        version.clone()
    } else {
        let manifest = root.join("Cargo.toml");
        let manifest =
            fs::read_to_string(&manifest).map_err(|e| format!("{}: {e}", manifest.display()))?;
        changelog::workspace_version(&manifest)?
    };
    Version::parse(&text).ok_or_else(|| format!("{text:?} is no release's version: X.Y.Z"))
}

/// Checks every crate of [`API_CRATES`] against its baseline.
pub fn run(root: &Path, options: &Options, runner: &dyn Runner) -> Outcome {
    let release = match release_version(root, options) {
        Ok(release) => release,
        Err(error) => return Outcome::failed(error),
    };
    if let Some(missing) = api::missing_semver_checks(root, runner) {
        return Outcome::failed(missing);
    }
    let head = match api::declared_features(root, runner).and_then(|head| {
        api::check_catalog(&head.keys().cloned().collect(), API_CRATES).map(|()| head)
    }) {
        Ok(head) => head,
        Err(error) => return Outcome::failed(error),
    };
    let mut outcome = Outcome::default();
    let rows: Vec<(&str, Row)> = API_CRATES
        .iter()
        .map(|krate| {
            let row = check(root, krate, &head[krate.name], release, runner).unwrap_or_else(|e| {
                outcome.errors.push(format!("{}: {e}", krate.name));
                Row::Failed
            });
            (krate.name, row)
        })
        .collect();
    judge(release, &rows, &mut outcome);
    outcome.summary = summary(release, &rows, &outcome);
    outcome
}

/// `krate`'s row. An error is no verdict.
fn check(
    root: &Path,
    krate: &ApiCrate,
    head: &HashSet<String>,
    release: Version,
    runner: &dyn Runner,
) -> Result<Row, String> {
    if let Some(why) = api::unchecked(krate.name) {
        return Ok(Row::Unchecked(why));
    }
    let Some(index) = publish::index_file(root, krate.name, runner)? else {
        return Ok(Row::New);
    };
    let Some(base) = baseline(&index, release)? else {
        return Ok(Row::New);
    };
    let release_type = release_type(base.version, release);
    let version = base.version.to_string();
    let mut args = vec![
        "semver-checks",
        "check-release",
        "-p",
        krate.name,
        "--baseline-version",
        &version,
        "--release-type",
        release_type.word(),
        "--color",
        "never",
    ];
    args.extend(krate.features.semver_args(head, &base.features));
    let target_dir = root.join(api::SEMVER_TARGET_DIR);
    let target_dir = target_dir.to_string_lossy();
    let ran = runner.run_with_env(
        root,
        "cargo",
        &args,
        &[("CARGO_TARGET_DIR", target_dir.as_ref())],
    )?;
    let (findings, asks) = api::parse_semver(krate.name, &ran)?;
    Ok(Row::Checked {
        baseline: base.version,
        release_type,
        findings,
        asks,
    })
}

/// The lints and items of `findings`, a line each.
fn listed(findings: &[Finding]) -> String {
    findings
        .iter()
        .flat_map(|finding| {
            finding
                .items
                .iter()
                .map(move |item| format!("\n  {}: {item}", finding.lint))
        })
        .collect()
}

/// The verdict: a notice for each new crate, a warning for each 0.y patch
/// whose findings ask for a minor and so break nothing, and one error that
/// names every other finding with the smallest version that passes.
fn judge(release: Version, rows: &[(&str, Row)], outcome: &mut Outcome) {
    let mut refused = String::new();
    let mut smallest: Option<Version> = None;
    for (name, row) in rows {
        match row {
            Row::New => outcome.notices.push(format!(
                "{name} is not checked: crates.io has no version of it below {release}"
            )),
            Row::Checked {
                baseline,
                findings,
                asks: Some(asks),
                ..
            } => {
                if *asks == Bump::Minor && baseline.major == 0 {
                    outcome.warnings.push(format!(
                        "{name}: {release} is a patch of {baseline} with more than fixes, \
                         which breaks nothing:{}",
                        listed(findings)
                    ));
                } else {
                    let needs = needed(*baseline, *asks);
                    let _ = write!(
                        refused,
                        "\n{name}, against {baseline}, needs {needs}:{}",
                        listed(findings)
                    );
                    smallest = smallest.max(Some(needs));
                }
            }
            _ => {}
        }
    }
    if let Some(smallest) = smallest {
        outcome.errors.push(format!(
            "{release} is too small for what changed, and nothing was published:{refused}\n\
             The smallest version that passes is {smallest}: raise `version` in the root \
             Cargo.toml's `[workspace.package]` by the version policy (ADR-0254) and tag again."
        ));
    }
}

/// The summary's Markdown: a row a crate, the findings, the notices and the
/// verdict.
fn summary(release: Version, rows: &[(&str, Row)], outcome: &Outcome) -> String {
    let mut out = format!(
        "## Release API check: {release}\n\n\
         | Crate | Baseline | Release type | Findings |\n| --- | --- | --- | --- |\n"
    );
    let mut details = String::new();
    for (name, row) in rows {
        let cells = match row {
            Row::Unchecked(why) => format!("- | - | not checked: {why}"),
            Row::New => "new | - | -".to_string(),
            Row::Failed => "? | ? | no verdict".to_string(),
            Row::Checked {
                baseline,
                release_type,
                findings,
                asks,
            } => {
                let found = match asks {
                    None => "none",
                    Some(Bump::Minor) => "ask for a minor",
                    Some(Bump::Major) => "ask for a major",
                };
                if asks.is_some() {
                    let _ = write!(
                        details,
                        "\n### {name}\n\n```text{}\n```\n",
                        listed(findings)
                    );
                }
                format!("{baseline} | {} | {found}", release_type.word())
            }
        };
        let _ = writeln!(out, "| `{name}` | {cells} |");
    }
    out.push_str(&details);
    if !outcome.notices.is_empty() {
        out.push('\n');
        for notice in &outcome.notices {
            let _ = writeln!(out, "- {notice}");
        }
    }
    let verdict = if !outcome.errors.is_empty() {
        "Refused: nothing is published."
    } else if outcome.warnings.is_empty() {
        "Passed."
    } else {
        "Passed, with warnings."
    };
    let _ = write!(out, "\n**{verdict}**");
    out
}
