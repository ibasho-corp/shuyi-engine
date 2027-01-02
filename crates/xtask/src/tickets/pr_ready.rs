//! `cargo xtask tickets pr-ready <branch>` (tickets 4740 and 4746):
//! `shuyi-crew.ron`'s `land.pr_ready`, whether the branch's pull request can
//! be merged now. Shuyi Crew has a verdict of its own, which reads no review
//! thread, asks for no `ci-result`, and waits on GitHub's answer on the
//! merge, which may never come; so this one stays. It
//! prints `ready`, `pending` or `not-ready` and why, the first row of
//! `docs/ticket-commands.md`'s table that holds; a `pending` that waits only for GitHub to
//! work out the merge has `settling` alone on a second line. It changes
//! nothing.
//!
//! The rule ([`judge`]) is pure; what it needs is read through a
//! [`Runner`], which the tests fake. After Shuyi Crew's own
//! `xtask/src/tickets/ready.rs`, without its review request.
//!
//! GitHub works out in the background whether a pull request merges, and
//! after its base moves it answers `UNKNOWN`, or what it worked out for the
//! base before, for days where nothing asks it again. Its answer counts only
//! when the test merge commit's parents are the base's tip on `origin`, read
//! after it, and the head. For any other answer git merges the two here, in
//! memory, and its clean merge is enough unless GitHub says `CONFLICTING`.

use std::path::Path;

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::api::Runner;
use crate::ids::repo_of;

/// The check every pull request's CI ends in (ADR-0226): without it passed,
/// never `ready`.
const RESULT: &str = "ci-result";

/// The most pages of 100 read of a list; past them the list is cut short,
/// and the answer is never `ready`.
const PAGES: usize = 20;

const FIND: &str = "query($owner:String!,$name:String!,$branch:String!){\
repository(owner:$owner,name:$name){pullRequests(headRefName:$branch,first:100,\
orderBy:{field:CREATED_AT,direction:DESC}){nodes{number state \
headRepository{nameWithOwner}}}}}";

const PULL: &str = "query($owner:String!,$name:String!,$number:Int!){\
repository(owner:$owner,name:$name){pullRequest(number:$number){number state isDraft \
mergeable baseRefName headRefOid baseRef{target{... on Commit{committedDate}}} \
potentialMergeCommit{parents(first:2){nodes{oid}}}}}}";

const CHECKS: &str = "query($owner:String!,$name:String!,$oid:GitObjectID!,$after:String){\
repository(owner:$owner,name:$name){object(oid:$oid){... on Commit{statusCheckRollup{\
contexts(first:100,after:$after){totalCount pageInfo{hasNextPage endCursor} nodes{\
... on CheckRun{name status conclusion databaseId startedAt \
checkSuite{workflowRun{event workflow{name}}}} \
... on StatusContext{context state createdAt}}}}}}}}";

const THREADS: &str = "query($owner:String!,$name:String!,$number:Int!,$after:String){\
repository(owner:$owner,name:$name){pullRequest(number:$number){\
reviewThreads(first:100,after:$after){totalCount pageInfo{hasNextPage endCursor} \
nodes{isResolved}}}}}";

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Found {
    number: u64,
    state: String,
    head_repository: Option<Repository>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Repository {
    name_with_owner: String,
}

#[derive(Debug, Clone, Deserialize)]
struct Oid {
    oid: String,
}

#[derive(Debug, Clone, Deserialize)]
struct Parents {
    nodes: Vec<Oid>,
}

#[derive(Debug, Clone, Deserialize)]
struct TestMerge {
    parents: Parents,
}

#[derive(Debug, Clone, Deserialize)]
struct BaseRef {
    target: Tip,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Tip {
    committed_date: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Pull {
    number: u64,
    state: String,
    is_draft: bool,
    mergeable: String,
    base_ref_name: String,
    head_ref_oid: String,
    base_ref: Option<BaseRef>,
    potential_merge_commit: Option<TestMerge>,
}

/// A check run or a commit status, whichever fields it has.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Check {
    name: Option<String>,
    status: Option<String>,
    conclusion: Option<String>,
    database_id: Option<u64>,
    started_at: Option<String>,
    #[serde(rename = "checkSuite")]
    suite: Option<Suite>,
    context: Option<String>,
    state: Option<String>,
    created_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Suite {
    workflow_run: Option<WorkflowRun>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
struct WorkflowRun {
    event: String,
    workflow: Named,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
struct Named {
    name: String,
}

/// How a check ended, or that it hasn't.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum End {
    Passed,
    Skipped,
    Failed,
    Pending,
}

impl Check {
    fn label(&self) -> &str {
        let name = self.name.as_deref().or(self.context.as_deref());
        name.unwrap_or("a check")
    }

    fn end(&self) -> End {
        if let Some(state) = &self.state {
            return match state.as_str() {
                "SUCCESS" => End::Passed,
                "PENDING" | "EXPECTED" => End::Pending,
                _ => End::Failed,
            };
        }
        if self.status.as_deref() != Some("COMPLETED") {
            return End::Pending;
        }
        match self.conclusion.as_deref() {
            Some("SUCCESS") => End::Passed,
            Some("SKIPPED" | "NEUTRAL") => End::Skipped,
            _ => End::Failed,
        }
    }

    /// Which check it is: its name, its workflow and event, and whether it
    /// is a commit status.
    fn same_as(&self, other: &Self) -> bool {
        self.label() == other.label()
            && self.suite == other.suite
            && self.state.is_some() == other.state.is_some()
    }

    /// Whether it ran after `other`: a check run by its id, which grows (a
    /// queued one has no start yet), a status by when it was set.
    fn newer_than(&self, other: &Self) -> bool {
        match (self.database_id, other.database_id) {
            (Some(a), Some(b)) => a >= b,
            _ => self.created_at >= other.created_at,
        }
    }

    /// `CodeRabbit`'s own, which never counts: no session waits for it
    /// (ADR-0174, ADR-0233).
    fn is_review(&self) -> bool {
        self.label().eq_ignore_ascii_case("coderabbit")
    }
}

/// The head commit's checks, each as its newest run, without the reviewer's.
fn newest(listed: &[Check]) -> Vec<&Check> {
    let mut last: Vec<&Check> = Vec::new();
    for check in listed.iter().filter(|c| !c.is_review()) {
        match last.iter_mut().find(|c| c.same_as(check)) {
            Some(older) if check.newer_than(older) => *older = check,
            Some(_) => {}
            None => last.push(check),
        }
    }
    last
}

/// What was read of a pull request.
#[derive(Debug, Clone)]
struct Read {
    pull: Pull,
    checks: Vec<Check>,
    /// Review threads not resolved, of those read.
    open_threads: usize,
    /// Every check and every review thread was read.
    whole: bool,
}

/// How git merges the head into the base here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Merge {
    Clean,
    Conflict,
    /// It couldn't be tried.
    Untried,
}

/// The command's answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdict {
    word: &'static str,
    why: String,
    settling: bool,
}

impl Verdict {
    fn new(word: &'static str, why: impl Into<String>) -> Self {
        Self {
            word,
            why: why.into(),
            settling: false,
        }
    }

    /// What is printed.
    pub fn text(&self) -> String {
        let settling = if self.settling { "\nsettling" } else { "" };
        format!("{} {}", self.word, self.why).trim_end().to_owned() + settling
    }
}

/// `names` in one phrase, the first three named.
fn named(all: &[&str]) -> String {
    let more = all.len().saturating_sub(3);
    let first = all.get(..all.len() - more).unwrap_or_default().join(", ");
    if more == 0 {
        first
    } else {
        format!("{first} and {more} more")
    }
}

/// The rule, the first row that holds: `tip` is the base's tip on `origin`,
/// and `merge` git's own merge of the head into it, asked for only where
/// GitHub's answer isn't for the two.
fn judge(read: &Read, tip: &str, merge: &mut dyn FnMut() -> Merge) -> Verdict {
    let pull = &read.pull;
    match pull.state.as_str() {
        "OPEN" if pull.is_draft => return Verdict::new("not-ready", "it is a draft"),
        "OPEN" => {}
        "MERGED" => return Verdict::new("not-ready", "it is merged already"),
        _ => return Verdict::new("not-ready", "it was closed unmerged"),
    }
    let checks = newest(&read.checks);
    let ended = |end: End| -> Vec<&str> {
        let found = checks.iter().filter(|c| c.end() == end);
        found.map(|c| c.label()).collect()
    };
    let failed = ended(End::Failed);
    if !failed.is_empty() {
        return Verdict::new("not-ready", format!("failed: {}", named(&failed)));
    }
    let current = pull.mergeable == "MERGEABLE"
        && pull.potential_merge_commit.as_ref().is_some_and(|m| {
            let parents: Vec<&str> = m.parents.nodes.iter().map(|p| p.oid.as_str()).collect();
            parents == [tip, pull.head_ref_oid.as_str()]
        });
    let here = if current { None } else { Some(merge()) };
    if here == Some(Merge::Conflict)
        || (here == Some(Merge::Untried) && pull.mergeable == "CONFLICTING")
    {
        let why = format!("conflicts with {}", pull.base_ref_name);
        return Verdict::new("not-ready", why);
    }
    match read.open_threads {
        0 => {}
        1 => return Verdict::new("not-ready", "1 review thread open"),
        n => return Verdict::new("not-ready", format!("{n} review threads open")),
    }
    let running = ended(End::Pending);
    if !running.is_empty() {
        return Verdict::new("pending", format!("running: {}", named(&running)));
    }
    if !checks
        .iter()
        .any(|c| c.label() == RESULT && c.end() == End::Passed)
    {
        let why = format!("{RESULT} hasn't reported on the head commit");
        return Verdict::new("pending", why);
    }
    if !read.whole {
        return Verdict::new("pending", "not every check and review thread was read");
    }
    let by_git =
        here == Some(Merge::Clean) && matches!(pull.mergeable.as_str(), "MERGEABLE" | "UNKNOWN");
    if !(current || by_git) {
        return Verdict {
            word: "pending",
            why: "GitHub hasn't worked out yet whether it merges".to_owned(),
            settling: true,
        };
    }
    Verdict::new("ready", note(pull, &checks, by_git))
}

/// The note of a ready pull request: that the clean merge is git's own
/// (`by_git`), and that the base moved after its checks ran, a note and
/// never a hold (`D-2026-11-28.46`).
fn note(pull: &Pull, checks: &[&Check], by_git: bool) -> String {
    let moved = pull
        .base_ref
        .as_ref()
        .and_then(|r| r.target.committed_date.as_deref());
    let checked = checks
        .iter()
        .filter(|c| c.end() == End::Passed)
        .filter_map(|c| c.started_at.as_deref().or(c.created_at.as_deref()))
        .min();
    let base = &pull.base_ref_name;
    let mut notes = Vec::new();
    if by_git {
        notes.push(format!(
            "no conflict by git's own merge into {base}, as GitHub hasn't tried this one"
        ));
    }
    if matches!((moved, checked), (Some(moved), Some(checked)) if moved > checked) {
        if !by_git {
            notes.push("no conflict".to_owned());
        }
        notes.push(format!(
            "{base} moved since its checks ran, and they did not run again"
        ));
    }
    notes.join("; ")
}

/// What `program args` answered in `root`, when it succeeded; else why it
/// didn't, with its standard error.
fn ok(runner: &dyn Runner, root: &Path, program: &str, args: &[&str]) -> Result<String, String> {
    let ran = runner.run(root, program, args)?;
    if ran.ok {
        return Ok(ran.stdout);
    }
    let shown: Vec<&str> = args.iter().take(2).copied().collect();
    Err(format!(
        "`{program} {}` failed: {}",
        shown.join(" "),
        ran.stderr.trim()
    ))
}

/// The verdict of the pull request of `branch`, in the repository at `root`.
///
/// # Errors
///
/// `git` or `gh` failed, or answered what can't be read.
pub fn run(root: &Path, branch: &str, runner: &dyn Runner) -> Result<Verdict, String> {
    let url = ok(runner, root, "git", &["remote", "get-url", "origin"])?;
    let slug = repo_of(url.trim());
    let (owner, name) = slug
        .split_once('/')
        .ok_or_else(|| format!("origin's `{slug}` is no owner/name"))?;
    let ask = Ask {
        runner,
        root,
        owner,
        name,
    };
    let branch = format!("branch={branch}");
    let found: Vec<Found> = ask.query(FIND, &[&branch], "/pullRequests/nodes")?;
    let mut own = found.iter().filter(|pr| {
        pr.head_repository
            .as_ref()
            .is_some_and(|r| r.name_with_owner.eq_ignore_ascii_case(&slug))
    });
    let Some(found) = own
        .clone()
        .find(|pr| pr.state == "OPEN")
        .or_else(|| own.next())
    else {
        return Ok(Verdict::new("not-ready", "no pull request"));
    };
    let number = format!("number={}", found.number);
    let pull: Pull = ask.query(PULL, &[&number], "/pullRequest")?;
    // After GitHub's answer: a base that moves between the two reads makes
    // the answer an older base's, never the other way round.
    let base = format!("refs/heads/{}", pull.base_ref_name);
    let listed = ok(runner, root, "git", &["ls-remote", "origin", &base])?;
    let tip = listed
        .split_whitespace()
        .next()
        .ok_or_else(|| format!("origin has no {base}"))?
        .to_owned();
    // A pull request no longer open is answered on its state alone.
    let read = if pull.state == "OPEN" && !pull.is_draft {
        ask.lists(pull)?
    } else {
        Read {
            pull,
            checks: Vec::new(),
            open_threads: 0,
            whole: false,
        }
    };
    let head = read.pull.head_ref_oid.clone();
    Ok(judge(&read, &tip, &mut || merge(runner, root, &tip, &head)))
}

/// `gh api graphql` on one repository.
struct Ask<'a> {
    runner: &'a dyn Runner,
    root: &'a Path,
    owner: &'a str,
    name: &'a str,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Page<T> {
    total_count: usize,
    #[serde(rename = "pageInfo")]
    next: PageInfo,
    nodes: Vec<T>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PageInfo {
    has_next_page: bool,
    end_cursor: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Thread {
    is_resolved: bool,
}

impl Ask<'_> {
    /// What `query` with `fields` (`key=value`) answers at
    /// `/data/repository<pointer>`.
    fn query<T: DeserializeOwned>(
        &self,
        query: &str,
        fields: &[&str],
        pointer: &str,
    ) -> Result<T, String> {
        let query = format!("query={query}");
        let owner = format!("owner={}", self.owner);
        let name = format!("name={}", self.name);
        let mut args = vec!["api", "graphql", "-f", &query, "-f", &owner, "-f", &name];
        for field in fields {
            // `-F` types a number; a string stays a string with `-f`.
            let flag = if field.starts_with("number=") {
                "-F"
            } else {
                "-f"
            };
            args.extend([flag, field]);
        }
        let out = ok(self.runner, self.root, "gh", &args)?;
        let mut value: Value = serde_json::from_str(&out)
            .map_err(|e| format!("`gh api graphql` answered no JSON: {e}"))?;
        let found = value
            .pointer_mut(&format!("/data/repository{pointer}"))
            .map_or(Value::Null, Value::take);
        serde_json::from_value(found)
            .map_err(|e| format!("`gh api graphql` answered what can't be read: {e}"))
    }

    /// Every page of the connection at `pointer`, and whether all was read.
    fn pages<T: DeserializeOwned>(
        &self,
        query: &str,
        field: &str,
        pointer: &str,
    ) -> Result<(Vec<T>, bool), String> {
        let mut all: Vec<T> = Vec::new();
        let mut after: Option<String> = None;
        for _ in 0..PAGES {
            let cursor = after.as_ref().map(|c| format!("after={c}"));
            let mut fields = vec![field];
            fields.extend(cursor.as_deref());
            let page: Option<Page<T>> = self.query(query, &fields, pointer)?;
            // No rollup: nothing has reported on the commit.
            let Some(page) = page else {
                return Ok((all, true));
            };
            all.extend(page.nodes);
            after = page.next.end_cursor;
            if !page.next.has_next_page {
                let whole = all.len() >= page.total_count;
                return Ok((all, whole));
            }
        }
        Ok((all, false))
    }

    /// The head's checks and the review threads of `pull`.
    fn lists(&self, pull: Pull) -> Result<Read, String> {
        let oid = format!("oid={}", pull.head_ref_oid);
        let (checks, all_checks) =
            self.pages::<Check>(CHECKS, &oid, "/object/statusCheckRollup/contexts")?;
        let number = format!("number={}", pull.number);
        let (threads, all_threads) =
            self.pages::<Thread>(THREADS, &number, "/pullRequest/reviewThreads")?;
        Ok(Read {
            open_threads: threads.iter().filter(|t| !t.is_resolved).count(),
            whole: all_checks && all_threads,
            pull,
            checks,
        })
    }
}

/// Merges `head` into `tip` in memory, both fetched by their commits: no
/// ref moves, `FETCH_HEAD` included, as several of these run at once.
fn merge(runner: &dyn Runner, root: &Path, tip: &str, head: &str) -> Merge {
    let here = |commit: &str| {
        let commit = format!("{commit}^{{commit}}");
        ok(runner, root, "git", &["cat-file", "-e", &commit]).is_ok()
    };
    if !(here(tip) && here(head)) {
        let fetch = [
            "-c",
            "maintenance.auto=false",
            "fetch",
            "--quiet",
            "--no-tags",
            "--no-write-fetch-head",
            "--refmap=",
            "origin",
            tip,
            head,
        ];
        if ok(runner, root, "git", &fetch).is_err() {
            return Merge::Untried;
        }
    }
    let args = [
        "merge-tree",
        "--write-tree",
        "--name-only",
        "--no-messages",
        tip,
        head,
    ];
    match runner.run(root, "git", &args) {
        Ok(ran) if ran.ok => Merge::Clean,
        // The tree, then each path; without a tree, git failed.
        Ok(ran) if ran.code == Some(1) && !ran.stdout.trim().is_empty() => Merge::Conflict,
        _ => Merge::Untried,
    }
}

#[cfg(test)]
mod tests;
