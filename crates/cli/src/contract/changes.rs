//! `changes`: what changed in the engine since a game's pin, read from the
//! change feed the engine's site publishes (`changes/changes.json`,
//! ADR-0169; its fields are in `docs/change-feed.md`), and where the game's
//! code holds what a migration renames (ADR-0171).
//!
//! It needs no game program: it reads the game's `Cargo.lock` (the first
//! folder up from the working folder that has one) for the engine's pin, a
//! commit or a release, or takes `--from`. The feed is fetched with `curl`
//! ([`Curl`], behind [`Fetch`]), the first op that reads the network, and
//! only the engine's own site; `--feed` gives it as a file instead. The
//! answer lists each entry past the pin, oldest first: its API lines, its
//! `Breaking:` and `Behaviour:` lines, and its migrations, each with the
//! call sites of its `find` strings in the game's code, data, scripts and
//! workflows (the files of `walk`), and each entry with the lines of the
//! game's `Cargo.toml` that miss a default feature (`defaults`). It is ok when none of them holds
//! anything for the game: the game's engine is current.

mod defaults;
mod lock;
mod walk;

use std::fmt::Write as _;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::codes;
use super::{Answer, Op};
pub use defaults::DefaultSite;
use defaults::Dependencies;
use lock::Pin;

/// The change feed on the engine's site ([`super::new::ENGINE_SITE`]).
pub const FEED_URL: &str = "https://shuyi.dev/changes/changes.json";

/// The feed's shape this reads (`schema` in `changes.json`).
pub const SCHEMA: u64 = 1;

/// How many characters of a sha the text shows.
const SHORT: usize = 12;

/// The fewest hex digits a sha given to `--from` or `--to` has.
const SHORTEST_SHA: usize = 7;

/// What `changes` reads.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
// An input: built with `default()` and its fields assigned, it may grow
// (ADR-0039).
#[non_exhaustive]
pub struct ChangesInput {
    /// The engine the game has: a commit (a sha, or 7 hex digits of it at
    /// least) or a release (`0.2.0`). None: the game's `Cargo.lock`'s pin.
    #[serde(default)]
    pub from: Option<String>,
    /// The engine to move to, as `from`. None: the feed's newest commit.
    #[serde(default)]
    pub to: Option<String>,
    /// The feed: a file (from the working folder) or a URL. None: the
    /// engine's site's, `changes/changes.json`.
    #[serde(default)]
    pub feed: Option<String>,
}

/// The place in the game's code a migration's `find` string occurs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
// `#[non_exhaustive]` (ADR-0039, kind 6): an answer's part, which the feed
// may grow.
#[non_exhaustive]
pub struct CallSite {
    /// The file, from the game's root, `/`-separated (`crates/game/src/lib.rs`).
    pub file: String,
    /// Its 1-based line.
    pub line: u32,
    /// Its 1-based column, in characters.
    pub column: u32,
    /// The line, trimmed.
    pub text: String,
}

/// An item whose listing line changed: its one line before and after.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
// `#[non_exhaustive]` (ADR-0039, kind 6): the feed grows fields.
#[non_exhaustive]
pub struct Changed {
    /// The item's path, a generic's parameters left out
    /// (`shuyi_core::timer::Timer::new`).
    pub path: String,
    /// Its line before (`cargo public-api --simplified`).
    pub old: String,
    /// Its line after.
    pub new: String,
}

/// What changed in one crate's public API.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
// `#[non_exhaustive]` (ADR-0039, kind 6): the feed grows fields.
#[non_exhaustive]
pub struct CrateApi {
    /// The crate's package name (`shuyi-core`).
    #[serde(rename = "crate")]
    pub krate: String,
    /// Its listing's lines removed.
    pub removed: Vec<String>,
    /// Its listing's lines added.
    pub added: Vec<String>,
    /// Its items whose one line changed.
    pub changed: Vec<Changed>,
}

/// A `Breaking:` or `Behaviour:` line of a ticket.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
// `#[non_exhaustive]` (ADR-0039, kind 6): the feed grows fields.
#[non_exhaustive]
pub struct Line {
    /// The ticket it is in (`2001`).
    pub ticket: String,
    /// The crates it names.
    pub crates: Vec<String>,
    /// The rest of it: the item, and what a game changes or sees.
    pub text: String,
}

/// A ticket's `migration` block, with where the game's code holds it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
// `#[non_exhaustive]` (ADR-0039, kind 6): the feed grows fields.
#[non_exhaustive]
pub struct Migration {
    /// The ticket it is in.
    pub ticket: String,
    /// The version it came in.
    pub since: String,
    /// What changes, in a sentence.
    pub what: String,
    /// The item before.
    pub old: String,
    /// The item after.
    pub new: String,
    /// A game's code before.
    pub before: String,
    /// The same code after.
    pub after: String,
    /// The strings in `before` that mark a call site.
    pub find: Vec<String>,
    /// Each place a `find` string occurs, at word boundaries, in the game's
    /// files (code, data, scripts and workflows): those in `*.rs` and
    /// `*.toml` files first, each part by string, file, line and column.
    pub found: Vec<CallSite>,
}

/// An entry of the feed past the game's pin: what one build of the
/// engine's site brought.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
// `#[non_exhaustive]` (ADR-0039, kind 6): the feed grows fields.
#[non_exhaustive]
pub struct Entry {
    /// The commit its range starts after; none for the feed's first entry.
    pub from: Option<String>,
    /// Its range's last commit.
    pub to: String,
    /// The engine's version at `to`.
    pub version: String,
    /// The pull requests of its commits past the game's pin (up to `to`
    /// of the answer).
    pub prs: Vec<u32>,
    /// Whether the answer's range starts or ends inside it: some of its
    /// changes may already be in the game's engine (or, with `to`, past
    /// it), since the feed doesn't say which commit made which.
    pub partial: bool,
    /// Each crate whose public API changed.
    pub api: Vec<CrateApi>,
    /// Its `Breaking:` lines.
    pub breaking: Vec<Line>,
    /// Its `Behaviour:` lines: a change a game sees with no break. The
    /// field is spelled the US way (ADR-0170); its key is the feed's,
    /// `behaviour`, and `behavior` reads too.
    #[serde(rename = "behaviour", alias = "behavior")]
    pub behavior: Vec<Line>,
    /// Its migrations, with their call sites in the game.
    pub migrations: Vec<Migration>,
    /// Where the game turns a crate's default features off without a
    /// feature a `Behaviour:` line says they gained.
    #[serde(default)]
    pub defaults: Vec<DefaultSite>,
}

/// What `changes` answers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
// `#[non_exhaustive]` (ADR-0039, kind 6): it grows with the feed.
#[non_exhaustive]
pub struct ChangesOutput {
    /// The engine the game has: the commit (or, older than the feed, the
    /// sha given) the range starts after.
    pub from: String,
    /// The commit the range ends at.
    pub to: String,
    /// The entries of the range with nothing a game sees, counted and not
    /// listed.
    pub quiet: u32,
    /// The others, oldest first.
    pub entries: Vec<Entry>,
}

// --- The feed, as `cargo xtask changes` writes it ----------------------

/// `changes.json`, as `cargo xtask changes` writes it (its `Entry` and
/// kin, `crates/xtask/src/changes.rs`). Fields it gains are skipped; a
/// test holds these types to its snapshot feed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Feed {
    pub schema: u64,
    pub repo: String,
    pub entries: Vec<FeedEntry>,
}

/// An entry of the feed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct FeedEntry {
    pub from: Option<String>,
    pub to: String,
    pub version: String,
    pub commits: Vec<FeedCommit>,
    pub api: Vec<CrateApi>,
    pub breaking: Vec<Line>,
    #[serde(rename = "behaviour")]
    pub behavior: Vec<Line>,
    pub migrations: Vec<FeedMigration>,
    pub quiet: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// A first-parent commit of `main` in an entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct FeedCommit {
    pub sha: String,
    pub date: String,
    pub subject: String,
    pub pr: Option<u64>,
    pub ticket: Option<String>,
    pub tag: Option<String>,
}

/// A migration block of the feed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct FeedMigration {
    pub ticket: String,
    pub since: String,
    pub what: String,
    pub old: String,
    pub new: String,
    pub before: String,
    pub after: String,
    pub find: Vec<String>,
}

/// Just the feed's `schema`, read before the rest.
#[derive(Deserialize)]
struct Schema {
    schema: u64,
}

/// The feed `text`, or why it can't be read: a `schema` other than
/// [`SCHEMA`] says to update the engine's tools.
pub(crate) fn read_feed(text: &str, from: &str) -> Result<Feed, String> {
    let schema: Schema =
        serde_json::from_str(text).map_err(|e| format!("{from}: not a change feed: {e}"))?;
    if schema.schema != SCHEMA {
        return Err(format!(
            "{from}: the feed's schema is {}, and this shuyi reads {SCHEMA}: update the \
             engine's tools (a newer shuyi), or read changes/index.md on the engine's site",
            schema.schema
        ));
    }
    serde_json::from_str(text).map_err(|e| format!("{from}: not a change feed: {e}"))
}

// --- Fetching it --------------------------------------------------------

/// How the feed is fetched from a URL: [`Curl`], or a test's.
pub trait Fetch {
    /// The text at `url`, or why it couldn't be fetched.
    fn fetch(&self, url: &str) -> Result<String, String>;

    /// The answer of GitHub's compare API at `url`: the one request
    /// [`Curl`] sends with `GITHUB_TOKEN`. By default, [`Fetch::fetch`].
    fn compare(&self, url: &str) -> Result<String, String> {
        self.fetch(url)
    }
}

/// The feed fetched with `curl`, which Windows 10 and
/// later, macOS and the Linux runners have: no HTTP client weighs on the
/// game's tools (ADR-0171). GitHub's compare API is asked the same way,
/// with `GITHUB_TOKEN` if it is set (ADR-0219).
#[derive(Debug, Clone, Copy, Default)]
pub struct Curl;

/// GitHub's API, the one host a token is sent to.
const GITHUB_API: &str = "https://api.github.com/";

/// The arguments of the feed's request: compressed, and given up on when it
/// stalls (under 1 kB a second for 30 seconds), however long the whole takes.
const FEED_ARGS: [&str; 8] = [
    "-fsSL",
    "--compressed",
    "--connect-timeout",
    "30",
    "--speed-limit",
    "1000",
    "--speed-time",
    "30",
];

/// What `curl` is given for `url`: its arguments, and the text it reads on
/// its standard input. A feed's request has [`FEED_ARGS`], and a `compare`
/// request 30 seconds in all. For a `compare` request (by its purpose, never
/// its URL's shape) to [`GITHUB_API`] alone, and only when `token`
/// (`GITHUB_TOKEN`) is set, the input is the `Authorization` header
/// (`-H @-`): a token is never in the arguments, which other programs on
/// the machine can read, never on a feed's request, and never sent to
/// another host.
pub(crate) fn curl_args(
    url: &str,
    compare: bool,
    token: Option<&str>,
) -> (Vec<String>, Option<String>) {
    let base: &[&str] = if compare {
        &["-fsSL", "--max-time", "30"]
    } else {
        &FEED_ARGS
    };
    let mut args: Vec<String> = base.iter().map(|a| (*a).to_owned()).collect();
    let mut input = None;
    if compare && url.starts_with(GITHUB_API) {
        args.push("-H".to_owned());
        args.push("Accept: application/vnd.github+json".to_owned());
        if let Some(token) = token.map(str::trim).filter(|t| !t.is_empty()) {
            args.push("-H".to_owned());
            args.push("@-".to_owned());
            input = Some(format!("Authorization: Bearer {token}\n"));
        }
    }
    args.push(url.to_owned());
    (args, input)
}

/// `curl` run with arguments and standard input: the text it answers, or
/// what it said on failure.
pub(crate) type Run<'a> = dyn Fn(&[String], Option<&str>) -> Result<String, String> + 'a;

/// `url` asked through `run`, as [`curl_args`] says. A `curl` built without
/// compression refuses `--compressed`, so such a refusal is tried once more
/// without it.
pub(crate) fn request(
    url: &str,
    compare: bool,
    token: Option<&str>,
    run: &Run,
) -> Result<String, String> {
    let (mut args, input) = curl_args(url, compare, token);
    match run(&args, input.as_deref()) {
        Err(said) if !compare && said.contains("option --compressed") => {
            args.retain(|a| a != "--compressed");
            run(&args, input.as_deref())
        }
        answer => answer,
    }
}

impl Fetch for Curl {
    fn fetch(&self, url: &str) -> Result<String, String> {
        curl(url, false)
    }

    fn compare(&self, url: &str) -> Result<String, String> {
        curl(url, true)
    }
}

/// `url` fetched with `curl`, as [`curl_args`] says for a `compare`
/// request or not.
fn curl(url: &str, compare: bool) -> Result<String, String> {
    let token = std::env::var("GITHUB_TOKEN").ok();
    request(url, compare, token.as_deref(), &run_curl)
}

/// The `curl` program run with `args`, `input` on its standard input.
fn run_curl(args: &[String], input: Option<&str>) -> Result<String, String> {
    let mut child = Command::new("curl")
        .args(args)
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("curl doesn't run: {e}"))?;
    if let (Some(text), Some(mut pipe)) = (input, child.stdin.take())
        && let Err(e) = pipe.write_all(text.as_bytes())
    {
        // Reaped before the error goes back: the MCP server lives on.
        drop(pipe);
        let _ = child.kill();
        let _ = child.wait();
        return Err(format!("curl doesn't read its header: {e}"));
    }
    // The pipe is dropped by now, so curl has seen its input end.
    let output = child
        .wait_with_output()
        .map_err(|e| format!("curl doesn't run: {e}"))?;
    if output.status.success() {
        return String::from_utf8(output.stdout).map_err(|e| format!("not UTF-8: {e}"));
    }
    let said = String::from_utf8_lossy(&output.stderr).trim().to_owned();
    Err(if said.is_empty() {
        format!("curl failed ({})", output.status)
    } else {
        said
    })
}

// --- Revisions ----------------------------------------------------------

/// Whether `text` is a sha, or a prefix of one: 7 to 40 hex digits.
pub(crate) fn is_sha(text: &str) -> bool {
    (SHORTEST_SHA..=40).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_hexdigit())
}

/// The first [`SHORT`] characters of `sha`.
pub(crate) fn short(sha: &str) -> &str {
    sha.get(..SHORT).unwrap_or(sha)
}

/// A revision of the engine, as `--from` and `--to` take it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Rev {
    /// A commit, or a prefix of its sha, lowercase.
    Sha(String),
    /// A release, `X.Y.Z`: the commit tagged `vX.Y.Z`.
    Version(String),
}

impl Rev {
    /// `text` as a revision: a version `X.Y.Z` (or `vX.Y.Z`), or a sha.
    pub(crate) fn parse(text: &str) -> Option<Rev> {
        let text = text.trim();
        let version = text.strip_prefix('v').unwrap_or(text);
        let parts: Vec<&str> = version.split('.').collect();
        if parts.len() == 3
            && parts
                .iter()
                .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
        {
            return Some(Rev::Version(version.to_owned()));
        }
        is_sha(text).then(|| Rev::Sha(text.to_ascii_lowercase()))
    }

    /// How an error writes it.
    fn said(&self) -> String {
        match self {
            Rev::Sha(sha) => sha.clone(),
            Rev::Version(version) => format!("v{version}"),
        }
    }
}

/// Where a commit is in the feed: its entry's index (newest first) and its
/// own in the entry's commits (oldest first).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Place {
    pub entry: usize,
    pub commit: usize,
}

/// The commit `rev` names in `entries`, if one: by its sha or a prefix, or
/// by its tag. A prefix that two commits share is an error.
pub(crate) fn locate(entries: &[FeedEntry], rev: &Rev) -> Result<Option<Place>, String> {
    let mut found: Vec<(Place, &str)> = Vec::new();
    for (e, entry) in entries.iter().enumerate() {
        for (c, commit) in entry.commits.iter().enumerate() {
            let hit = match rev {
                Rev::Sha(prefix) => commit.sha.to_ascii_lowercase().starts_with(prefix.as_str()),
                Rev::Version(version) => {
                    commit.tag.as_deref() == Some(format!("v{version}").as_str())
                }
            };
            if hit && !found.iter().any(|(_, sha)| *sha == commit.sha) {
                found.push((
                    Place {
                        entry: e,
                        commit: c,
                    },
                    &commit.sha,
                ));
            }
        }
    }
    match found.as_slice() {
        [] => Ok(None),
        [(place, _)] => Ok(Some(*place)),
        _ => Err(format!(
            "{} names {} commits of the feed: give more of its sha",
            rev.said(),
            found.len()
        )),
    }
}

// --- A commit in no entry: where it lies, by GitHub ----------------------

/// How a commit relates to a base, as GitHub's compare API says it
/// (`status`): the commit is `Ahead` of the base by `by` commits (it
/// descends from it), `Behind` it (an ancestor), `Diverged` from it, or
/// the same.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Relation {
    Ahead { by: u64 },
    Behind,
    Diverged,
    Identical,
}

/// Why GitHub gave no relation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum NoAnswer {
    /// The feed's `repo` isn't a `https://github.com/<owner>/<name>` URL.
    NotGitHub(String),
    /// A 404: GitHub has no such commit. Asking again won't help.
    NoSuchCommit(String),
    /// A 422: GitHub refused the request, for a prefix it won't take or
    /// because it is limiting requests. A wrong sha won't pass again; a
    /// right one may, later.
    Refused(String),
    /// No network, a rate limit (403 or 429), or an answer without
    /// `status`: asking again may.
    Unreachable(String),
    /// The feed names a commit that isn't a sha, so it isn't asked.
    BadFeed(String),
}

impl NoAnswer {
    /// What went wrong, in a few words.
    fn said(&self) -> String {
        match self {
            NoAnswer::NotGitHub(repo) => format!("the feed's repository, {repo}, isn't on GitHub"),
            NoAnswer::NoSuchCommit(e) | NoAnswer::Refused(e) | NoAnswer::Unreachable(e) => {
                e.clone()
            }
            NoAnswer::BadFeed(commit) => format!("the feed's commit {commit} isn't a sha"),
        }
    }
}

/// GitHub's compare answer, of which only these two fields are read.
#[derive(Deserialize)]
struct Compare {
    status: Option<String>,
    #[serde(default)]
    ahead_by: u64,
}

/// The `<owner>` and `<name>` of a `https://github.com/<owner>/<name>` URL.
pub(crate) fn github_repo(repo: &str) -> Option<(&str, &str)> {
    let path = repo
        .strip_prefix("https://github.com/")?
        .trim_end_matches('/');
    let path = path.strip_suffix(".git").unwrap_or(path);
    let (owner, name) = path.split_once('/')?;
    // A part all of dots (`.`, `..`) is a path step, not a name: curl would
    // walk it out of `repos/<owner>/<name>`.
    let fits = |part: &str| {
        !part.bytes().all(|b| b == b'.')
            && part
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
    };
    (fits(owner) && fits(name)).then_some((owner, name))
}

/// How `sha` relates to `base` in the feed's repository, asked of
/// GitHub's compare API (`compare/<base>...<sha>`) through `fetch`.
pub(crate) fn relation(
    feed: &Feed,
    base: &str,
    sha: &str,
    fetch: &dyn Fetch,
) -> Result<Relation, NoAnswer> {
    let Some((owner, name)) = github_repo(&feed.repo) else {
        return Err(NoAnswer::NotGitHub(feed.repo.clone()));
    };
    // Each is one segment of hex digits (or `main`), so the URL is a
    // compare, whatever the feed holds.
    for commit in [base, sha] {
        if commit != "main" && !is_sha(commit) {
            return Err(NoAnswer::BadFeed(commit.to_owned()));
        }
    }
    let url = format!("{GITHUB_API}repos/{owner}/{name}/compare/{base}...{sha}?per_page=1");
    let text = fetch.compare(&url).map_err(|e| {
        // `curl -f` says "The requested URL returned error: 404".
        if e.contains("error: 404") {
            NoAnswer::NoSuchCommit(e)
        } else if e.contains("error: 422") {
            NoAnswer::Refused(e)
        } else {
            NoAnswer::Unreachable(e)
        }
    })?;
    let compare: Compare = serde_json::from_str(&text)
        .map_err(|e| NoAnswer::Unreachable(format!("GitHub's compare answer doesn't read: {e}")))?;
    match compare.status.as_deref() {
        Some("ahead") => Ok(Relation::Ahead {
            by: compare.ahead_by,
        }),
        Some("behind") => Ok(Relation::Behind),
        Some("diverged") => Ok(Relation::Diverged),
        Some("identical") => Ok(Relation::Identical),
        Some(other) => Err(NoAnswer::Unreachable(format!(
            "GitHub's compare answered the status {other}"
        ))),
        None => Err(NoAnswer::Unreachable(
            "GitHub's compare answered no status".to_owned(),
        )),
    }
}

/// Where a commit in no entry of the feed lies.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Outside {
    /// On `main`, `by` commits past the feed's newest.
    PastEnd { by: u64 },
    /// Older than the feed's first commit.
    Older,
    /// Not on `main`: a branch's commit.
    OffMain,
    /// Inside the feed's span, not on `main`'s first parents: a commit of
    /// a branch a merge commit brought in.
    OffFirstParent,
    /// GitHub didn't say.
    Unknown(NoAnswer),
}

/// The index of the newest entry that holds a commit: an entry with none (an
/// old build run again wrote one) is passed over.
fn newest(entries: &[FeedEntry]) -> Option<usize> {
    entries.iter().position(|e| !e.commits.is_empty())
}

/// The feed's newest commit (the newest such entry's last) and its first (the
/// oldest entry's first), if it holds any.
fn ends(feed: &Feed) -> Option<(&FeedCommit, &FeedCommit)> {
    let newest = feed.entries[newest(&feed.entries)?].commits.last()?;
    let first = feed.entries.iter().rev().find_map(|e| e.commits.first())?;
    Some((newest, first))
}

/// Where `sha`, in no entry of `feed`, lies: asked of GitHub as
/// ADR-0219 says, never guessed.
fn outside(feed: &Feed, sha: &str, fetch: &dyn Fetch) -> Outside {
    let Some((newest, first)) = ends(feed) else {
        return Outside::Unknown(NoAnswer::Unreachable("the feed holds no commit".to_owned()));
    };
    // The feed's own commits are shas, never a branch: `main` is only ever
    // this function's own base.
    for commit in [&newest.sha, &first.sha] {
        if !is_sha(commit) {
            return Outside::Unknown(NoAnswer::BadFeed(commit.clone()));
        }
    }
    match relation(feed, &newest.sha, sha, fetch) {
        // It descends from the newest; so does a branch's commit.
        Ok(Relation::Ahead { by }) => match relation(feed, "main", sha, fetch) {
            Ok(Relation::Behind | Relation::Identical) => Outside::PastEnd { by },
            Ok(Relation::Ahead { .. } | Relation::Diverged) => Outside::OffMain,
            Err(e) => Outside::Unknown(e),
        },
        Ok(Relation::Behind) => match relation(feed, &first.sha, sha, fetch) {
            Ok(Relation::Behind) => Outside::Older,
            Ok(_) => Outside::OffFirstParent,
            Err(e) => Outside::Unknown(e),
        },
        Ok(Relation::Diverged) => Outside::OffMain,
        // The feed's newest commit is in the feed: GitHub and the feed
        // disagree, so neither is taken.
        Ok(Relation::Identical) => Outside::Unknown(NoAnswer::Unreachable(format!(
            "GitHub's compare found it the same as the feed's newest commit, {}, though no \
             entry holds it",
            short(&newest.sha)
        ))),
        Err(e) => Outside::Unknown(e),
    }
}

/// The day of a feed commit's `date` (`2026-12-05`).
fn day(date: &str) -> &str {
    date.get(..10).unwrap_or(date)
}

/// A commit and its day, as the errors and limits write it.
fn dated(commit: &FeedCommit) -> String {
    format!("{} ({})", short(&commit.sha), day(&commit.date))
}

/// Which argument gave a commit, for an error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Arg {
    /// The game's `Cargo.lock`'s pin.
    Lock,
    From,
    To,
}

impl Arg {
    /// How an error names it, before the sha.
    fn said(self) -> &'static str {
        match self {
            Arg::Lock => "the game's Cargo.lock pins",
            Arg::From => "--from",
            Arg::To => "--to",
        }
    }
}

/// The failed answer for `sha`, given by `arg`, that lies `where_` outside
/// `feed`: no list, since none would be right.
fn refuse(feed: &Feed, arg: Arg, sha: &str, where_: Outside) -> Answer<ChangesOutput> {
    let Some((newest, first)) = ends(feed) else {
        return failed(codes::FILE, "the feed holds no commit");
    };
    let who = format!("{} {}", arg.said(), short(sha));
    let usage = |error: String| {
        let answer = failed(codes::WRONG_ARGUMENTS, error);
        if arg == Arg::To {
            answer
        } else {
            answer.with_help(FROM_HELP)
        }
    };
    match where_ {
        Outside::PastEnd { by } => failed(
            codes::PAST_THE_FEED,
            format!(
                "{who}, {by} {} past the change feed's newest commit, {}, if it is main's own \
                 commit; one a merge commit brought in is never listed: give that merge commit \
                 once the feed holds it",
                if by == 1 { "commit" } else { "commits" },
                dated(newest)
            ),
        )
        .with_help(format!(
            "nothing past {} is known until the engine's site publishes newer entries: there is \
             no list to give yet",
            short(&newest.sha)
        )),
        Outside::Older => usage(format!(
            "{who} is older than the feed, which starts at {}",
            dated(first)
        )),
        Outside::OffMain => usage(format!(
            "{who} isn't on the engine's main: GitHub's compare finds it off main (a branch's \
             commit); give a commit of main"
        )),
        Outside::OffFirstParent => usage(format!(
            "{who} is inside the feed's span but not on main's first-parent line (a commit of a \
             pull request's branch): give the merge commit that brought it into main"
        )),
        Outside::Unknown(why) => {
            let help = match (&why, arg) {
                (NoAnswer::NoSuchCommit(_), Arg::Lock) => {
                    "GitHub has no such commit: check the engine's `source` line in the game's \
                     Cargo.lock; running it again won't help"
                        .to_owned()
                }
                (NoAnswer::NoSuchCommit(_), _) => {
                    "GitHub has no such commit: check the sha, or give all 40 digits of it; \
                     running it again won't help"
                        .to_owned()
                }
                (NoAnswer::Refused(_), Arg::Lock) => {
                    "GitHub refused the request: check the engine's `source` line in the game's \
                     Cargo.lock; if it is right, GitHub may be limiting requests, so run it again \
                     later"
                        .to_owned()
                }
                (NoAnswer::Refused(_), _) => {
                    "GitHub refused the request: check the sha, or give all 40 digits of it; if \
                     it is right, GitHub may be limiting requests, so run it again later"
                        .to_owned()
                }
                (NoAnswer::Unreachable(_), _) => {
                    "run it again with the network; after a rate limit (403 or 429), with \
                     `GITHUB_TOKEN` set"
                        .to_owned()
                }
                (NoAnswer::BadFeed(_), _) => {
                    "the feed is broken: give one the engine's site published (`--feed`), or \
                     wait for the site to publish a good one"
                        .to_owned()
                }
                (NoAnswer::NotGitHub(repo), _) => format!(
                    "the feed's repository, {repo}, isn't on GitHub, so it can't be asked where \
                     the commit lies"
                ),
            };
            failed(
                codes::UNPLACED,
                format!(
                    "{who}, in no entry of the change feed, which runs from {} to {}: it may be \
                     newer than the feed or older than its start, and GitHub didn't say which \
                     ({})",
                    dated(first),
                    dated(newest),
                    why.said()
                ),
            )
            .with_help(help)
        }
    }
}

// --- The op -------------------------------------------------------------

/// The first folder from `cwd` up that holds a `Cargo.lock`.
fn game_root(cwd: &Path) -> Option<PathBuf> {
    cwd.ancestors()
        .find(|dir| dir.join("Cargo.lock").is_file())
        .map(Path::to_path_buf)
}

/// A failed answer of `changes`.
fn failed(code: codes::Code, error: impl Into<String>) -> Answer<ChangesOutput> {
    Answer::failed(Op::Changes, code, error)
}

/// What `--from` must be, for the help of an answer without one.
const FROM_HELP: &str = "give `--from <sha | X.Y.Z>`: the engine's commit (7 hex digits at \
                         least) or release the game has";

/// The feed's text, as `feed` names it: a file from `cwd`, or a URL
/// fetched with `fetch` ([`FEED_URL`] if none), and how an error names it.
fn feed_text(
    feed: Option<&str>,
    cwd: &Path,
    fetch: &dyn Fetch,
) -> Result<(String, String), String> {
    let feed = feed.unwrap_or(FEED_URL);
    if feed.starts_with("https://") || feed.starts_with("http://") {
        let text = fetch.fetch(feed).map_err(|e| format!("{feed}: {e}"))?;
        return Ok((text, feed.to_owned()));
    }
    let text = fs::read_to_string(cwd.join(feed)).map_err(|e| format!("{feed}: {e}"))?;
    Ok((text, feed.to_owned()))
}

/// `changes` in the working folder `cwd`, the feed fetched with [`Curl`].
pub fn changes(input: &ChangesInput, cwd: &Path) -> Answer<ChangesOutput> {
    changes_with(input, cwd, &Curl)
}

/// `changes` in `cwd`, a feed at a URL fetched with `fetch`.
pub fn changes_with(input: &ChangesInput, cwd: &Path, fetch: &dyn Fetch) -> Answer<ChangesOutput> {
    let parse = |flag: &str, given: &str| {
        Rev::parse(given).ok_or_else(|| {
            format!("--{flag} {given}: a commit (7 to 40 hex digits) or a release (X.Y.Z)")
        })
    };
    let from = match input.from.as_deref().map(|f| parse("from", f)).transpose() {
        Ok(from) => from,
        Err(e) => return failed(codes::WRONG_ARGUMENTS, e).with_help(FROM_HELP),
    };
    let to = match input.to.as_deref().map(|t| parse("to", t)).transpose() {
        Ok(to) => to,
        Err(e) => return failed(codes::WRONG_ARGUMENTS, e),
    };
    let root = game_root(cwd);
    // The pin, from the lock if not given: whether the caller gave it.
    let (from, given) = match from {
        Some(from) => (from, true),
        None => match pin_from_lock(root.as_deref()) {
            Ok(from) => (from, false),
            Err(answer) => return *answer,
        },
    };
    let (text, named) = match feed_text(input.feed.as_deref(), cwd, fetch) {
        Ok(read) => read,
        Err(e) => {
            return failed(codes::FILE, e).with_help(
                "check the network, or give the feed as a file: `--feed <changes.json>`",
            );
        }
    };
    let feed = match read_feed(&text, &named) {
        Ok(feed) => feed,
        Err(e) => return failed(codes::FILE, e),
    };
    let sources = walk::sources(root.as_deref().unwrap_or(cwd));
    answer(&feed, &from, given, to.as_ref(), &sources, fetch)
}

/// The engine's pin in the `Cargo.lock` of `root`, as a revision, or the
/// failed answer that says to give `--from`.
fn pin_from_lock(root: Option<&Path>) -> Result<Rev, Box<Answer<ChangesOutput>>> {
    let wrong = |e: String| Box::new(failed(codes::WRONG_ARGUMENTS, e).with_help(FROM_HELP));
    let Some(root) = root else {
        return Err(wrong(
            "no Cargo.lock here or above, and no --from: the game's pin is in its Cargo.lock"
                .to_owned(),
        ));
    };
    let path = root.join("Cargo.lock");
    let text = fs::read_to_string(&path)
        .map_err(|e| Box::new(failed(codes::FILE, format!("{}: {e}", path.display()))))?;
    match lock::pin(&text) {
        Ok(Pin::Rev(sha)) => Ok(Rev::Sha(sha)),
        Ok(Pin::Release(version)) => Ok(Rev::Version(version)),
        Ok(Pin::Path) => Err(wrong(
            "Cargo.lock has the engine from a path (a checkout), which names no commit: \
             give --from, the checkout's commit"
                .to_owned(),
        )),
        Err(e) => Err(wrong(format!("{e}: give --from"))),
    }
}

/// The range `from` (given by the caller if `given`) to `to` (or the
/// newest) of `feed`, with the call sites of its migrations in `sources`.
/// A sha in no entry is placed by asking GitHub through `fetch`.
fn answer(
    feed: &Feed,
    from: &Rev,
    given: bool,
    to: Option<&Rev>,
    sources: &[walk::Source],
    fetch: &dyn Fetch,
) -> Answer<ChangesOutput> {
    let entries = &feed.entries;
    let Some(at) = newest(entries) else {
        return failed(codes::FILE, "the feed holds no commit");
    };
    let newest = &entries[at];
    let last = newest.commits.len() - 1;
    let to_place = match to {
        None => Place {
            entry: at,
            commit: last,
        },
        Some(rev) => match locate(entries, rev) {
            Ok(Some(place)) => place,
            Ok(None) => {
                if let Rev::Sha(sha) = rev {
                    return refuse(feed, Arg::To, sha, outside(feed, sha, fetch));
                }
                return failed(
                    codes::WRONG_ARGUMENTS,
                    format!("--to {}: no commit of the feed", rev.said()),
                );
            }
            Err(e) => return failed(codes::WRONG_ARGUMENTS, e),
        },
    };
    let to_sha = entries[to_place.entry].commits[to_place.commit].sha.clone();
    let mut limits = Vec::new();
    if to.is_none() {
        let end = &newest.commits[last];
        limits.push(format!(
            "the feed ends at {}, {}",
            short(&end.sha),
            day(&end.date)
        ));
    }
    let from_place = match locate(entries, from) {
        Ok(place) => place,
        Err(e) => return failed(codes::WRONG_ARGUMENTS, e),
    };
    let oldest = entries.last().unwrap_or(newest);
    let from_sha = match (from_place, from) {
        (Some(place), _) => entries[place.entry].commits[place.commit].sha.clone(),
        (None, Rev::Sha(sha)) => match outside(feed, sha, fetch) {
            // GitHub says it is older than the feed's first commit, and
            // the feed starts there (`from: null`): every entry is new.
            Outside::Older if oldest.from.is_none() => {
                limits.push(format!(
                    "your engine ({}) is older than the feed, which starts at {} ({}); the \
                     changelog says what came before",
                    short(sha),
                    short(&oldest.to),
                    oldest.version
                ));
                sha.clone()
            }
            where_ => {
                let arg = if given { Arg::From } else { Arg::Lock };
                return refuse(feed, arg, sha, where_);
            }
        },
        (None, rev) => {
            let whose = if given {
                "--from"
            } else {
                "the game's Cargo.lock pins"
            };
            return failed(
                codes::WRONG_ARGUMENTS,
                format!("{whose} {}: no commit of the feed", rev.said()),
            )
            .with_help(FROM_HELP);
        }
    };
    if let Some(f) = from_place
        && (f.entry < to_place.entry || (f.entry == to_place.entry && f.commit > to_place.commit))
    {
        return failed(
            codes::WRONG_ARGUMENTS,
            format!(
                "--to {} is older than the engine the game has, {}",
                short(&to_sha),
                short(&from_sha)
            ),
        );
    }
    let (quiet, listed) = range(entries, from_place, to_place, sources);
    if listed.iter().any(has_api_lines) {
        limits.push(
            "the API's lines carry no call sites: the compiler finds those once the pin moves"
                .to_owned(),
        );
    }
    let ok = listed.iter().all(|e| !holds_anything(e));
    let output = ChangesOutput {
        from: from_sha,
        to: to_sha,
        quiet,
        entries: listed,
    };
    Answer::new(Op::Changes, ok, output, limits)
}

/// The entries of `entries` from `to`'s down to `from`'s (the oldest, if
/// `from` is older than the feed), oldest first: how many are quiet, and
/// the others, with the call sites of their migrations in `sources`.
fn range(
    entries: &[FeedEntry],
    from: Option<Place>,
    to: Place,
    sources: &[walk::Source],
) -> (u32, Vec<Entry>) {
    let dependencies = Dependencies::read(sources);
    let mut quiet = 0;
    let mut listed = Vec::new();
    let bottom = from.map_or(entries.len() - 1, |f| f.entry);
    for i in (to.entry..=bottom).rev() {
        let entry = &entries[i];
        let Some(end_of_entry) = entry.commits.len().checked_sub(1) else {
            continue;
        };
        // Its commits in the range.
        let start = match from {
            Some(f) if f.entry == i => f.commit + 1,
            _ => 0,
        };
        let end = if i == to.entry {
            to.commit
        } else {
            end_of_entry
        };
        if start > end {
            continue;
        }
        if entry.quiet {
            quiet += 1;
            continue;
        }
        listed.push(Entry {
            from: entry.from.clone(),
            to: entry.to.clone(),
            version: entry.version.clone(),
            prs: entry.commits[start..=end]
                .iter()
                .filter_map(|c| c.pr.and_then(|pr| u32::try_from(pr).ok()))
                .collect(),
            partial: start > 0 || end < end_of_entry,
            api: entry.api.clone(),
            breaking: entry.breaking.clone(),
            behavior: entry.behavior.clone(),
            migrations: entry
                .migrations
                .iter()
                .map(|m| migration(m, sources))
                .collect(),
            defaults: dependencies.sites(&entry.behavior),
        });
    }
    (quiet, listed)
}

/// The feed's migration `m`, with its call sites in `sources`.
fn migration(m: &FeedMigration, sources: &[walk::Source]) -> Migration {
    let mut found: Vec<CallSite> = m
        .find
        .iter()
        .flat_map(|find| walk::call_sites(find, sources))
        .collect();
    // Stable: the order within each half stays.
    found.sort_by_key(|site| !walk::is_code(&site.file));
    Migration {
        ticket: m.ticket.clone(),
        since: m.since.clone(),
        what: m.what.clone(),
        old: m.old.clone(),
        new: m.new.clone(),
        before: m.before.clone(),
        after: m.after.clone(),
        find: m.find.clone(),
        found,
    }
}

/// Whether `entry` has a line of the public API.
fn has_api_lines(entry: &Entry) -> bool {
    entry
        .api
        .iter()
        .any(|c| !c.removed.is_empty() || !c.added.is_empty() || !c.changed.is_empty())
}

/// Whether `entry` holds something for the game: a `Breaking:` or
/// `Behaviour:` line, an API line, or a call site of a migration.
fn holds_anything(entry: &Entry) -> bool {
    !entry.breaking.is_empty()
        || !entry.behavior.is_empty()
        || has_api_lines(entry)
        || entry.migrations.iter().any(|m| !m.found.is_empty())
}

// --- The command line ---------------------------------------------------

/// Reads `changes`'s arguments (not `--json`): `--from`, `--to` and
/// `--feed`, each with its value, each once.
pub fn parse_args(args: &[String]) -> Result<ChangesInput, String> {
    let mut input = ChangesInput::default();
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        let slot = match arg.as_str() {
            "--from" => &mut input.from,
            "--to" => &mut input.to,
            "--feed" => &mut input.feed,
            flag if flag.starts_with("--") => return Err(format!("no flag {flag}")),
            other => return Err(format!("{other}: changes takes only flags")),
        };
        let value = rest.next().ok_or_else(|| format!("{arg} takes a value"))?;
        if slot.replace(value.clone()).is_some() {
            return Err(format!("{arg} given twice"));
        }
    }
    Ok(input)
}

/// `changes`'s usage, with `command` as the tool's name.
pub fn usage(command: &str) -> String {
    format!(
        "usage: {command} changes [--from <sha | X.Y.Z>] [--to <sha | X.Y.Z>] [--feed <file | URL>] [--json]\n\n\
         What changed in the engine since the game's pin (its Cargo.lock's commit or release,\n\
         or --from), up to the feed's newest commit (or --to): each entry's API lines, its\n\
         Breaking: and Behaviour: lines and its migrations, with each place the game's files\n\
         hold what a migration renames. It reads the change feed on the engine's site\n\
         ({FEED_URL}), or --feed. Ok when nothing is new."
    )
}

/// A `Breaking:` or `Behaviour:` line, for people.
fn line_text(out: &mut String, kind: &str, line: &Line) {
    let mut whose = vec![line.ticket.as_str()];
    whose.extend(line.crates.iter().map(String::as_str));
    // Writing to a `String` can't fail.
    let _ = writeln!(out, "- {kind} ({}): {}", whose.join(", "), line.text);
}

/// A fenced block of `text`, with `lang`.
fn fenced(out: &mut String, lang: &str, text: &str) {
    let _ = writeln!(out, "```{lang}\n{}\n```\n", text.trim_end());
}

/// One entry, for people.
fn entry_text(out: &mut String, entry: &Entry) {
    let from = entry.from.as_deref().map_or("", short);
    if !out.ends_with("\n\n") {
        out.push('\n');
    }
    let _ = writeln!(out, "## {from}..{} ({})\n", short(&entry.to), entry.version);
    if !entry.prs.is_empty() {
        let prs: Vec<String> = entry.prs.iter().map(|pr| format!("#{pr}")).collect();
        let _ = writeln!(out, "PRs: {}\n", prs.join(", "));
    }
    if entry.partial {
        out.push_str(
            "Partial: the range starts or ends inside this entry, so some of it may already \
             be in your engine.\n\n",
        );
    }
    for krate in &entry.api {
        let _ = writeln!(out, "### {}\n", krate.krate);
        if !krate.changed.is_empty() {
            let diff: Vec<String> = krate
                .changed
                .iter()
                .map(|c| format!("- {}\n+ {}", c.old, c.new))
                .collect();
            fenced(out, "diff", &diff.join("\n"));
        }
        for (name, lines) in [("Removed", &krate.removed), ("Added", &krate.added)] {
            if !lines.is_empty() {
                let _ = writeln!(out, "{name}:\n");
                fenced(out, "text", &lines.join("\n"));
            }
        }
    }
    if !entry.breaking.is_empty() || !entry.behavior.is_empty() {
        for line in &entry.breaking {
            line_text(out, "Breaking", line);
        }
        for line in &entry.behavior {
            line_text(out, "Behaviour", line);
        }
        out.push('\n');
    }
    for site in &entry.defaults {
        let _ = writeln!(
            out,
            "- `{}:{}`: `{}` has its default features off and doesn't name `{}`, which the \
             engine's default build now has: name it to keep that build, or leave it off",
            site.file, site.line, site.krate, site.feature
        );
    }
    if !entry.defaults.is_empty() {
        out.push('\n');
    }
    for migration in &entry.migrations {
        let _ = writeln!(
            out,
            "### Migration ({}): {}\n",
            migration.ticket, migration.what
        );
        out.push_str("Before:\n\n");
        fenced(out, "rust", &migration.before);
        out.push_str("After:\n\n");
        fenced(out, "rust", &migration.after);
        if migration.find.iter().all(String::is_empty) {
            out.push_str(
                "Call sites: not searched (this migration has no find strings): look for its \
                 \"before\" by hand.\n\n",
            );
        } else if migration.found.is_empty() {
            out.push_str("Call sites: none in this game's code, data, scripts and workflows.\n\n");
        } else {
            out.push_str("Call sites:\n\n");
            let sites: Vec<String> = migration
                .found
                .iter()
                .map(|s| format!("{}:{}:{}: {}", s.file, s.line, s.column, s.text))
                .collect();
            fenced(out, "text", &sites.join("\n"));
        }
    }
}

/// What `changes` found, for an agent or a person: Markdown, a first line
/// with the range, then each entry.
pub fn text(output: &ChangesOutput) -> String {
    let count = output.entries.len() + output.quiet as usize;
    let mut out = format!(
        "the engine: {} to {}, {count} {} ({} quiet)\n",
        short(&output.from),
        short(&output.to),
        if count == 1 { "entry" } else { "entries" },
        output.quiet
    );
    for entry in &output.entries {
        entry_text(&mut out, entry);
    }
    if !output.entries.iter().any(holds_anything) {
        out.push_str("\nNothing to change: the game's engine is current.\n");
    }
    out
}

#[cfg(test)]
mod tests;
