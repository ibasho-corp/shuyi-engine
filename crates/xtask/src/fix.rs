//! `cargo xtask fix`: one owner for a failure many sessions see (ticket
//! 3755).
//!
//! On 2026-12-03 `main` went red, and every session that ran the gates
//! asked Nick who would fix it, though one already was. Here a failure gets
//! a key, computed from what failed and never chosen ([`keys`]), and the
//! session that fixes it takes the ref `refs/shuyi/fixes/<key>` on `origin`
//! ([`PREFIX`]). Creating a ref that doesn't exist is atomic (a push with
//! an empty lease, as [`crate::refs`] reserves an id), so the first claim
//! wins and the others read it: `who`, then `wait` until it lands, is
//! released, or goes stale. The ref is all the state: no server, no bot.
//!
//! The ref points at a commit of the empty tree, made for it and reachable
//! from no branch, whose message is the claim's [`Record`]: the owner's
//! branch, its PR, the `main` commit the failure was seen on, the reason,
//! its state and when it was last renewed. The owner's `fix` commands and
//! its pushes (the pre-push hook runs `fix renew`) rewrite it with the
//! time; one not renewed goes stale ([`stale`]) and can be taken over, by
//! a push leased on the old commit, so of two takers one wins and a
//! renewal that lands first makes the takeover fail.
//!
//! `cargo xtask gates` computes the keys of each gate that fails and says,
//! on its line of the summary, who is fixing it ([`gate_lines`]).

use std::fmt::Write as _;
use std::path::Path;
use std::time::Duration;

use sha2::{Digest as _, Sha256};

use crate::api::{Ran, Runner};
use crate::ids;
use crate::refs::{self, Pushed};

/// Where the claims live on `origin`.
pub const PREFIX: &str = "refs/shuyi/fixes/";
/// `claim`'s exit status when another holds the key.
pub const TAKEN: u8 = 3;
/// How long a claim lasts unrenewed when its branch has no open PR.
pub const UNRENEWED: u64 = 2 * 3600;
/// How long a claim lasts unrenewed whatever its PR.
pub const UNRENEWED_WITH_PR: u64 = 24 * 3600;
/// How often `wait` asks `origin`.
pub const POLL: Duration = Duration::from_secs(60);
/// How many failed reads in a row `wait` takes before it stops.
const READ_FAILURES: u32 = 5;
/// The hex digits of a key's hash.
const HASH_DIGITS: usize = 12;
/// The most keys a gate's summary line names.
const KEYS_SHOWN: usize = 8;

// -- the key --

/// A failure's key, and the normalised lines it was made from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Key {
    /// `<gate's slug>-<12 hex digits>`: `sound-footprint-3fa9c1d20b7e`.
    pub key: String,
    pub lines: Vec<String>,
}

/// The places a failure's text names that differ between two sessions:
/// the repository's root (taken out), and the temporary folders (each
/// folder under one made `<tmp>`).
#[derive(Debug, Clone, Default)]
pub struct Places {
    pub roots: Vec<String>,
    pub temps: Vec<String>,
}

impl Places {
    /// `root`, and this system's temporary folder.
    pub fn of(root: &Path) -> Self {
        Self {
            roots: vec![root.display().to_string()],
            temps: vec![std::env::temp_dir().display().to_string(), "/tmp".into()],
        }
    }
}

/// The keys of `gate`'s failure `output`: one per failed test (`test …
/// FAILED`) when there are any; else one per diagnostic (an `error` line
/// with its location, the `--> file` line under it) and per file of a
/// `cargo fmt --check` diff (`Diff in <file>`); else one of the whole
/// output. Each is the gate's name, then its lines normalised
/// ([`normalise`]), sorted and hashed, so two sessions that see one
/// failure compute one key, and a diagnostic seen alone or beside another
/// has the same key.
pub fn keys(gate: &str, output: &str, places: &Places) -> Vec<Key> {
    let lines: Vec<String> = output.lines().map(|l| normalise(l, places)).collect();
    let mut groups = failed_tests(&lines);
    if groups.is_empty() {
        groups = diagnostics(&lines);
    }
    if groups.is_empty() {
        let whole: Vec<String> = lines
            .into_iter()
            .filter(|line| !line.trim().is_empty() && !is_progress(line))
            .collect();
        if !whole.is_empty() {
            groups.push(whole);
        }
    }
    let mut keys: Vec<Key> = groups
        .into_iter()
        .map(|mut lines| {
            lines.sort();
            lines.dedup();
            Key {
                key: key_of(gate, &lines),
                lines,
            }
        })
        .collect();
    keys.sort_by(|a, b| a.key.cmp(&b.key));
    keys.dedup_by(|a, b| a.key == b.key);
    keys
}

/// `gate`'s slug and the first [`HASH_DIGITS`] hex digits of the SHA-256
/// of its name and `lines`.
fn key_of(gate: &str, lines: &[String]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(gate.as_bytes());
    for line in lines {
        hasher.update(b"\n");
        hasher.update(line.as_bytes());
    }
    let hex = hasher
        .finalize()
        .iter()
        .fold(String::new(), |mut hex, byte| {
            let _ = write!(hex, "{byte:02x}");
            hex
        });
    format!("{}-{}", slug(gate), &hex[..HASH_DIGITS])
}

/// `gate`'s name in a key: lower case, each run of other characters one
/// `-`.
pub fn slug(gate: &str) -> String {
    let mut out = String::new();
    for c in gate.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_string()
}

/// Whether `key` has a key's shape: a slug, `-`, then the hash.
pub fn is_key(key: &str) -> bool {
    key.rsplit_once('-').is_some_and(|(gate, hash)| {
        !gate.is_empty()
            && gate
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            && hash.len() == HASH_DIGITS
            && hash
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    })
}

/// One group per `test <name> ... FAILED` line.
fn failed_tests(lines: &[String]) -> Vec<Vec<String>> {
    lines
        .iter()
        .filter_map(|line| {
            let name = line.trim().strip_prefix("test ")?.strip_suffix("FAILED")?;
            let name = name.trim_end().strip_suffix("...")?.trim();
            Some(vec![format!("test {name} FAILED")])
        })
        .collect()
}

/// cargo's lines that sum up the errors above them: their counts differ
/// between a run with one error and one with two.
const SUMMARIES: &[&str] = &[
    "error: could not compile",
    "error: test failed",
    "error: aborting due to",
    "error: process didn't exit",
    "error: could not document",
];

fn starts_a_diagnostic(line: &str) -> bool {
    let line = line.trim_start();
    line.starts_with("error") || line.starts_with("warning")
}

/// One group per `error` line (but cargo's [`SUMMARIES`]) with the `-->`
/// line under it, and per `Diff in <file>` line.
fn diagnostics(lines: &[String]) -> Vec<Vec<String>> {
    let mut found = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let line = line.trim();
        if let Some(file) = line.strip_prefix("Diff in ") {
            let file = file.split(" at line").next().unwrap_or(file);
            found.push(vec![format!("Diff in {}", file.trim_end_matches(':'))]);
            continue;
        }
        if !(line.starts_with("error:") || line.starts_with("error["))
            || SUMMARIES.iter().any(|summary| line.starts_with(summary))
        {
            continue;
        }
        let mut group = vec![line.to_string()];
        if let Some(at) = lines[i + 1..]
            .iter()
            .take_while(|l| !l.trim().is_empty() && !starts_a_diagnostic(l))
            .find_map(|l| l.trim_start().strip_prefix("--> "))
        {
            group.push(format!("--> {}", at.trim()));
        }
        found.push(group);
    }
    found
}

/// cargo's progress lines, which a run that builds prints and one that
/// doesn't leaves out.
fn is_progress(line: &str) -> bool {
    const WORDS: &[&str] = &[
        "Compiling ",
        "Checking ",
        "Finished ",
        "Running ",
        "Blocking ",
        "Downloaded ",
        "Downloading ",
        "Updating ",
        "Locking ",
        "Documenting ",
        "Fresh ",
        "Doc-tests ",
    ];
    let line = line.trim_start();
    WORDS.iter().any(|word| line.starts_with(word))
}

/// `line` with what differs between two sessions' runs of one failure
/// taken out: `\` made `/`, the repository's root, each temporary folder
/// (`<tmp>`), a file's line and column (`lib.rs:12:5`, `line 12`), times
/// (`<time>`, `<t>`) and long numbers such as run ids (`<n>`).
pub fn normalise(line: &str, places: &Places) -> String {
    let mut text = line.trim_end().replace('\\', "/").replace("//?/", "");
    for root in &places.roots {
        let root = root.replace('\\', "/").replace("//?/", "");
        let root = root.trim_end_matches('/');
        if !root.is_empty() {
            text = cut(&text, &format!("{root}/"), "", false);
        }
    }
    for temp in &places.temps {
        let temp = temp.replace('\\', "/").replace("//?/", "");
        let temp = temp.trim_end_matches('/');
        if !temp.is_empty() {
            text = cut(&text, &format!("{temp}/"), "<tmp>", true);
        }
    }
    numbers(&text)
}

/// `text` with each occurrence of `needle` (ASCII case aside) made `with`,
/// and with the folder name after it too when `segment`.
fn cut(text: &str, needle: &str, with: &str, segment: bool) -> String {
    let lower = text.to_ascii_lowercase();
    let needle = needle.to_ascii_lowercase();
    let mut out = String::new();
    let mut at = 0;
    while let Some(found) = lower[at..].find(&needle) {
        let start = at + found;
        out.push_str(&text[at..start]);
        out.push_str(with);
        at = start + needle.len();
        if segment {
            let rest = &text[at..];
            at += rest
                .find(|c: char| c == '/' || c.is_whitespace() || "\"'`)".contains(c))
                .unwrap_or(rest.len());
        }
    }
    out.push_str(&text[at..]);
    out
}

/// The end of the digits of `b` from `i`.
fn digits_end(b: &[u8], i: usize) -> usize {
    i + b.get(i..).map_or(0, |rest| {
        rest.iter().take_while(|c| c.is_ascii_digit()).count()
    })
}

/// The end of an ISO time at `i` (`2026-12-03T10:00:00Z`), if one starts
/// there.
fn time_end(b: &[u8], i: usize) -> Option<usize> {
    let shape = b"dddd-dd-ddTdd:dd";
    let fits = |at: usize, want: u8| {
        b.get(i + at).is_some_and(|&c| match want {
            b'd' => c.is_ascii_digit(),
            b'T' => c == b'T' || c == b' ',
            _ => c == want,
        })
    };
    if !shape.iter().enumerate().all(|(at, &want)| fits(at, want)) {
        return None;
    }
    let mut end = i + shape.len();
    while b
        .get(end)
        .is_some_and(|c| c.is_ascii_digit() || b".:Z+".contains(c))
    {
        end += 1;
    }
    Some(end)
}

/// [`normalise`]'s numbers: times, line and column numbers, long numbers.
fn numbers(text: &str) -> String {
    let b = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < b.len() {
        let after_word = i > 0 && b[i - 1].is_ascii_alphanumeric();
        if !after_word && let Some(end) = time_end(b, i) {
            out.push_str("<time>");
            i = end;
            continue;
        }
        // A file's `:12:5`, after its extension.
        if b[i] == b':' && i > 0 && b[i - 1].is_ascii_alphabetic() && digits_end(b, i + 1) > i + 1 {
            let mut end = digits_end(b, i + 1);
            if b.get(end) == Some(&b':') && digits_end(b, end + 1) > end + 1 {
                end = digits_end(b, end + 1);
            }
            i = end;
            continue;
        }
        if b[i].is_ascii_digit() && !after_word {
            let end = digits_end(b, i);
            let mut whole = end;
            if b.get(end) == Some(&b'.') && digits_end(b, end + 1) > end + 1 {
                whole = digits_end(b, end + 1);
            }
            let rest = &text[whole..];
            let unit = rest.trim_start_matches(' ');
            let unit_len = if unit.starts_with("ms") {
                2
            } else {
                usize::from(unit.starts_with('s'))
            };
            if unit_len > 0 && !unit[unit_len..].starts_with(|c: char| c.is_ascii_alphanumeric()) {
                out.push_str("<t>");
                i = whole + (rest.len() - unit.len()) + unit_len;
                continue;
            }
            if out.ends_with("line ") || out.ends_with("column ") {
                i = end;
                continue;
            }
            if end - i >= 7 {
                out.push_str("<n>");
                i = end;
                continue;
            }
            out.push_str(&text[i..end]);
            i = end;
            continue;
        }
        let c = text[i..].chars().next().unwrap_or(' ');
        out.push(c);
        i += c.len_utf8();
    }
    out
}

// -- the claim's record --

/// What a claim says of its failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    /// Its owner is fixing it.
    Fixing,
    /// Accepted for everyone: nobody fixes it and nobody waits.
    WontFix,
    /// Fixed, in this commit.
    Landed(String),
}

/// A claim, as its commit's message holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    /// `<owner>/<repo>:<branch>`, as `next-id`'s refs name a PR's head.
    pub owner: String,
    pub pr: Option<u64>,
    /// The `origin/main` commit the failure was seen on.
    pub seen_on: String,
    pub why: String,
    pub state: State,
    /// When the owner last renewed it: seconds since 1970.
    pub renewed: u64,
    /// The owner of the claim this one took over.
    pub took_over: Option<String>,
}

impl Record {
    /// The owner's branch.
    pub fn branch(&self) -> &str {
        self.owner
            .rsplit_once(':')
            .map_or(self.owner.as_str(), |(_, branch)| branch)
    }

    /// The owner's branch and its PR: `t3755-x (#812)`.
    pub fn named(&self) -> String {
        match self.pr {
            Some(pr) => format!("{} (#{pr})", self.branch()),
            None => self.branch().to_string(),
        }
    }

    /// Its commit's message for `key`.
    pub fn message(&self, key: &str) -> String {
        let mut text = format!("Fix {key}\n\nOwner: {}\n", self.owner);
        if let Some(pr) = self.pr {
            let _ = writeln!(text, "PR: #{pr}");
        }
        let state = match &self.state {
            State::Fixing => "fixing".to_string(),
            State::WontFix => "wontfix".to_string(),
            State::Landed(sha) => format!("landed {sha}"),
        };
        let why = self.why.split_whitespace().collect::<Vec<_>>().join(" ");
        let _ = writeln!(text, "Seen-on: {}", self.seen_on);
        let _ = writeln!(text, "State: {state}");
        let _ = writeln!(text, "Why: {why}");
        let _ = writeln!(text, "Renewed: {}", self.renewed);
        if let Some(old) = &self.took_over {
            let _ = writeln!(text, "Took-over: {old}");
        }
        let _ = writeln!(text, "Nonce: {:016x}", refs::nonce());
        text
    }

    /// The record a commit's message (or `git cat-file commit`'s text)
    /// holds, or `None` when it names no owner or no state.
    pub fn parse(commit: &str) -> Option<Self> {
        let field = |name: &str| {
            commit
                .lines()
                .find_map(|line| line.strip_prefix(name))
                .map(|value| value.trim().to_string())
        };
        let state = match field("State: ")?.as_str() {
            "fixing" => State::Fixing,
            "wontfix" => State::WontFix,
            other => State::Landed(other.strip_prefix("landed ")?.to_string()),
        };
        Some(Self {
            owner: refs::owner_in(commit)?.to_string(),
            pr: field("PR: #").and_then(|pr| pr.parse().ok()),
            seen_on: field("Seen-on: ").unwrap_or_default(),
            why: field("Why: ").unwrap_or_default(),
            state,
            renewed: field("Renewed: ").and_then(|t| t.parse().ok()).unwrap_or(0),
            took_over: field("Took-over: "),
        })
    }
}

/// The PR of a claim's branch, as `gh` finds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pr {
    None,
    Open(u64),
    /// Merged, at this commit of `main`.
    Merged(u64, String),
    /// Closed unmerged.
    Closed(u64),
    /// `gh` couldn't say: a claim lasts as with an open PR.
    Unknown,
}

/// Why `record` is stale at `now`, its branch's PR being `pr`: not renewed
/// for [`UNRENEWED`] with no open PR, or for [`UNRENEWED_WITH_PR`] whatever
/// its PR, or its PR closed unmerged. Only a claim being fixed goes stale.
pub fn stale(record: &Record, pr: &Pr, now: u64) -> Option<String> {
    if record.state != State::Fixing {
        return None;
    }
    let age = now.saturating_sub(record.renewed);
    match pr {
        Pr::Closed(n) => Some(format!("its PR #{n} was closed unmerged")),
        _ if age >= UNRENEWED_WITH_PR => Some(format!("not renewed for {}", ago(age))),
        Pr::Open(_) | Pr::Unknown => None,
        _ if age >= UNRENEWED => Some(format!(
            "not renewed for {}, and {} has no open PR",
            ago(age),
            record.branch()
        )),
        _ => None,
    }
}

/// `seconds` in words: `3 h 20 min`.
pub fn ago(seconds: u64) -> String {
    let (hours, minutes) = (seconds / 3600, seconds % 3600 / 60);
    match (hours, minutes) {
        (0, m) => format!("{m} min"),
        (h, 0) => format!("{h} h"),
        (h, m) => format!("{h} h {m} min"),
    }
}

/// What a key's claim says now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    /// No claim, or one that names no owner.
    Nobody,
    Fixing(Record),
    Stale(Record, String),
    WontFix(Record),
    /// Fixed in `sha`; `on_main` when `origin/main` has it, `in_head` when
    /// this checkout's `HEAD` has it too.
    Landed {
        record: Record,
        sha: String,
        on_main: bool,
        in_head: bool,
    },
}

/// The line a gate's summary and `who` give `key`, for the session `me`.
pub fn line(key: &str, status: &Status, me: Option<&str>) -> String {
    let claim = format!("cargo xtask fix claim {key}");
    match status {
        Status::Nobody => format!("nobody fixes it yet: `{claim}`"),
        Status::Fixing(record) => {
            let mine = me.is_some_and(|me| ids::same_owner(&record.owner, me));
            let lost = me.is_some_and(|me| {
                record
                    .took_over
                    .as_deref()
                    .is_some_and(|old| ids::same_owner(old, me))
            });
            if mine {
                format!("fixing: {} (this branch)", record.named())
            } else if lost {
                format!(
                    "fixing: {}, which took the claim over from this branch: stop, and wait \
                     with `cargo xtask fix wait {key}`",
                    record.named()
                )
            } else {
                format!(
                    "fixing: {}; wait with `cargo xtask fix wait {key}`",
                    record.named()
                )
            }
        }
        Status::Stale(record, why) => format!(
            "nobody fixes it yet ({}'s claim is stale: {why}): `{claim}`",
            record.named()
        ),
        Status::WontFix(record) => format!("won't fix: {}", record.why),
        Status::Landed {
            sha, in_head: true, ..
        } => format!("nobody fixes it yet (the fix in {sha} didn't hold): `{claim}`"),
        Status::Landed {
            sha, on_main: true, ..
        } => format!("fixed in {sha}: `git merge origin/main`"),
        Status::Landed { sha, .. } => {
            format!("fixed in {sha}, not on origin/main yet: `cargo xtask fix wait {key}`")
        }
    }
}

// -- the refs --

/// A claim read from `origin`: its key, the commit its ref points at, and
/// the record (`None` when its message names no owner).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Claim {
    pub key: String,
    pub commit: String,
    pub record: Option<Record>,
}

/// Where the `fix` commands read and push: the checkout, whose `origin`
/// holds the claims, the commands' runner, the clock, and the session's
/// own head (`<owner>/<repo>:<branch>`, an error on a detached `HEAD`).
pub struct Repo<'a> {
    pub root: &'a Path,
    pub run: &'a dyn Runner,
    pub now: &'a dyn Fn() -> u64,
    pub me: Result<String, String>,
}

/// What a push that writes a claim did.
#[derive(Debug, PartialEq, Eq)]
enum Written {
    Done,
    /// The ref was not where the lease said: another run moved it first.
    Lost,
}

impl Repo<'_> {
    fn git(&self, args: &[&str]) -> Result<Ran, String> {
        self.run
            .run_with_env(self.root, "git", args, &[("GIT_TERMINAL_PROMPT", "0")])
    }

    fn git_ok(&self, args: &[&str]) -> Result<String, String> {
        let ran = self.git(args)?;
        if ran.ok {
            Ok(ran.stdout.trim().to_string())
        } else {
            Err(format!(
                "`git {}` failed ({})",
                args.iter().take(2).copied().collect::<Vec<_>>().join(" "),
                ran.stderr.trim()
            ))
        }
    }

    fn me(&self) -> Result<&str, String> {
        self.me.as_deref().map_err(Clone::clone)
    }

    /// The claims on `origin`: of `keys`, or every one when `keys` is
    /// empty. One `ls-remote`, one fetch.
    pub fn read(&self, keys: &[String]) -> Result<Vec<Claim>, String> {
        let listed = self.git_ok(&["ls-remote", refs::REMOTE, &format!("{PREFIX}*")])?;
        let found: Vec<(String, String)> = listed
            .lines()
            .filter_map(|line| {
                let (commit, name) = line.split_once('\t')?;
                let key = name.trim().strip_prefix(PREFIX)?;
                (keys.is_empty() || keys.iter().any(|k| k == key))
                    .then(|| (key.to_string(), commit.trim().to_string()))
            })
            .collect();
        if found.is_empty() {
            return Ok(Vec::new());
        }
        let mut fetch = vec![
            "fetch",
            "--no-tags",
            "--no-prune",
            "--no-write-fetch-head",
            "--refmap=",
            refs::REMOTE,
        ];
        let names: Vec<String> = found
            .iter()
            .map(|(key, _)| format!("{PREFIX}{key}"))
            .collect();
        fetch.extend(names.iter().map(String::as_str));
        self.git_ok(&fetch)?;
        found
            .into_iter()
            .map(|(key, commit)| {
                let text = self.git_ok(&["cat-file", "commit", &commit])?;
                Ok(Claim {
                    record: Record::parse(&text),
                    key,
                    commit,
                })
            })
            .collect()
    }

    /// Points `key`'s ref at a new commit of `record`, if it is still at
    /// `lease` (`None`: if it doesn't exist).
    fn write(&self, key: &str, record: &Record, lease: Option<&str>) -> Result<Written, String> {
        let tree = self.git_ok(&["mktree"])?;
        let identity = [
            ("GIT_AUTHOR_NAME", "shuyi fix"),
            ("GIT_AUTHOR_EMAIL", "fix@shuyi.invalid"),
            ("GIT_COMMITTER_NAME", "shuyi fix"),
            ("GIT_COMMITTER_EMAIL", "fix@shuyi.invalid"),
        ];
        let made = self.run.run_with_env(
            self.root,
            "git",
            &["commit-tree", &tree, "-m", &record.message(key)],
            &identity,
        )?;
        if !made.ok {
            return Err(format!("`git commit-tree` failed ({})", made.stderr.trim()));
        }
        let commit = made.stdout.trim().to_string();
        self.push(key, &format!("{commit}:{PREFIX}{key}"), lease.unwrap_or(""))
    }

    /// Deletes `key`'s ref if it is still at `lease`.
    fn delete(&self, key: &str, lease: &str) -> Result<Written, String> {
        self.push(key, &format!(":{PREFIX}{key}"), lease)
    }

    fn push(&self, key: &str, spec: &str, lease: &str) -> Result<Written, String> {
        let name = format!("{PREFIX}{key}");
        let ran = self.git(&[
            "push",
            "--porcelain",
            "--no-verify",
            &format!("--force-with-lease={name}:{lease}"),
            refs::REMOTE,
            spec,
        ])?;
        match refs::porcelain(&ran.stdout, &name) {
            Some(Pushed::Done) => Ok(Written::Done),
            Some(Pushed::UpToDate | Pushed::Stale) => Ok(Written::Lost),
            // The remote refused the second of two pushes that both saw
            // the lease hold.
            Some(Pushed::Rejected(why)) => match self.read(&[key.to_string()]) {
                Ok(now) if now.first().map(|c| c.commit.as_str()) != Some(lease) => {
                    Ok(Written::Lost)
                }
                _ => Err(format!("the push of {name} was refused ({why})")),
            },
            None => Err(format!(
                "the push of {name} did not reach {} ({})",
                refs::REMOTE,
                ran.stderr.trim()
            )),
        }
    }

    /// The newest PR of `branch`.
    pub fn pr(&self, branch: &str) -> Pr {
        let ran = self.run.run(
            self.root,
            "gh",
            &[
                "pr",
                "list",
                "--head",
                branch,
                "--state",
                "all",
                "--limit",
                "1",
                "--json",
                "number,state,mergeCommit",
            ],
        );
        let Ok(Ran {
            ok: true, stdout, ..
        }) = ran
        else {
            return Pr::Unknown;
        };
        let Ok(serde_json::Value::Array(prs)) = serde_json::from_str(&stdout) else {
            return Pr::Unknown;
        };
        let Some(pr) = prs.first() else {
            return Pr::None;
        };
        let number = pr
            .get("number")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(0);
        match pr.get("state").and_then(serde_json::Value::as_str) {
            Some("OPEN") => Pr::Open(number),
            Some("MERGED") => Pr::Merged(
                number,
                pr.pointer("/mergeCommit/oid")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
            ),
            Some("CLOSED") => Pr::Closed(number),
            _ => Pr::Unknown,
        }
    }

    /// Whether `rev` (`refs/remotes/origin/main`, `HEAD`) has `sha`.
    fn has(&self, rev: &str, sha: &str) -> bool {
        !sha.is_empty()
            && self
                .git(&["merge-base", "--is-ancestor", sha, rev])
                .is_ok_and(|ran| ran.ok)
    }

    /// Fetches `origin`'s `main` into `origin/main`.
    fn fetch_main(&self) -> Result<(), String> {
        self.git_ok(&[
            "fetch",
            "--no-tags",
            "-q",
            refs::REMOTE,
            "+refs/heads/main:refs/remotes/origin/main",
        ])
        .map(drop)
    }

    /// What `claim` says now.
    pub fn status(&self, claim: Option<&Claim>) -> Status {
        let Some(record) = claim.and_then(|c| c.record.clone()) else {
            return Status::Nobody;
        };
        let landed = |sha: String, record: Record| Status::Landed {
            on_main: self.has("refs/remotes/origin/main", &sha),
            in_head: self.has("HEAD", &sha),
            record,
            sha,
        };
        match record.state.clone() {
            State::WontFix => Status::WontFix(record),
            State::Landed(sha) => landed(sha, record),
            State::Fixing => match self.pr(record.branch()) {
                Pr::Merged(_, sha) if !sha.is_empty() => landed(sha, record),
                pr => match stale(&record, &pr, (self.now)()) {
                    Some(why) => Status::Stale(record, why),
                    None => Status::Fixing(record),
                },
            },
        }
    }
}

// -- the commands --

/// What a `fix` command printed: its answer on stdout, its warnings and
/// errors, and whether a key it asked for was another's.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Said {
    pub out: Vec<String>,
    pub warnings: Vec<String>,
    pub errors: Vec<String>,
    pub taken: bool,
}

/// A command's request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    Key { gate: String, from: Option<String> },
    Claim { keys: Vec<String>, why: String },
    Who { keys: Vec<String> },
    WontFix { keys: Vec<String>, why: String },
    Release { key: String, landed: Option<String> },
    Wait { keys: Vec<String> },
    Renew { keys: Vec<String> },
}

impl Request {
    /// The request `args` (after `fix`) make, or why they make none.
    ///
    /// # Errors
    ///
    /// What the arguments lack.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let (command, rest) = args.split_first().ok_or("needs a subcommand")?;
        let mut words = Vec::new();
        let mut flags: Vec<(&str, Option<String>)> = Vec::new();
        let mut rest = rest.iter();
        while let Some(arg) = rest.next() {
            match arg.as_str() {
                "--gave-up" => flags.push(("--gave-up", None)),
                flag @ ("--why" | "--from" | "--landed") => {
                    let value = rest.next().ok_or(format!("{flag} needs a value"))?;
                    flags.push((flag, Some(value.clone())));
                }
                _ => words.push(arg.clone()),
            }
        }
        let flag = |name: &str| {
            flags
                .iter()
                .find(|(f, _)| *f == name)
                .map(|(_, v)| v.clone())
        };
        let keys = |words: Vec<String>, at_least: usize| -> Result<Vec<String>, String> {
            if let Some(bad) = words.iter().find(|w| !is_key(w)) {
                return Err(format!(
                    "{bad} is no key: `cargo xtask fix key <gate>` gives a failure's keys"
                ));
            }
            if words.len() < at_least {
                return Err("needs a key".into());
            }
            Ok(words)
        };
        let why = || match flag("--why").flatten() {
            Some(why) if !why.trim().is_empty() => Ok(why),
            _ => Err("needs --why <text>".to_string()),
        };
        Ok(match command.as_str() {
            "key" => match words.as_slice() {
                [gate] => Self::Key {
                    gate: gate.clone(),
                    from: flag("--from").flatten(),
                },
                _ => return Err("needs one gate's name".into()),
            },
            "claim" => Self::Claim {
                keys: keys(words, 1)?,
                why: why()?,
            },
            "who" => Self::Who {
                keys: keys(words, 1)?,
            },
            "wontfix" => Self::WontFix {
                keys: keys(words, 1)?,
                why: why()?,
            },
            "release" => {
                let key = keys(words, 1)?;
                let [key] = key.as_slice() else {
                    return Err("releases one key".into());
                };
                let landed = flag("--landed").flatten();
                if landed.is_some() == flag("--gave-up").is_some() {
                    return Err("needs --landed <sha> or --gave-up".into());
                }
                Self::Release {
                    key: key.clone(),
                    landed,
                }
            }
            "wait" => Self::Wait {
                keys: keys(words, 1)?,
            },
            "renew" => Self::Renew {
                keys: keys(words, 0)?,
            },
            other => return Err(format!("no subcommand {other}")),
        })
    }
}

/// `fix key`: each key of `gate`'s `output`, with the lines it came from.
pub fn key(gate: &str, output: &str, places: &Places) -> Said {
    let mut said = Said::default();
    for key in keys(gate, output, places) {
        said.out.push(key.key);
        said.out
            .extend(key.lines.iter().map(|line| format!("    {line}")));
    }
    if said.out.is_empty() {
        said.errors.push("the output is empty: no key".into());
    }
    said
}

/// The line that tells the other sessions of a claim.
fn told(key: &str, record: &Record) -> String {
    format!(
        "tell: [shuyi-fix] mine {key} on {}: {}",
        record.branch(),
        record.why
    )
}

/// `fix claim`: takes each of `keys` for this branch, or names who holds
/// it. A stale claim, or a landed one whose fix `HEAD` has and that still
/// fails, is taken over by a push leased on its commit; a claim with an
/// open PR gets a comment naming the new owner.
pub fn claim(repo: &Repo, keys: &[String], why: &str) -> Said {
    let mut said = Said::default();
    let me = match repo.me() {
        Ok(me) => me.to_string(),
        Err(e) => {
            said.errors.push(e);
            return said;
        }
    };
    let claims = match repo.read(keys) {
        Ok(claims) => claims,
        Err(e) => {
            said.errors.push(e);
            return said;
        }
    };
    let mut fresh = Record {
        owner: me.clone(),
        pr: None,
        seen_on: repo
            .git_ok(&["rev-parse", "--verify", "-q", "refs/remotes/origin/main"])
            .unwrap_or_default(),
        why: why.to_string(),
        state: State::Fixing,
        renewed: (repo.now)(),
        took_over: None,
    };
    if let Pr::Open(n) = repo.pr(fresh.branch()) {
        fresh.pr = Some(n);
    }
    for key in keys {
        let found = claims.iter().find(|c| &c.key == key);
        let status = repo.status(found);
        let mut record = fresh.clone();
        let (lease, old) = match (&status, found) {
            (_, None) => (None, None),
            (Status::Fixing(held), Some(c)) if ids::same_owner(&held.owner, &me) => {
                record.took_over.clone_from(&held.took_over);
                (Some(c.commit.as_str()), None)
            }
            (Status::Fixing(_) | Status::WontFix(_) | Status::Landed { in_head: false, .. }, _) => {
                said.taken = true;
                said.out
                    .push(format!("taken {key}: {}", line(key, &status, Some(&me))));
                continue;
            }
            (Status::Stale(held, _) | Status::Landed { record: held, .. }, Some(c)) => {
                record.took_over = Some(held.owner.clone());
                (Some(c.commit.as_str()), Some(held.clone()))
            }
            (Status::Nobody, Some(c)) => (Some(c.commit.as_str()), None),
        };
        match repo.write(key, &record, lease) {
            Ok(Written::Done) => {
                said.out.push(format!("mine {key}"));
                said.out.push(told(key, &record));
                if let Some(old) = old {
                    said.out.push(format!(
                        "tell {}'s session too: it held the claim ({})",
                        old.named(),
                        line(key, &status, None)
                    ));
                    if let Pr::Open(n) = repo.pr(old.branch()) {
                        said.warnings.extend(comment(repo, n, key, &record));
                    }
                }
            }
            Ok(Written::Lost) => {
                said.taken = true;
                let now = repo.read(std::slice::from_ref(key)).unwrap_or_default();
                let status = repo.status(now.first());
                said.out
                    .push(format!("taken {key}: {}", line(key, &status, Some(&me))));
            }
            Err(e) => said.errors.push(e),
        }
    }
    said
}

/// Comments on PR `n`, whose claim on `key` `record` took over.
fn comment(repo: &Repo, n: u64, key: &str, record: &Record) -> Option<String> {
    let body = format!(
        "`cargo xtask fix`: the claim on `{key}` went stale, and {} took it over: {}. This \
         branch's next push, gate run or `fix` command says so; `cargo xtask fix wait {key}` \
         waits for the new owner's fix.",
        record.named(),
        record.why
    );
    let number = n.to_string();
    match repo.run.run(
        repo.root,
        "gh",
        &["pr", "comment", &number, "--body", &body],
    ) {
        Ok(Ran { ok: true, .. }) => None,
        Ok(ran) => Some(format!(
            "PR #{n} got no comment ({}); tell its session",
            ran.stderr.trim()
        )),
        Err(e) => Some(format!("PR #{n} got no comment ({e}); tell its session")),
    }
}

/// `fix who`: each key's line, with its claim's age and reason.
pub fn who(repo: &Repo, keys: &[String]) -> Said {
    let mut said = Said::default();
    let claims = match repo.read(keys) {
        Ok(claims) => claims,
        Err(e) => {
            said.errors.push(e);
            return said;
        }
    };
    let me = repo.me().ok();
    for key in keys {
        let found = claims.iter().find(|c| &c.key == key);
        let status = repo.status(found);
        let mut text = format!("{key}: {}", line(key, &status, me));
        if let Some(record) = found.and_then(|c| c.record.as_ref())
            && matches!(status, Status::Fixing(_) | Status::Stale(..))
        {
            let _ = write!(
                text,
                " (renewed {} ago; seen on {}; why: {})",
                ago((repo.now)().saturating_sub(record.renewed)),
                record.seen_on.get(..12).unwrap_or(&record.seen_on),
                record.why
            );
        }
        said.out.push(text);
    }
    said
}

/// Whether `why` names what owns an accepted failure: a ticket's id, or
/// `tools/flaky.ron`.
fn names_an_owner(why: &str) -> bool {
    why.contains("flaky.ron")
        || why
            .split(|c: char| !c.is_ascii_digit())
            .any(|word| word.len() == 4)
}

/// `fix wontfix`: records each of `keys` as accepted for everyone, unless
/// another is fixing it. `why` names the ticket that owns it, or
/// `tools/flaky.ron`: a failure `main` still needs fixed is never
/// accepted.
pub fn wontfix(repo: &Repo, keys: &[String], why: &str) -> Said {
    let mut said = Said::default();
    if !names_an_owner(why) {
        said.errors.push(
            "--why names the ticket that owns the failure (its id) or tools/flaky.ron, where \
             the flake is listed; a failure main still needs fixed is claimed, never won't-fix"
                .into(),
        );
        return said;
    }
    let me = match repo.me() {
        Ok(me) => me.to_string(),
        Err(e) => {
            said.errors.push(e);
            return said;
        }
    };
    let claims = match repo.read(keys) {
        Ok(claims) => claims,
        Err(e) => {
            said.errors.push(e);
            return said;
        }
    };
    for key in keys {
        let found = claims.iter().find(|c| &c.key == key);
        let status = repo.status(found);
        if let Status::Fixing(held) = &status
            && !ids::same_owner(&held.owner, &me)
        {
            said.taken = true;
            said.out
                .push(format!("taken {key}: {}", line(key, &status, Some(&me))));
            continue;
        }
        let record = Record {
            owner: me.clone(),
            pr: None,
            seen_on: String::new(),
            why: why.to_string(),
            state: State::WontFix,
            renewed: (repo.now)(),
            took_over: None,
        };
        match repo.write(key, &record, found.map(|c| c.commit.as_str())) {
            Ok(Written::Done) => said.out.push(format!("won't fix {key}: {why}")),
            Ok(Written::Lost) => {
                said.taken = true;
                said.out
                    .push(format!("taken {key}: it changed while it was written"));
            }
            Err(e) => said.errors.push(e),
        }
    }
    said
}

/// `fix release`: the owner's end of its claim on `key`: rewritten as
/// landed in `landed`, or deleted (`None`, it gave up). Refused when the
/// claim is another's: one taken over is the new owner's to release.
pub fn release(repo: &Repo, key: &str, landed: Option<&str>) -> Said {
    let mut said = Said::default();
    let result = (|| -> Result<String, String> {
        let me = repo.me()?;
        let claims = repo.read(&[key.to_string()])?;
        let claim = claims
            .first()
            .ok_or_else(|| format!("nobody holds {key}: nothing to release"))?;
        let record = claim
            .record
            .clone()
            .ok_or_else(|| format!("{PREFIX}{key} names no owner"))?;
        if !ids::same_owner(&record.owner, me) {
            return Err(format!(
                "{key} is {}'s now, not this branch's: stop fixing it, or wait with `cargo \
                 xtask fix wait {key}`",
                record.named()
            ));
        }
        let written = match landed {
            Some(sha) => repo.write(
                key,
                &Record {
                    state: State::Landed(sha.to_string()),
                    renewed: (repo.now)(),
                    ..record
                },
                Some(&claim.commit),
            )?,
            None => repo.delete(key, &claim.commit)?,
        };
        if written == Written::Lost {
            return Err(format!(
                "{key} changed while it was released: run `cargo xtask fix who {key}`"
            ));
        }
        Ok(match landed {
            Some(sha) => format!("tell: [shuyi-fix] fixed {key} in {sha}"),
            None => format!("tell: [shuyi-fix] gave up {key}: claim it if it still fails"),
        })
    })();
    match result {
        Ok(text) => said.out.push(text),
        Err(e) => said.errors.push(e),
    }
    said
}

/// `fix renew`: rewrites this branch's claims on `keys` (every one, when
/// `keys` is empty) with the time, and warns of each claim another took
/// over from this branch.
pub fn renew(repo: &Repo, keys: &[String]) -> Said {
    let mut said = Said::default();
    let Ok(me) = repo.me() else {
        // A detached HEAD owns no claim.
        return said;
    };
    let claims = match repo.read(keys) {
        Ok(claims) => claims,
        Err(e) => {
            said.warnings
                .push(format!("the claims were not renewed: {e}"));
            return said;
        }
    };
    for claim in &claims {
        let Some(record) = &claim.record else {
            continue;
        };
        if record.state != State::Fixing {
            continue;
        }
        if ids::same_owner(&record.owner, me) {
            let renewed = Record {
                renewed: (repo.now)(),
                ..record.clone()
            };
            match repo.write(&claim.key, &renewed, Some(&claim.commit)) {
                Ok(Written::Done) => said.out.push(format!("renewed {}", claim.key)),
                Ok(Written::Lost) => said.warnings.push(format!(
                    "{} changed while it was renewed: run `cargo xtask fix who {}`",
                    claim.key, claim.key
                )),
                Err(e) => said.warnings.push(e),
            }
        } else if record
            .took_over
            .as_deref()
            .is_some_and(|old| ids::same_owner(old, me))
        {
            said.warnings.push(format!(
                "{}: {}",
                claim.key,
                line(&claim.key, &Status::Fixing(record.clone()), Some(me))
            ));
        }
    }
    said
}

/// What `wait` makes of one key's status: done waiting, with what to do,
/// or not yet.
fn waited(key: &str, status: &Status) -> Option<String> {
    match status {
        Status::Nobody => Some(format!(
            "{key}: released, nobody holds it; claim it if it still fails: `cargo xtask fix \
             claim {key}`"
        )),
        Status::Stale(record, why) => Some(format!(
            "{key}: {}'s claim went stale ({why}); claim it: `cargo xtask fix claim {key}`",
            record.named()
        )),
        Status::WontFix(record) => Some(format!("{key}: won't fix: {}", record.why)),
        Status::Landed {
            sha, on_main: true, ..
        } => Some(format!("{key}: fixed in {sha}: `git merge origin/main`")),
        Status::Landed { .. } | Status::Fixing(_) => None,
    }
}

/// `fix wait`: asks `origin` every [`POLL`] (by `sleep`) until each key is
/// fixed on `origin/main`, released, accepted or stale, and returns at the
/// first that is released or stale, which is then this session's to
/// claim. Stops after [`READ_FAILURES`] failed reads in a row.
pub fn wait(repo: &Repo, keys: &[String], sleep: &mut dyn FnMut(Duration)) -> Said {
    let mut said = Said::default();
    let mut failures = 0;
    loop {
        let read = repo.fetch_main().and_then(|()| repo.read(keys));
        match read {
            Ok(claims) => {
                failures = 0;
                let done: Vec<(bool, Option<String>)> = keys
                    .iter()
                    .map(|key| {
                        let status = repo.status(claims.iter().find(|c| &c.key == key));
                        let yours = matches!(status, Status::Nobody | Status::Stale(..));
                        (yours, waited(key, &status))
                    })
                    .collect();
                let all = done.iter().all(|(_, next)| next.is_some());
                if all || done.iter().any(|(yours, _)| *yours) {
                    said.out
                        .extend(done.into_iter().filter_map(|(_, next)| next));
                    return said;
                }
            }
            Err(e) => {
                failures += 1;
                if failures >= READ_FAILURES {
                    said.errors
                        .push(format!("{e}; {READ_FAILURES} reads failed in a row"));
                    return said;
                }
                said.warnings.push(e);
            }
        }
        sleep(POLL);
    }
}

/// The lines a failed gate's summary gives each key of its `output`: the
/// key and its claim's [`line`], `the base fails too` when `base` (the
/// gate's keys on `origin/main`, when it ran there) has it.
pub fn gate_lines(repo: &Repo, keys: &[Key], base: Option<&[Key]>) -> Vec<String> {
    let names: Vec<String> = keys.iter().map(|k| k.key.clone()).collect();
    let shown = &names[..names.len().min(KEYS_SHOWN)];
    let claims = repo.read(shown);
    let me = repo.me().ok();
    let mut lines: Vec<String> = shown
        .iter()
        .map(|key| {
            let state = match &claims {
                Ok(claims) => line(key, &repo.status(claims.iter().find(|c| &c.key == key)), me),
                Err(e) => {
                    format!("the claims could not be read ({e}): `cargo xtask fix who {key}`")
                }
            };
            let base = match base {
                Some(base) if base.iter().any(|k| &k.key == key) => "; the base fails too",
                _ => "",
            };
            format!("`{key}`: {state}{base}")
        })
        .collect();
    if names.len() > shown.len() {
        lines.push(format!(
            "and {} more keys: `cargo xtask fix key <gate> --from <its output>`",
            names.len() - shown.len()
        ));
    }
    lines
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod git_tests;
