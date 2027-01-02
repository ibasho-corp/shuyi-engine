//! `cargo xtask api`: what a change does to the public API of the engine's
//! crates (ticket 2010, ADR-0038).
//!
//! For each crate of [`API_CRATES`] it lists the public items of the head
//! (the working tree) and of the base (a `git worktree` at the base
//! revision) with `cargo-public-api`, diffs the two lists, and runs
//! `cargo-semver-checks` against the base. With `--pr-branch`, a semver
//! finding needs a `Breaking:` line in the PR's ticket, which its
//! `--pr-title` names first (ticket 2051, ADR-0092). With
//! `--verdict`, it writes what the change did in one word (ticket 2030), for
//! CI's `api:` label on the PR. With `--pr-branch` too, a change to the
//! public API that changes no file of the book needs a `Book:` line in the
//! PR's ticket (ticket 2815), and one that changes no file of the skill
//! pack a `Skills:` line (ticket 2877), and each feature a crate's default
//! features gain or lose needs a `Behaviour:` line of one fixed form, which
//! `shuyi changes` reads (ticket 3798). A change to the contract's schemas that
//! breaks a client raises its `VERSION` by exactly one over the base's,
//! and any other leaves it ([`contract`], ticket 2052, ADR-0151); each such
//! break is a finding of `shuyi-cli`, and needs its `Breaking:` line.
//! A head's listing line that names an outside crate [`OUTSIDE_CRATES`]
//! doesn't allow in its crate fails the run (ADR-0119, ticket 2089): any
//! crate its normal dependencies reach, not through an engine crate
//! ([`reached_outside`], ticket 2090). A constructor of a head's
//! `#[non_exhaustive]` or `private` type (one that returns `Self`, or a
//! `Result` or an `Option` of it) that takes two neighbouring numbers, and that
//! [`constructors::FILE`] doesn't list, fails it too ([`constructors`],
//! ticket 3503, ADR-0151), and so does a head's exhaustive `pub struct` or
//! `pub enum` that [`exhaustive::FILE`] doesn't list with its kind
//! ([`exhaustive`], ticket 2096, ADR-0039).
//!
//! **What is checked** (tickets 2040 and 2041) is one configuration per
//! crate, on the host, in a debug build, the same in both tools: each crate
//! with every feature it has, so a public item behind a feature that is off
//! by default is listed and judged alike. But:
//!
//! - `shuyi-alloc-count`'s `global` is checked in a debug build only. A
//!   release build's is not: the same items, which read nothing there.
//! - `shuyi-playdate` without `--cfg shuyi_playdate_sdk`: the SDK-free
//!   surface, `stack_high_water` and `main!` among it. Its doc-hidden
//!   `device` module is not checked, and of `main!` only that it exists: a
//!   change to its arms shows in neither tool.
//! - `shuyi-app` and `shuyi` without `in-house-sound`, which does nothing: a
//!   test of the sound gates holds its name (ADR-0252 §2). A base from while
//!   quad-snd was there can't build it outside the workspace.
//!
//! - A crate of [`UNCHECKED`] (a proc-macro crate, ticket 3506) is listed
//!   and never semver-checked, as `cargo-semver-checks` reads library
//!   targets only. Each line its listing loses is a break instead.
//!
//! No crate is checked in every combination of its features. A test holds
//! each entry to its manifest: a new feature is chosen, or left out with a
//! reason. A side whose manifest lacks a chosen feature builds without it,
//! and the semver check takes those both sides have.
//!
//! Every `git`, `cargo` and `rustup` call goes through [`Runner`], which the
//! tests fake.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::contract;
use crate::docs_rules::{waived, ways};
use crate::layers::{is_engine, is_shipped};
use crate::tickets::{Pr, PrKind, behaviour_lines, breaking_lines};

/// The features a crate's public API is checked with. There is no "each
/// tool's own default": the listing's (the default features) and the semver
/// check's (its heuristic's) differ (ticket 2041).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Features {
    /// Exactly these features, in the listing and the semver check alike, on
    /// the head and the base alike. A side whose manifest lacks one (a PR that
    /// adds or removes a feature) builds without it.
    Only(&'static [&'static str]),
}

impl Features {
    /// What `cargo-public-api` is given, in a workspace whose manifest of the
    /// crate has the features `declared`.
    pub fn listing_args(self, declared: &HashSet<String>) -> Vec<&'static str> {
        self.args("--no-default-features", |name| declared.contains(name))
    }

    /// What `cargo-semver-checks` is given. Its `--features` holds for the
    /// baseline and the current version both, so it takes those both
    /// manifests have: an item behind a feature new on one side is an
    /// addition or a removal in the listing.
    pub(crate) fn semver_args(
        self,
        head: &HashSet<String>,
        base: &HashSet<String>,
    ) -> Vec<&'static str> {
        self.args("--only-explicit-features", |name| {
            head.contains(name) && base.contains(name)
        })
    }

    fn args(self, only: &'static str, declared: impl Fn(&str) -> bool) -> Vec<&'static str> {
        let Self::Only(features) = self;
        std::iter::once(only)
            .chain(
                features
                    .iter()
                    .filter(|name| declared(name))
                    .flat_map(|name| ["--features", *name]),
            )
            .collect()
    }
}

/// One crate of the catalog, and how it is checked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApiCrate {
    pub name: &'static str,
    pub features: Features,
}

/// Every engine crate (a workspace member [`is_shipped`] names), the one
/// catalog of what a game can build on: [`check_catalog`] fails a run on a
/// member left out. Not `xtask` (never shipped), the examples or the book.
/// Not read from `publish`: every crate is unpublished before the first
/// release.
pub const API_CRATES: &[ApiCrate] = &[
    // Every feature, as for the crates below but where one says otherwise:
    // what the semver check's own heuristic turned on (no name it skips).
    ApiCrate {
        name: "shuyi-core",
        features: Features::Only(&["std", "schema", "toy", "bots"]),
    },
    ApiCrate {
        name: "shuyi-assets",
        features: Features::Only(&[
            "std",
            "png",
            "sample-actions",
            "golden",
            "parse-count",
            "jpeg",
            "webp",
            "qoi",
            "jpeg-xl",
            "flac",
            "mp3",
            "sfx",
            "corners",
            "parts",
            "json",
            "csv",
            "workbook",
            "fuzz",
        ]),
    },
    ApiCrate {
        name: "shuyi-ui",
        features: Features::Only(&[
            "std",
            "debug-tools",
            "storage-conformance",
            "onebit-reference",
            "raster",
            "toy",
            "schema",
            "parts",
            "grid",
            "dialogue",
            "cinematic",
        ]),
    },
    ApiCrate {
        name: "shuyi-platform",
        features: Features::Only(&[
            "std", "harness", "link", "heap", "capture", "schema", "grid", "dialogue", "bots",
        ]),
    },
    // Without `in-house-sound`, which does nothing (above).
    ApiCrate {
        name: "shuyi-app",
        features: Features::Only(&[
            "link",
            "capture",
            "sound-probe",
            "system-languages",
            "dialogue",
            "net",
        ]),
    },
    ApiCrate {
        name: "shuyi-cli",
        features: Features::Only(&["toy", "jis", "corners"]),
    },
    // Without `in-house-sound`, as `shuyi-app`.
    ApiCrate {
        name: "shuyi",
        features: Features::Only(&[
            "std",
            "app",
            "schema",
            "script",
            "net",
            "procgen",
            "ecs",
            "system-languages",
            "grid",
            "dialogue",
            "cinematic",
            "bots",
        ]),
    },
    ApiCrate {
        name: "shuyi-sound",
        features: Features::Only(&["std", "wav", "vorbis", "flac", "mp3"]),
    },
    ApiCrate {
        name: "shuyi-sound-out",
        features: Features::Only(&[]),
    },
    // The crate has no feature; none may join the check unchosen.
    ApiCrate {
        name: "shuyi-playdate",
        features: Features::Only(&[]),
    },
    // `global` turns `std` on, and adds the public `global` module.
    ApiCrate {
        name: "shuyi-alloc-count",
        features: Features::Only(&["global"]),
    },
    // The embedding (ADR-0138): neither has a feature.
    ApiCrate {
        name: "shuyi-embed",
        features: Features::Only(&[]),
    },
    ApiCrate {
        name: "shuyi-embed-macros",
        features: Features::Only(&[]),
    },
    // The script runtime (ADR-0093), with its fuzz driver (ticket 3552),
    // which is hidden from the docs, so from the listing too.
    ApiCrate {
        name: "shuyi-script",
        features: Features::Only(&["fuzz"]),
    },
    // The transport, the in-memory network and the rooms (ADR-0155), with
    // `testing`'s room game and turn game, which other crates' tests build
    // on, commit-reveal, lockstep's debug channel, and the fuzz driver of
    // lockstep's messages (ticket 1140).
    ApiCrate {
        name: "shuyi-net",
        features: Features::Only(&["testing", "commit-reveal", "debug", "fuzz"]),
    },
    // Maps made from a seed (ADR-0185): `std` its one feature.
    ApiCrate {
        name: "shuyi-procgen",
        features: Features::Only(&["std"]),
    },
    // The opt-in ECS (ADR-0189): `std` its one feature.
    ApiCrate {
        name: "shuyi-ecs",
        features: Features::Only(&["std"]),
    },
    // The headless server backend (ADR-0155 §5): the crate has no feature.
    ApiCrate {
        name: "shuyi-server",
        features: Features::Only(&[]),
    },
];

/// The crates of [`API_CRATES`] `cargo-semver-checks` can't read, each with
/// why (ticket 3506). Each is listed on both sides as every crate is, and
/// never semver-checked: each line its listing loses is a finding of
/// [`LISTING_LINE_REMOVED`] instead, a break as a semver finding is. A test
/// holds this to the workspace's proc-macro crates.
pub const UNCHECKED: &[(&str, &str)] = &[(
    "shuyi-embed-macros",
    "a proc-macro crate: cargo-semver-checks reads library targets only; its listing is what \
     holds it",
)];

/// The lint of the finding an [`UNCHECKED`] crate's lost listing lines make.
pub const LISTING_LINE_REMOVED: &str = "listing_line_removed";

/// Why `name` is never semver-checked, if it is one of [`UNCHECKED`].
pub fn unchecked(name: &str) -> Option<&'static str> {
    UNCHECKED
        .iter()
        .find(|(krate, _)| *krate == name)
        .map(|(_, why)| *why)
}

/// The findings of an [`UNCHECKED`] crate: its listing's lines the head
/// lost, as one [`LISTING_LINE_REMOVED`] finding, or none.
pub fn unchecked_findings(base: &[String], head: &[String]) -> Vec<Finding> {
    let head_lines: HashSet<&String> = head.iter().collect();
    let items: Vec<String> = base
        .iter()
        .filter(|line| !head_lines.contains(line))
        .cloned()
        .collect();
    if items.is_empty() {
        Vec::new()
    } else {
        vec![Finding {
            lint: LISTING_LINE_REMOVED.to_string(),
            items,
        }]
    }
}

/// The outside crates the public API may name (ADR-0119, ticket 2089): each
/// crate's path, and the engine crates whose listing may name it (`&[]`:
/// every one). A head's listing line naming the path of any other crate
/// its crate's normal dependencies reach fails the run. A new crate here is a choice for
/// an ADR that amends ADR-0119.
pub const OUTSIDE_CRATES: &[(&str, &[&str])] = &[
    // `serde`'s traits are `serde_core`'s, and the listing names them there.
    ("serde_core", &[]),
    ("serde", &[]),
    // Behind each crate's `schema` feature.
    ("schemars", &[]),
    ("serde_json", &["shuyi-cli"]),
    ("semver", &["shuyi-cli"]),
];

/// The `cargo-semver-checks` this check runs, the one CI installs. It reads
/// the rustdoc JSON of the pinned toolchain (`rust-toolchain.toml`).
pub const SEMVER_CHECKS: &str = "0.51.0";

/// The `cargo-public-api` this check runs, the one CI installs.
pub const PUBLIC_API: &str = "0.52.0";

/// The nightly `cargo-public-api` builds rustdoc JSON with: the first 1.100
/// nightly (the workspace's `rust-version`). Its JSON is format 61, which
/// `cargo-public-api` 0.52.0 (built for format 57) still reads for the
/// engine's crates.
pub const NIGHTLY: &str = "nightly-2026-08-16";

/// Where the base is checked out, under the repository's root.
const BASE_DIR: &str = "target/api-base";
/// Where the base is built, beside its tree in the head's target folder
/// (which CI's cache keeps).
const BASE_TARGET_DIR: &str = "target/api-base-target";
/// Where `cargo-semver-checks` builds, given as its `CARGO_TARGET_DIR`
/// (ticket 2061). Without it, it builds each crate in a placeholder crate's
/// own target folder, `target/semver-checks/local-<crate>-<version>-<host>-
/// <hash>/target`, about 90 characters deeper. From a worktree under
/// `.claude/worktrees/` on Windows a build script's path there passed 259
/// characters, and Windows starts no program at a longer path, even with
/// long paths on: the build failed with "could not execute process".
pub(crate) const SEMVER_TARGET_DIR: &str = "target/api-semver";

/// The folders of the book: its words and its code. A change to the public
/// API that changes a file under one of them needs no `Book:` line.
pub const BOOK_DIRS: &[&str] = &["site/content/learn/", "site/snippets/"];

/// The skill pack's folder. A change to the public API that changes a file
/// under it needs no `Skills:` line.
pub const SKILLS_DIRS: &[&str] = &["skills/"];

/// The most diff lines the summary shows for one crate.
const DIFF_LIMIT: usize = 200;

/// What a command did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ran {
    pub ok: bool,
    /// Its exit code; `None` when a signal ended it.
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

/// Runs the commands this check needs. The tests fake it.
pub trait Runner {
    /// Runs `program` with `args` in `dir`. An error says it could not start.
    fn run(&self, dir: &Path, program: &str, args: &[&str]) -> Result<Ran, String>;

    /// Runs `program` with `args` in `dir`, with the variables of `env` set
    /// too (`cargo xtask golden`'s `SHUYI_BLESS`). A runner that can't set
    /// them says so.
    fn run_with_env(
        &self,
        dir: &Path,
        program: &str,
        args: &[&str],
        env: &[(&str, &str)],
    ) -> Result<Ran, String> {
        let _ = (dir, args, env);
        Err(format!("this runner can't set `{program}`'s environment"))
    }
}

/// The real commands.
pub struct System;

impl Runner for System {
    fn run(&self, dir: &Path, program: &str, args: &[&str]) -> Result<Ran, String> {
        self.run_with_env(dir, program, args, &[])
    }

    fn run_with_env(
        &self,
        dir: &Path,
        program: &str,
        args: &[&str],
        env: &[(&str, &str)],
    ) -> Result<Ran, String> {
        // Windows' own words for it are "The directory name is invalid"
        // (os error 267), which names neither the folder nor what happened.
        if !dir.is_dir() {
            return Err(format!(
                "`{program}` did not run: its folder {} is gone, removed by another \
                 program while this one ran",
                dir.display()
            ));
        }
        let output = Command::new(program)
            .args(args)
            .envs(env.iter().copied())
            .current_dir(dir)
            .output()
            .map_err(|e| format!("`{program}` did not run ({e})"))?;
        Ok(Ran {
            ok: output.status.success(),
            code: output.status.code(),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        })
    }
}

/// `cargo xtask api`'s options.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Options {
    /// `--base <rev>`: the revision to compare with, or `git merge-base HEAD
    /// main`.
    pub base: Option<String>,
    /// `--pr-branch <branch>`: check the rule for this PR's ticket.
    pub pr_branch: Option<String>,
    /// `--pr-title <title>`: the PR's title, which names its ticket first.
    pub pr_title: Option<String>,
    /// `--summary <file>`: append the summary's Markdown to this file.
    pub summary: Option<PathBuf>,
    /// `--verdict <file>`: write the [`Label`]'s word to this file.
    pub verdict: Option<PathBuf>,
}

impl Options {
    /// The options in `args`, or `None` on anything else.
    pub fn parse(args: &[String]) -> Option<Self> {
        let mut options = Self::default();
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            match (arg.as_str(), rest.next()) {
                ("--base", Some(value)) => options.base = Some(value.clone()),
                ("--pr-branch", Some(value)) => options.pr_branch = Some(value.clone()),
                ("--pr-title", Some(value)) => options.pr_title = Some(value.clone()),
                ("--summary", Some(value)) => options.summary = Some(PathBuf::from(value)),
                ("--verdict", Some(value)) => options.verdict = Some(PathBuf::from(value)),
                _ => return None,
            }
        }
        Some(options)
    }
}

/// One lint `cargo-semver-checks` failed, and the items it failed in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub lint: String,
    pub items: Vec<String>,
}

/// What changed in one crate's public API.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct CrateApi {
    pub name: String,
    /// The base has no such crate: every item is added, and no semver check
    /// ran.
    pub new: bool,
    /// The base's listing lines the head doesn't have.
    pub removed: Vec<String>,
    /// The head's listing lines the base doesn't have.
    pub added: Vec<String>,
    pub findings: Vec<Finding>,
    /// The head's listing lines that name an outside crate [`OUTSIDE_CRATES`]
    /// doesn't allow here, each with the crate's path (ticket 2089).
    pub outside: Vec<(String, String)>,
    /// Why no semver check ran on it, for a crate of [`UNCHECKED`].
    pub unchecked: Option<&'static str>,
    /// The features its default features gained since the base.
    pub defaults_gained: Vec<String>,
    /// Those they lost.
    pub defaults_lost: Vec<String>,
    /// The head's constructors of its structs and enums (ticket 3503); the
    /// check judges those of `#[non_exhaustive]` and `private` types (3556).
    pub constructors: Vec<constructors::Constructor>,
    /// The head's structs and enums, and whether each is `#[non_exhaustive]`
    /// (ticket 2096).
    pub types: Vec<exhaustive::Type>,
}

impl CrateApi {
    /// The change from the `base` listing (`None`: a crate new in the head)
    /// to the `head` listing. A changed line is one removed and one added.
    pub fn new(
        name: &str,
        base: Option<&[String]>,
        head: &[String],
        findings: Vec<Finding>,
    ) -> Self {
        let base_lines: HashSet<&String> = base.unwrap_or_default().iter().collect();
        let head_lines: HashSet<&String> = head.iter().collect();
        Self {
            name: name.to_string(),
            new: base.is_none(),
            removed: base
                .unwrap_or_default()
                .iter()
                .filter(|line| !head_lines.contains(line))
                .cloned()
                .collect(),
            added: head
                .iter()
                .filter(|line| !base_lines.contains(line))
                .cloned()
                .collect(),
            findings,
            outside: Vec::new(),
            unchecked: None,
            defaults_gained: Vec::new(),
            defaults_lost: Vec::new(),
            constructors: constructors::constructors(head),
            types: exhaustive::types(head),
        }
    }

    /// The number of items the semver findings name.
    fn finding_items(&self) -> usize {
        self.findings.iter().map(|f| f.items.len()).sum()
    }
}

/// The rule's verdict: a reason to pass, or a reason to fail.
#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    Pass(String),
    Fail(String),
}

/// What a change did to the public API, as the PR's `api:` label says it
/// to readers outside CI (ticket 2030, ADR-0038's *The verdict as a
/// label*).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Label {
    /// No crate's listing changed.
    None,
    /// A listing changed, and no semver finding.
    Added,
    /// A semver finding on some crate.
    Breaking,
}

impl Label {
    /// The word `--verdict` writes, and the label's after `api: `.
    pub fn word(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Added => "added",
            Self::Breaking => "breaking",
        }
    }
}

/// The label for `crates`, by ADR-0038's rule: a semver finding on any
/// crate breaks, a listing diff without one adds, and nothing is none.
pub fn verdict(crates: &[CrateApi]) -> Label {
    if crates.iter().any(|c| !c.findings.is_empty()) {
        Label::Breaking
    } else if crates
        .iter()
        .any(|c| !c.removed.is_empty() || !c.added.is_empty())
    {
        Label::Added
    } else {
        Label::None
    }
}

/// The crate whose release a break of the contract's schemas is
/// (ADR-0151 §3).
const CONTRACT_CRATE: &str = "shuyi-cli";

/// What `cargo xtask api` found: the summary (empty when it couldn't
/// compare), the label (none when it couldn't compare), the errors that
/// fail it and the warnings that don't.
#[derive(Debug, Default)]
pub struct Outcome {
    pub summary: String,
    pub label: Option<Label>,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

/// Compares the head in `root` with the base, and checks the rule when
/// `options` names a branch.
pub fn run(root: &Path, options: &Options, runner: &dyn Runner) -> Outcome {
    let missing = missing_tools(root, runner);
    if !missing.is_empty() {
        return Outcome {
            errors: missing,
            ..Outcome::default()
        };
    }
    let compared = base_revision(root, options, runner).and_then(|base| {
        let contract = contract::check(root, &base, runner);
        let base_listed = base_file(root, &base, exhaustive::FILE, runner);
        compare(root, &base, runner).map(|crates| (base, crates, contract, base_listed))
    });
    let (base, mut crates, contract, base_listed) = match compared {
        Ok(compared) => compared,
        Err(error) => {
            return Outcome {
                errors: vec![error],
                ..Outcome::default()
            };
        }
    };
    if !contract.breaks.is_empty()
        && let Some(cli) = crates.iter_mut().find(|c| c.name == CONTRACT_CRATE)
    {
        cli.findings.push(Finding {
            lint: "contract_schema_break".to_owned(),
            items: contract.breaks.clone(),
        });
    }
    let warnings = lost_lines(&crates);
    let pr = options.pr_branch.as_deref().map(|branch| Pr {
        branch,
        title: options.pr_title.as_deref(),
    });
    let verdict = pr.map(|pr| rule(&crates, &pr, &|id| done_ticket(root, id)));
    let changed = pr.map(|_| changed_files(root, &base, runner));
    let book = pr.zip(changed.as_ref()).map(|(pr, changed)| match changed {
        Ok(changed) => book_rule(&crates, &pr, changed, &|id| done_ticket(root, id)),
        Err(why) => Verdict::Fail(why.clone()),
    });
    // A diff git couldn't give is the book's failure already: said once.
    let skills = pr
        .zip(changed.as_ref().and_then(|changed| changed.as_ref().ok()))
        .map(|(pr, changed)| skills_rule(&crates, &pr, changed, &|id| done_ticket(root, id)));
    let defaults = pr.and_then(|pr| defaults_rule(&crates, &pr, &|id| done_ticket(root, id)));
    let mut errors: Vec<String> = [&verdict, &book, &skills, &defaults]
        .into_iter()
        .filter_map(|verdict| match verdict {
            Some(Verdict::Fail(why)) => Some(why.clone()),
            _ => None,
        })
        .collect();
    errors.extend(contract.error);
    errors.extend(crates.iter().filter_map(outside_error));
    let listed = fs::read_to_string(root.join(exhaustive::FILE)).ok();
    let private = listed.as_deref().map_or_default(exhaustive::private);
    let allowed = fs::read_to_string(root.join(constructors::FILE)).ok();
    let problems = constructors::check(allowed.as_deref(), &private, &crates);
    errors.extend(constructors::error(&problems));
    let mut unlisted = exhaustive::check(listed.as_deref(), base_listed.as_deref(), &crates);
    unlisted.extend(exhaustive::reasons(
        listed.as_deref(),
        base_listed.as_deref(),
    ));
    errors.extend(exhaustive::error(&unlisted));
    let mut summary = summary(&base, &crates, &warnings, verdict.as_ref(), book.as_ref());
    summary.push_str(&skills_section(skills.as_ref()));
    summary.push_str(&defaults_section(defaults.as_ref()));
    summary.push_str(&constructors::section(&problems));
    summary.push_str(&exhaustive::section(&unlisted));
    Outcome {
        summary,
        label: Some(self::verdict(&crates)),
        errors,
        warnings,
    }
}

/// An error for each tool that is missing or at another version, with the
/// line that installs it.
pub fn missing_tools(root: &Path, runner: &dyn Runner) -> Vec<String> {
    let mut missing: Vec<String> = [
        missing_semver_checks(root, runner),
        missing_cargo_tool(root, runner, "public-api", "cargo-public-api", PUBLIC_API),
    ]
    .into_iter()
    .flatten()
    .collect();
    let has_nightly = runner
        .run(root, "rustup", &["toolchain", "list"])
        .is_ok_and(|ran| ran.ok && ran.stdout.lines().any(is_the_nightly));
    if !has_nightly {
        missing.push(format!(
            "the {NIGHTLY} toolchain is not installed; install it with:\n    \
             rustup toolchain install {NIGHTLY} --profile minimal"
        ));
    }
    missing
}

/// The error when `cargo-semver-checks` is not at [`SEMVER_CHECKS`]: all
/// `cargo xtask release-api` needs.
pub fn missing_semver_checks(root: &Path, runner: &dyn Runner) -> Option<String> {
    missing_cargo_tool(
        root,
        runner,
        "semver-checks",
        "cargo-semver-checks",
        SEMVER_CHECKS,
    )
}

fn missing_cargo_tool(
    root: &Path,
    runner: &dyn Runner,
    subcommand: &str,
    package: &str,
    version: &str,
) -> Option<String> {
    let install = format!("cargo install --locked {package}@{version}");
    match runner.run(root, "cargo", &[subcommand, "--version"]) {
        Ok(ran) if ran.ok && ran.stdout.trim() == format!("{package} {version}") => None,
        Ok(ran) if ran.ok => Some(format!(
            "this check needs {package} {version}, not `{}`; install it with:\n    {install}",
            ran.stdout.trim()
        )),
        _ => Some(format!(
            "{package} {version} is not installed; install it with:\n    {install}"
        )),
    }
}

/// Whether a line of `rustup toolchain list` is [`NIGHTLY`], for any host.
fn is_the_nightly(line: &str) -> bool {
    line.split_whitespace()
        .next()
        .is_some_and(|name| name == NIGHTLY || name.starts_with(&format!("{NIGHTLY}-")))
}

/// Runs a command that must succeed; the error names it and says why.
fn run_ok(runner: &dyn Runner, dir: &Path, program: &str, args: &[&str]) -> Result<Ran, String> {
    let ran = runner.run(dir, program, args)?;
    if ran.ok {
        Ok(ran)
    } else {
        Err(format!(
            "`{program} {}` failed:\n{}",
            args.join(" "),
            ran.stderr.trim_end()
        ))
    }
}

/// The commit of `--base`, or where the head left `main`.
fn base_revision(root: &Path, options: &Options, runner: &dyn Runner) -> Result<String, String> {
    let base = match &options.base {
        Some(base) => base.clone(),
        None => run_ok(runner, root, "git", &["merge-base", "HEAD", "main"])?
            .stdout
            .trim()
            .to_string(),
    };
    let commit = format!("{base}^{{commit}}");
    let ran = run_ok(runner, root, "git", &["rev-parse", "--verify", &commit])?;
    Ok(ran.stdout.trim().to_string())
}

/// Every crate's change from `base` to the head. The base's tree is removed
/// afterwards, also when the comparison fails.
fn compare(root: &Path, base: &str, runner: &dyn Runner) -> Result<Vec<CrateApi>, String> {
    let compared = add_worktree(root, base, runner).and_then(|()| compare_crates(root, runner));
    remove_worktree(root, runner);
    compared
}

/// Checks `base` out in [`BASE_DIR`], removing an old tree first.
fn add_worktree(root: &Path, base: &str, runner: &dyn Runner) -> Result<(), String> {
    remove_worktree(root, runner);
    let dir = root.join(BASE_DIR);
    if dir.exists() {
        // A folder git no longer knows as a worktree.
        fs::remove_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    run_ok(
        runner,
        root,
        "git",
        &["worktree", "add", "--detach", BASE_DIR, base],
    )
    .map(drop)
}

/// Removes the base's tree, if there is one: this checkout's, named by its
/// absolute path. Git finds the worktree to remove by the end of its path
/// first, among every worktree of the repository, and every worktree under
/// `.claude/worktrees/` shares that list. Named `target/api-base`, the
/// first removal of a run with no tree of its own matched another
/// worktree's, whose `cargo xtask api` then failed with "The directory name
/// is invalid" (ticket 3939).
fn remove_worktree(root: &Path, runner: &dyn Runner) {
    let dir = root.join(BASE_DIR);
    let dir = dir.to_string_lossy();
    // With no tree to remove both fail, and nothing is left either way.
    let _ = runner.run(root, "git", &["worktree", "remove", "--force", &dir]);
    let _ = runner.run(root, "git", &["worktree", "prune"]);
}

/// Each of [`API_CRATES`]: its listing in the head and in the base, and its
/// semver findings.
fn compare_crates(root: &Path, runner: &dyn Runner) -> Result<Vec<CrateApi>, String> {
    let base_root = root.join(BASE_DIR);
    let target_dir = root.join("target");
    // The base builds in a target folder of its own. In the head's, its
    // engine crates would have the head's units' hashes (a workspace
    // crate's hash takes its path from the workspace's root, the same in
    // both), and sources older than the head's builds: the base would be
    // built on the head's crates.
    let base_target_dir = root.join(BASE_TARGET_DIR);
    let mut in_head = packages(root, runner)?;
    check_catalog(&in_head.keys().cloned().collect(), API_CRATES)?;
    // A listing names a type by the crate that defines it, not the one that
    // re-exports it (`macroquad`'s `miniquad::conf::Conf`, ticket 2090).
    for (name, paths) in reached(root, runner)? {
        if let Some(package) = in_head.get_mut(&name) {
            package.outside.extend(paths);
            package.outside.sort_unstable();
            package.outside.dedup();
        }
    }
    let in_base = packages(&base_root, runner)?;
    API_CRATES
        .iter()
        .map(|krate| {
            let name = krate.name;
            let head_package = &in_head[name];
            let head_features = &head_package.features;
            let head = listing(root, krate, head_features, &target_dir, runner)?;
            let outside = unlisted_outside(name, &head, &head_package.outside);
            let mut defaults = (Vec::new(), Vec::new());
            let mut api = match in_base.get(name) {
                None => CrateApi::new(name, None, &head, Vec::new()),
                Some(base_package) => {
                    defaults = default_changes(&base_package.defaults, &head_package.defaults);
                    let base_features = &base_package.features;
                    let base = listing(&base_root, krate, base_features, &base_target_dir, runner)?;
                    let findings = if unchecked(name).is_some() {
                        unchecked_findings(&base, &head)
                    } else {
                        let features = krate.features.semver_args(head_features, base_features);
                        semver(root, name, &features, &base_root, runner)?
                    };
                    CrateApi::new(name, Some(&base), &head, findings)
                }
            };
            api.outside = outside;
            api.unchecked = unchecked(name);
            (api.defaults_gained, api.defaults_lost) = defaults;
            Ok(api)
        })
        .collect()
}

/// The lines of `krate`'s `listing` that name the path of one of its
/// `outside` dependencies (crate paths, `-` as `_`) that [`OUTSIDE_CRATES`]
/// doesn't allow in `krate`, each with that path.
pub fn unlisted_outside(
    krate: &str,
    listing: &[String],
    outside: &[String],
) -> Vec<(String, String)> {
    let denied: Vec<&str> = outside
        .iter()
        .map(String::as_str)
        .filter(|path| {
            !OUTSIDE_CRATES.iter().any(|(allowed, crates)| {
                allowed == path && (crates.is_empty() || crates.contains(&krate))
            })
        })
        .collect();
    listing
        .iter()
        .filter_map(|line| {
            denied
                .iter()
                .find(|path| names_path(line, path))
                .map(|path| (line.clone(), (*path).to_string()))
        })
        .collect()
}

/// Whether `line` names the crate path `path`: a `<path>::` with no `::` or
/// word character before it, so `shuyi_assets::image::` isn't the `image`
/// crate, nor `my_image::` it.
fn names_path(line: &str, path: &str) -> bool {
    let needle = format!("{path}::");
    line.match_indices(&needle).any(|(at, _)| {
        let before = &line[..at];
        !before.ends_with("::")
            && !before
                .chars()
                .next_back()
                .is_some_and(|c| c.is_alphanumeric() || c == '_')
    })
}

/// The run's error for `krate`'s lines that name an outside crate it may not,
/// if it has any.
fn outside_error(krate: &CrateApi) -> Option<String> {
    if krate.outside.is_empty() {
        return None;
    }
    let mut lines = String::new();
    for (line, path) in &krate.outside {
        let _ = writeln!(lines, "  {line}\n    names `{path}`");
    }
    Some(format!(
        "{}'s public API names an outside crate it may not:\n{lines}ADR-0119 lists the \
         outside crates the public API may name. Put the type behind an engine type or a \
         `#[doc(hidden)]` path, or amend ADR-0119 with an ADR and add the crate to \
         `OUTSIDE_CRATES` (crates/xtask/src/api.rs).",
        krate.name
    ))
}

/// That `catalog` has each engine crate among the workspace's `members`, and
/// nothing else: a crate left out would change with no check at all.
pub fn check_catalog(members: &HashSet<String>, catalog: &[ApiCrate]) -> Result<(), String> {
    let mut unlisted: Vec<&str> = members
        .iter()
        .map(String::as_str)
        .filter(|name| is_shipped(name) && !catalog.iter().any(|c| c.name == *name))
        .collect();
    unlisted.sort_unstable();
    let gone: Vec<&str> = catalog
        .iter()
        .map(|c| c.name)
        .filter(|name| !members.contains(*name))
        .collect();
    let mut problems = Vec::new();
    if !unlisted.is_empty() {
        problems.push(format!(
            "engine crate(s) not in `API_CRATES` (crates/xtask/src/api.rs): {}. Add each with \
             the features its public API is checked with",
            unlisted.join(", ")
        ));
    }
    if !gone.is_empty() {
        problems.push(format!(
            "`API_CRATES` (crates/xtask/src/api.rs) names what is no workspace member: {}",
            gone.join(", ")
        ));
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems.join("\n"))
    }
}

/// What a workspace's manifest of a crate says, for this check.
#[derive(Debug, Default)]
struct Package {
    /// The features it has.
    features: HashSet<String>,
    /// What its `default` feature turns on.
    defaults: Vec<String>,
    /// Its normal dependencies that are no engine crate, as paths (`-` as
    /// `_`, or the name it renames one to); in the head, with the crates
    /// they reach too ([`reached_outside`]).
    outside: Vec<String>,
}

/// The workspace's packages in `dir`, by name, each with the features its
/// manifest has and its outside dependencies.
fn packages(dir: &Path, runner: &dyn Runner) -> Result<HashMap<String, Package>, String> {
    let ran = run_ok(
        runner,
        dir,
        "cargo",
        &["metadata", "--no-deps", "--format-version", "1"],
    )?;
    let metadata: serde_json::Value = serde_json::from_str(&ran.stdout)
        .map_err(|e| format!("`cargo metadata` in {}: {e}", dir.display()))?;
    Ok(metadata["packages"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|package| {
            let features = package["features"]
                .as_object()
                .into_iter()
                .flat_map(serde_json::Map::keys)
                .cloned()
                .collect();
            let defaults = package["features"]["default"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(serde_json::Value::as_str)
                .map(str::to_owned)
                .collect();
            let mut outside: Vec<String> = package["dependencies"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|dep| dep["kind"].is_null())
                .filter_map(|dep| {
                    let name = dep["name"].as_str()?;
                    let path = dep["rename"].as_str().unwrap_or(name);
                    (!is_engine(name)).then(|| path.replace('-', "_"))
                })
                .collect();
            // A dependency of one target and another (`cfg(…)`) is listed once each.
            outside.sort_unstable();
            outside.dedup();
            Some((
                package["name"].as_str()?.to_string(),
                Package {
                    features,
                    defaults,
                    outside,
                },
            ))
        })
        .collect())
}

/// The workspace's members in `dir`, by name, each with the paths of the
/// outside crates its normal dependencies reach, read from `cargo metadata`
/// with dependencies (see [`reached_outside`]).
fn reached(dir: &Path, runner: &dyn Runner) -> Result<HashMap<String, Vec<String>>, String> {
    let ran = run_ok(
        runner,
        dir,
        "cargo",
        &["metadata", "--format-version", "1", "--locked"],
    )?;
    let metadata: serde_json::Value = serde_json::from_str(&ran.stdout).map_err(|e| {
        format!(
            "`cargo metadata` with dependencies in {}: {e}",
            dir.display()
        )
    })?;
    Ok(reached_outside(&metadata))
}

/// Each workspace member of `metadata` (`cargo metadata`'s JSON with
/// dependencies), by name, with the paths (each library's name, `-` as `_`)
/// of every crate its normal dependencies reach in `resolve`, sorted: a
/// crate's normal dependencies, theirs, and so on, never through an engine
/// crate, which is checked on its own.
pub fn reached_outside(metadata: &serde_json::Value) -> HashMap<String, Vec<String>> {
    fn array(value: &serde_json::Value) -> &[serde_json::Value] {
        value.as_array().map_or(&[], Vec::as_slice)
    }
    // Each package's id: its name, and its library's path.
    let mut by_id: HashMap<String, (String, String)> = HashMap::new();
    for package in array(&metadata["packages"]) {
        let (Some(id), Some(name)) = (package["id"].as_str(), package["name"].as_str()) else {
            continue;
        };
        let library = array(&package["targets"]).iter().find_map(|target| {
            let kinds = array(&target["kind"]);
            kinds
                .iter()
                .any(|kind| matches!(kind.as_str(), Some("lib" | "rlib" | "dylib" | "proc-macro")))
                .then(|| target["name"].as_str().map(str::to_string))
                .flatten()
        });
        let path = library
            .unwrap_or_else(|| name.to_string())
            .replace('-', "_");
        by_id.insert(id.to_string(), (name.to_string(), path));
    }
    // Each node's normal dependencies, by package id.
    let mut normal: HashMap<String, Vec<String>> = HashMap::new();
    for node in array(&metadata["resolve"]["nodes"]) {
        let Some(id) = node["id"].as_str() else {
            continue;
        };
        let deps = array(&node["deps"])
            .iter()
            .filter(|dep| {
                array(&dep["dep_kinds"])
                    .iter()
                    .any(|kind| kind["kind"].is_null())
            })
            .filter_map(|dep| dep["pkg"].as_str().map(str::to_string))
            .collect();
        normal.insert(id.to_string(), deps);
    }
    array(&metadata["workspace_members"])
        .iter()
        .filter_map(|member| {
            let member = member.as_str()?;
            let (name, _) = by_id.get(member)?;
            let mut seen: HashSet<&str> = HashSet::new();
            let mut queue: Vec<&str> = vec![member];
            let mut paths = Vec::new();
            while let Some(id) = queue.pop() {
                for dep in normal.get(id).into_iter().flatten() {
                    let Some((dep_name, path)) = by_id.get(dep) else {
                        continue;
                    };
                    if is_engine(dep_name) || !seen.insert(dep) {
                        continue;
                    }
                    paths.push(path.clone());
                    queue.push(dep);
                }
            }
            paths.sort_unstable();
            paths.dedup();
            Some((name.clone(), paths))
        })
        .collect()
}

/// The features each package's manifest in the workspace in `dir` has, by
/// name (`cargo xtask api-text`, ticket 3413).
pub fn declared_features(
    dir: &Path,
    runner: &dyn Runner,
) -> Result<HashMap<String, HashSet<String>>, String> {
    Ok(packages(dir, runner)?
        .into_iter()
        .map(|(name, package)| (name, package.features))
        .collect())
}

/// `krate`'s public items in the workspace in `dir`, whose manifest of it has
/// the features `declared`, one per line.
pub fn listing(
    dir: &Path,
    krate: &ApiCrate,
    declared: &HashSet<String>,
    target_dir: &Path,
    runner: &dyn Runner,
) -> Result<Vec<String>, String> {
    let toolchain = format!("+{NIGHTLY}");
    let target_dir = target_dir.to_string_lossy();
    let mut args = vec![
        toolchain.as_str(),
        "public-api",
        "-p",
        krate.name,
        "--simplified",
    ];
    args.extend(krate.features.listing_args(declared));
    args.extend(["--target-dir", &target_dir]);
    let ran = run_ok(runner, dir, "cargo", &args)?;
    Ok(ran
        .stdout
        .lines()
        .map(str::trim_end)
        .filter(|line| !line.is_empty())
        .map(str::to_string)
        .collect())
}

/// `cargo-semver-checks`'s findings on `krate`, built with `features`,
/// against the base. Only the lints that need a major version run (ADR-0038
/// §4). Both sides build in [`SEMVER_TARGET_DIR`].
fn semver(
    root: &Path,
    krate: &str,
    features: &[&str],
    base_root: &Path,
    runner: &dyn Runner,
) -> Result<Vec<Finding>, String> {
    let base_root = base_root.to_string_lossy();
    let mut args = vec![
        "semver-checks",
        "check-release",
        "-p",
        krate,
        "--baseline-root",
        &base_root,
        "--release-type",
        "minor",
        "--color",
        "never",
    ];
    args.extend(features);
    let target_dir = root.join(SEMVER_TARGET_DIR);
    let target_dir = target_dir.to_string_lossy();
    let ran = runner.run_with_env(
        root,
        "cargo",
        &args,
        &[("CARGO_TARGET_DIR", target_dir.as_ref())],
    )?;
    match parse_semver(krate, &ran)? {
        (findings, None | Some(Bump::Major)) => Ok(findings),
        // `--release-type minor` can only ask for a major.
        (_, Some(Bump::Minor)) => Err(format!(
            "`cargo semver-checks` asked {krate} for a new minor version, which \
             `--release-type minor` already is"
        )),
    }
}

/// The version step `cargo semver-checks` asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bump {
    Minor,
    Major,
}

/// The findings in what `cargo semver-checks` printed, and the step its
/// `Summary` line asks for. A run that failed without asking for one (a
/// build error, a tool error) is an error, never "no break".
pub fn parse_semver(krate: &str, ran: &Ran) -> Result<(Vec<Finding>, Option<Bump>), String> {
    let findings = failures(&ran.stdout);
    let asks = [("major", Bump::Major), ("minor", Bump::Minor)]
        .into_iter()
        .find(|(word, _)| {
            ran.stderr
                .contains(&format!("semver requires new {word} version"))
        })
        .map(|(_, bump)| bump);
    match (ran.ok, findings.is_empty(), asks) {
        (true, true, None) | (false, false, Some(_)) => Ok((findings, asks)),
        _ => Err(format!(
            "`cargo semver-checks` failed on {krate} without naming a break:\n{}",
            ran.stderr.trim_end()
        )),
    }
}

/// Each `--- failure <lint>: … ---` block of `stdout`, with the items under
/// its `Failed in:`, each indented by two spaces. Warnings are not findings.
fn failures(stdout: &str) -> Vec<Finding> {
    let mut findings: Vec<Finding> = Vec::new();
    let mut in_failure = false;
    let mut in_items = false;
    for line in stdout.lines().map(str::trim_end) {
        if let Some(header) = line.strip_prefix("--- failure ") {
            let lint = header.split_once(':').map_or(header, |(lint, _)| lint);
            findings.push(Finding {
                lint: lint.to_string(),
                items: Vec::new(),
            });
            in_failure = true;
            in_items = false;
        } else if line.starts_with("--- ") {
            in_failure = false;
            in_items = false;
        } else if line == "Failed in:" {
            in_items = in_failure;
        } else if let (true, Some(item), Some(finding)) = (
            in_items,
            line.strip_prefix("  ")
                .filter(|item| !item.starts_with(' ')),
            findings.last_mut(),
        ) {
            finding.items.push(without_file(item).to_string());
        } else {
            in_items = false;
        }
    }
    findings
}

/// An item as a finding names it, without the file it was in.
fn without_file(item: &str) -> &str {
    [", previously in file ", " in file "]
        .iter()
        .find_map(|mark| item.split_once(mark).map(|(item, _)| item))
        .unwrap_or(item)
}

/// A warning for each crate whose listing lost lines with no semver finding:
/// a change `cargo-semver-checks` doesn't judge may still break a game.
pub fn lost_lines(crates: &[CrateApi]) -> Vec<String> {
    crates
        .iter()
        .filter(|c| c.findings.is_empty() && !c.removed.is_empty())
        .map(|c| {
            format!(
                "{}: {} removed line(s) cargo-semver-checks didn't call breaking: read them",
                c.name,
                c.removed.len()
            )
        })
        .collect()
}

/// The rule: a crate with a semver finding is a break, and a break needs a
/// `Breaking:` line naming the crate in the done ticket of `pr` (its title's
/// ticket, else its branch's). A game ticket's small change (`Game NNNN: …`)
/// and a move of the Shuyi Crew pin (`Crew pin: …`) add nothing to the
/// public API either. `done_ticket` reads a ticket in
/// `tickets/done/` by id.
pub fn rule(crates: &[CrateApi], pr: &Pr, done_ticket: &dyn Fn(&str) -> Option<String>) -> Verdict {
    let kind = pr.kind();
    if let Ok(PrKind::GameSmall(game)) = &kind
        && verdict(crates) == Label::Added
    {
        return Verdict::Fail(format!(
            "the PR is game ticket {game}'s small change (`Game {game}: …`), which adds \
             nothing to the public API. Write a ticket here for the addition (the \
             `write-ticket` skill), and title the PR `[NNNN] …`."
        ));
    }
    if let Ok(PrKind::CrewPin { from, to }) = &kind
        && verdict(crates) == Label::Added
    {
        return Verdict::Fail(format!(
            "the PR moves the Shuyi Crew pin ({from} → {to}), which adds nothing to the public \
             API. Write a ticket for the addition (the `write-ticket` skill), and adopt it \
             there (`adopt → NNNN` in docs/crew-pins.md)."
        ));
    }
    let breaking: Vec<&CrateApi> = crates.iter().filter(|c| !c.findings.is_empty()).collect();
    if breaking.is_empty() {
        return Verdict::Pass("no semver finding: the public API doesn't break.".to_string());
    }
    let breaks = describe_breaks(&breaking);
    let id = match kind {
        Ok(PrKind::Work(id)) => id,
        Ok(_) => {
            return Verdict::Fail(format!(
                "{} names no ticket's work, and a change with no ticket never breaks the \
                 public API (ADR-0038). Write a ticket for it (the `write-ticket` skill), \
                 and title the PR `[NNNN] …`.\n{breaks}",
                describe(pr)
            ));
        }
        Err(why) => return Verdict::Fail(format!("{why}\n{breaks}")),
    };
    let id = id.as_str();
    let Some(body) = done_ticket(id) else {
        return Verdict::Fail(format!(
            "ticket {id} is not in tickets/done/, so it has no `Breaking:` line.\n{breaks}"
        ));
    };
    let lines = breaking_lines(&body);
    let named: HashSet<&str> = lines.iter().flat_map(|line| named_crates(line)).collect();
    let unnamed: Vec<&str> = breaking
        .iter()
        .map(|c| c.name.as_str())
        .filter(|name| !named.contains(name))
        .collect();
    if unnamed.is_empty() {
        let recorded: Vec<&str> = breaking.iter().map(|c| c.name.as_str()).collect();
        return Verdict::Pass(format!(
            "ticket {id} has a `Breaking:` line for {}.",
            recorded.join(", ")
        ));
    }
    let mut examples = String::new();
    for name in &unnamed {
        let _ = writeln!(
            examples,
            "    Breaking: {name}: <item>: <what a game changes>"
        );
    }
    Verdict::Fail(format!(
        "ticket {id}'s `## Completion notes` have no `Breaking:` line naming {}. \
         Add one for each break, as:\n\n{examples}\n{breaks}",
        unnamed.join(", ")
    ))
}

/// The text of `file` at the revision `base`, or `None` when it has no such
/// file (or git can't read it).
fn base_file(root: &Path, base: &str, file: &str, runner: &dyn Runner) -> Option<String> {
    let spec = format!("{base}:{file}");
    runner
        .run(root, "git", &["show", &spec])
        .ok()
        .filter(|ran| ran.ok)
        .map(|ran| ran.stdout)
}

/// The files the head changed from `base`, the working tree's included.
fn changed_files(root: &Path, base: &str, runner: &dyn Runner) -> Result<Vec<String>, String> {
    let ran = run_ok(runner, root, "git", &["diff", "--name-only", base])?;
    Ok(ran
        .stdout
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_string)
        .collect())
}

/// The book's rule (ticket 2815): a change to the public API (a listing
/// diff or a semver finding) that changes no file under [`BOOK_DIRS`] needs
/// a `Book:` line in the done ticket of `pr`, saying why the book needs no
/// change. A PR for no ticket's work of this repository is skipped: a break
/// there already fails [`rule`]. Its words and its reading of the line are
/// `cargo xtask docs-rules`' ([`ways`], [`waived`], ticket 3534). `changed` is the files the PR changed;
/// `done_ticket` reads a ticket in `tickets/done/` by id.
pub fn book_rule(
    crates: &[CrateApi],
    pr: &Pr,
    changed: &[String],
    done_ticket: &dyn Fn(&str) -> Option<String>,
) -> Verdict {
    home_rule(&BOOK, crates, pr, changed, done_ticket)
}

/// The skill pack's rule (ticket 2877), [`book_rule`]'s twin: a change to
/// the public API (a listing diff or a semver finding) that changes no file
/// under [`SKILLS_DIRS`] needs a `Skills:` line in the done ticket of `pr`,
/// saying why no skill teaches the change. A public item a game names is
/// one the skills may teach, as the book does (`docs/README.md`'s row of
/// the skill pack); `cargo xtask docs-rules` asks for a skill only on a
/// schema, the template, a format or a problem code.
pub fn skills_rule(
    crates: &[CrateApi],
    pr: &Pr,
    changed: &[String],
    done_ticket: &dyn Fn(&str) -> Option<String>,
) -> Verdict {
    home_rule(&SKILLS, crates, pr, changed, done_ticket)
}

/// A home of the docs a change to the public API asks for: the book or the
/// skill pack.
struct Home {
    /// Its folders: a change under one is the home changed.
    dirs: &'static [&'static str],
    /// Its name in a sentence: "the book".
    name: &'static str,
    /// The part of it the docs map names for an item: "the chapter".
    part: &'static str,
    /// The line of the notes that says why it needs no change.
    mark: &'static str,
}

const BOOK: Home = Home {
    dirs: BOOK_DIRS,
    name: "the book",
    part: "the chapter",
    mark: "Book:",
};

const SKILLS: Home = Home {
    dirs: SKILLS_DIRS,
    name: "the skill pack",
    part: "the skill",
    mark: "Skills:",
};

/// [`book_rule`] and [`skills_rule`], for `home`.
fn home_rule(
    home: &Home,
    crates: &[CrateApi],
    pr: &Pr,
    changed: &[String],
    done_ticket: &dyn Fn(&str) -> Option<String>,
) -> Verdict {
    let Home {
        dirs,
        name,
        part,
        mark,
    } = home;
    if verdict(crates) == Label::None {
        return Verdict::Pass(format!("the public API didn't change, so {name} needn't."));
    }
    let in_home = changed
        .iter()
        .filter(|file| dirs.iter().any(|dir| file.starts_with(dir)))
        .count();
    if in_home > 0 {
        return Verdict::Pass(format!(
            "{name} changed with the public API ({in_home} file(s) under {}).",
            dirs.join(" or ")
        ));
    }
    let id = match pr.kind() {
        Ok(PrKind::Work(id)) => id,
        Ok(_) => {
            return Verdict::Pass(format!(
                "{} names no ticket's work, so no `{mark}` line is asked for.",
                describe(pr)
            ));
        }
        Err(why) => return Verdict::Fail(why),
    };
    let id = id.as_str();
    let changed_crates: Vec<&str> = crates
        .iter()
        .filter(|c| !c.removed.is_empty() || !c.added.is_empty() || !c.findings.is_empty())
        .map(|c| c.name.as_str())
        .collect();
    let what = format!("The public API of {}", changed_crates.join(", "));
    let ways = ways(&what, dirs, name, part, mark);
    match waived(id, done_ticket(id).as_deref(), mark, &ways) {
        Ok(said) => Verdict::Pass(said),
        Err(why) => Verdict::Fail(why),
    }
}

/// The features `head`'s default features gained over `base`'s, and those
/// they lost, each by name. A new order is no change.
pub fn default_changes(base: &[String], head: &[String]) -> (Vec<String>, Vec<String>) {
    let only = |these: &[String], those: &[String]| {
        let mut only: Vec<String> = these
            .iter()
            .filter(|feature| !those.contains(feature))
            .cloned()
            .collect();
        only.sort_unstable();
        only.dedup();
        only
    };
    (only(head, base), only(base, head))
}

/// What a `Behaviour:` line says of the default features (ticket 3798):
/// `` default features gain `<feature>` `` or `` … lose `<feature>` ``,
/// alone or followed by `: <more>`. Answers whether it is a gain, and the
/// feature. `shuyi changes` has its own reader of this form, and both are
/// tested on the examples of `tickets/README.md`.
fn default_form(line: &str) -> Option<(bool, &str)> {
    let (_crates, text) = line.strip_prefix("Behaviour:")?.split_once(':')?;
    let rest = text.trim().strip_prefix("default features ")?;
    let (gain, rest) = match rest.strip_prefix("gain `") {
        Some(rest) => (true, rest),
        None => (false, rest.strip_prefix("lose `")?),
    };
    let (feature, more) = rest.split_once('`')?;
    (more.is_empty() || more.starts_with(':')).then_some((gain, feature))
}

/// The default features' rule (ticket 3798): each feature a crate's default
/// features gained or lost needs a `Behaviour:` line of the fixed form
/// ([`default_form`]) in the done ticket of `pr`, naming the crate and the
/// feature, so that `shuyi changes` can point a game that turns the default
/// features off at its `Cargo.toml`. `None` when no default list changed. A
/// PR for no ticket's work is skipped, as [`book_rule`] skips it.
pub fn defaults_rule(
    crates: &[CrateApi],
    pr: &Pr,
    done_ticket: &dyn Fn(&str) -> Option<String>,
) -> Option<Verdict> {
    // Each change, as the crates it is in: one line may name them all.
    let mut changes: BTreeMap<(bool, &str), Vec<&str>> = BTreeMap::new();
    for krate in crates {
        let gained = krate.defaults_gained.iter().map(|f| (true, f.as_str()));
        let lost = krate.defaults_lost.iter().map(|f| (false, f.as_str()));
        for change in gained.chain(lost) {
            changes.entry(change).or_default().push(&krate.name);
        }
    }
    if changes.is_empty() {
        return None;
    }
    let id = match pr.kind() {
        Ok(PrKind::Work(id)) => id,
        Ok(_) => {
            return Some(Verdict::Pass(format!(
                "{} names no ticket's work, so no line is asked for.",
                describe(pr)
            )));
        }
        Err(why) => return Some(Verdict::Fail(why)),
    };
    let body = done_ticket(&id).unwrap_or_default();
    let lines = behaviour_lines(&body);
    let said: Vec<(Vec<&str>, bool, &str)> = lines
        .iter()
        .filter_map(|line| {
            let (gain, feature) = default_form(line)?;
            let crates = line.strip_prefix("Behaviour:")?;
            Some((named_crates(crates), gain, feature))
        })
        .collect();
    let mut missing = String::new();
    for ((gain, feature), mut names) in changes {
        names.retain(|name| {
            !said
                .iter()
                .any(|(crates, g, f)| *g == gain && *f == feature && crates.contains(name))
        });
        if !names.is_empty() {
            let verb = if gain { "gain" } else { "lose" };
            let _ = writeln!(
                missing,
                "    Behaviour: {}: default features {verb} `{feature}`",
                names.join(", ")
            );
        }
    }
    Some(if missing.is_empty() {
        Verdict::Pass(format!(
            "ticket {id} has a `Behaviour:` line for each change of a default list."
        ))
    } else {
        Verdict::Fail(format!(
            "the default features changed, and ticket {id}'s `## Completion notes` (in \
             tickets/done/) don't say so. A game that turns them off reads these lines in \
             `shuyi changes` (tickets/README.md, *Breaking changes*). Add:\n\n{missing}"
        ))
    })
}

/// The verdict of [`defaults_rule`] as the summary's last section, if a
/// default list changed.
fn defaults_section(defaults: Option<&Verdict>) -> String {
    match defaults {
        Some(Verdict::Pass(why)) => format!("\n**Default features:** {why}\n"),
        Some(Verdict::Fail(why)) => format!(
            "\n**Default features, fail:**\n\n```text\n{}\n```\n",
            why.trim_end()
        ),
        None => String::new(),
    }
}

/// The verdict of [`skills_rule`] as the summary's last section.
fn skills_section(skills: Option<&Verdict>) -> String {
    match skills {
        Some(Verdict::Pass(why)) => format!("\n**Skills:** {why}\n"),
        Some(Verdict::Fail(why)) => {
            format!("\n**Skills, fail:**\n\n```text\n{}\n```\n", why.trim_end())
        }
        None => String::new(),
    }
}

/// The PR, for a message: its branch, and its title when it has one.
fn describe(pr: &Pr) -> String {
    match pr.title {
        Some(title) => format!("the PR `{title}` (branch `{}`)", pr.branch),
        None => format!("branch `{}`", pr.branch),
    }
}

/// The crates a `Breaking:` line names: the comma-separated list before its
/// next `:`.
fn named_crates(line: &str) -> Vec<&str> {
    let rest = line.strip_prefix("Breaking:").unwrap_or(line);
    let crates = rest.split_once(':').map_or(rest, |(crates, _)| crates);
    crates
        .split(',')
        .map(|name| name.trim().trim_matches('`'))
        .filter(|name| !name.is_empty())
        .collect()
}

/// The breaking crates, their lints and items, one line each.
fn describe_breaks(breaking: &[&CrateApi]) -> String {
    let mut text = String::from("The breaks:\n");
    for krate in breaking {
        for finding in &krate.findings {
            for item in &finding.items {
                let _ = writeln!(text, "  {}: {}: {item}", krate.name, finding.lint);
            }
        }
    }
    text
}

/// The summary's Markdown: a table, a diff per changed crate, the warnings,
/// the rule's verdict and the book's.
pub fn summary(
    base: &str,
    crates: &[CrateApi],
    warnings: &[String],
    verdict: Option<&Verdict>,
    book: Option<&Verdict>,
) -> String {
    let mut out = format!(
        "## Public API\n\nAgainst `{base}`.\n\n\
         | Crate | Items removed | Items added | Semver findings |\n\
         | ----- | ------------- | ----------- | --------------- |\n"
    );
    for krate in crates {
        let (name, findings) = if krate.new {
            (format!("`{}` (new)", krate.name), "not checked".to_string())
        } else if let Some(why) = krate.unchecked {
            (
                format!("`{}`", krate.name),
                format!("{}, not run: {why}", krate.finding_items()),
            )
        } else {
            (
                format!("`{}`", krate.name),
                krate.finding_items().to_string(),
            )
        };
        let _ = writeln!(
            out,
            "| {name} | {} | {} | {findings} |",
            krate.removed.len(),
            krate.added.len()
        );
    }
    for warning in warnings {
        let _ = write!(out, "\n> **Warning:** {warning}.\n");
    }
    for krate in crates {
        for (line, path) in &krate.outside {
            let _ = write!(
                out,
                "\n**Outside crate, fail:** `{}` names `{path}`, which ADR-0119 doesn't \
                 allow there: `{line}`\n",
                krate.name
            );
        }
    }
    for krate in crates
        .iter()
        .filter(|c| !c.removed.is_empty() || !c.added.is_empty() || !c.findings.is_empty())
    {
        details(&mut out, krate);
    }
    out.push('\n');
    match verdict {
        Some(Verdict::Pass(why)) => {
            let _ = writeln!(out, "**Pass:** {why}");
        }
        Some(Verdict::Fail(why)) => {
            let _ = write!(out, "**Fail:**\n\n```text\n{}\n```\n", why.trim_end());
        }
        None => out.push_str("No `--pr-branch`: the rule was not checked.\n"),
    }
    match book {
        Some(Verdict::Pass(why)) => {
            let _ = writeln!(out, "\n**Book:** {why}");
        }
        Some(Verdict::Fail(why)) => {
            let _ = write!(
                out,
                "\n**Book, fail:**\n\n```text\n{}\n```\n",
                why.trim_end()
            );
        }
        None => {}
    }
    out
}

/// One crate's `<details>` block: its findings and its diff, cut at
/// [`DIFF_LIMIT`] lines.
fn details(out: &mut String, krate: &CrateApi) {
    let _ = write!(
        out,
        "\n<details><summary><code>{}</code>: {} removed, {} added</summary>\n\n",
        krate.name,
        krate.removed.len(),
        krate.added.len()
    );
    for finding in &krate.findings {
        let _ = writeln!(out, "- `{}`: {}", finding.lint, finding.items.join("; "));
    }
    if !krate.findings.is_empty() {
        out.push('\n');
    }
    let lines: Vec<String> = krate
        .removed
        .iter()
        .map(|line| format!("-{line}"))
        .chain(krate.added.iter().map(|line| format!("+{line}")))
        .collect();
    out.push_str("```diff\n");
    for line in lines.iter().take(DIFF_LIMIT) {
        let _ = writeln!(out, "{line}");
    }
    out.push_str("```\n");
    if lines.len() > DIFF_LIMIT {
        let _ = writeln!(out, "\nAnd {} more.", lines.len() - DIFF_LIMIT);
    }
    out.push_str("\n</details>\n");
}

/// Prints `summary` to `out` and appends it to `file` (CI's
/// `$GITHUB_STEP_SUMMARY`), creating the file if needed. An empty summary
/// (the comparison failed) writes nothing. The error says the file couldn't
/// be written.
pub fn write_summary(
    summary: &str,
    file: Option<&Path>,
    out: &mut dyn std::io::Write,
) -> Option<String> {
    if summary.is_empty() {
        return None;
    }
    // A summary that can't be printed is still in the file.
    let _ = writeln!(out, "{summary}");
    let path = file?;
    fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .and_then(|mut file| {
            std::io::Write::write_all(&mut file, format!("{summary}\n").as_bytes())
        })
        .err()
        .map(|e| format!("{}: {e}", path.display()))
}

/// Writes `label`'s word to `file` (CI's `api:` label reads it). No label
/// (the comparison failed) writes nothing. The error says the file couldn't
/// be written.
pub fn write_verdict(label: Option<Label>, file: Option<&Path>) -> Option<String> {
    let (label, path) = (label?, file?);
    fs::write(path, label.word())
        .err()
        .map(|e| format!("{}: {e}", path.display()))
}

/// The ticket `id` in `tickets/done/`, if it is there.
fn done_ticket(root: &Path, id: &str) -> Option<String> {
    let prefix = format!("{id}-");
    fs::read_dir(root.join("tickets/done"))
        .ok()?
        .filter_map(Result::ok)
        .find(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            name.starts_with(&prefix) && entry.path().extension().is_some_and(|ext| ext == "md")
        })
        .and_then(|entry| fs::read_to_string(entry.path()).ok())
}

pub mod constructors;
pub mod exhaustive;

#[cfg(test)]
mod tests;
