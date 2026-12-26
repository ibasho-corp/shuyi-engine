//! Shared state on `origin` as git refs created by compare-and-swap: a
//! number reserved by `refs/shuyi/ids/<kind>/<n>`, and a claim on a piece
//! of work by a ref of its own (`refs/shuyi/fixes/<key>`, [`crate::fix`],
//! which reads a push's answer with [`porcelain`]).
//!
//! A ref is created with an empty lease (`git push
//! --force-with-lease=<ref>: origin <commit>:<ref>`), which fails when the
//! ref exists, so two runs never both win it. The commit is made for that
//! one ref: the empty tree with no parent, its message naming the ref, its
//! owner and a random nonce. It never carries `HEAD`'s tree, so a
//! reservation publishes no file, and two runs at one `HEAD` never push the
//! same commit (a push git reports as up to date counts as lost). A ref is
//! deleted with a lease on its own commit, so a run never deletes another's.
//! Its pushes skip the pre-push hook (`--no-verify`): they carry no code,
//! and a checkout's hook may be another checkout's, older, that runs the
//! gates on the work in progress.
//!
//! These are commands of the repository's tools (`cargo xtask next-id`), not
//! operations of the tool contract: they push to the developer's remote.
//! They moved here from `shuyi-cli` so the light xtask builds without the
//! engine (ticket 3963).

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::path::Path;
use std::process::{Command, Output};

/// The remote the refs live on.
pub const REMOTE: &str = "origin";

/// The line of a ref's commit message that names its owner.
const OWNER: &str = "Owner: ";

/// The author and committer of a ref's commit: a tool's, not the person's,
/// so a reservation publishes no one's address.
const IDENTITY: &str = "shuyi refs";
const IDENTITY_EMAIL: &str = "refs@shuyi.invalid";

/// A ref on [`REMOTE`] and the commit it points at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ref {
    /// Its full name, `refs/shuyi/ids/ticket/3552`.
    pub name: String,
    /// The commit it points at, in hex.
    pub commit: String,
}

/// A ref [`create`] made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Created {
    /// The commit made for it, which [`delete`] leases on.
    pub commit: String,
}

/// Why [`create`] made no ref.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotCreated {
    /// The ref exists: another run won it. Retry with another.
    Lost,
    /// The push failed for another reason (no rights, offline, a rule of
    /// the remote's): the reason, never worth a retry.
    Refused(String),
}

/// The refs on [`REMOTE`] whose names start with `prefix`
/// (`refs/shuyi/ids/`), sorted by name.
///
/// # Errors
///
/// When `git ls-remote` fails: the reason.
pub fn reserved(root: &Path, prefix: &str) -> Result<Vec<Ref>, String> {
    let output = git(root, &["ls-remote", REMOTE, &format!("{prefix}*")])?;
    if !output.status.success() {
        return Err(format!(
            "`git ls-remote {REMOTE}` failed ({})",
            stderr(&output)
        ));
    }
    let mut refs: Vec<Ref> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| {
            let (commit, name) = line.split_once('\t')?;
            name.starts_with(prefix).then(|| Ref {
                name: name.trim().to_string(),
                commit: commit.trim().to_string(),
            })
        })
        .collect();
    refs.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(refs)
}

/// Creates `name` on [`REMOTE`] at a commit made for it, whose message
/// names `name`, `owner` (`<owner>/<repo>:<branch>`) and a nonce.
///
/// # Errors
///
/// [`NotCreated::Lost`] when the ref exists (the push is rejected as stale,
/// reported up to date, or rejected by the remote while another push created
/// it), [`NotCreated::Refused`] when the push fails for another reason or
/// the commit can't be made.
pub fn create(root: &Path, name: &str, owner: &str) -> Result<Created, NotCreated> {
    let commit = commit_for(root, name, owner).map_err(NotCreated::Refused)?;
    let output = git(
        root,
        &[
            "push",
            "--porcelain",
            "--no-verify",
            &format!("--force-with-lease={name}:"),
            REMOTE,
            &format!("{commit}:{name}"),
        ],
    )
    .map_err(NotCreated::Refused)?;
    match pushed(&output, name) {
        Some(Pushed::Done) => Ok(Created { commit }),
        Some(Pushed::UpToDate | Pushed::Stale) => Err(NotCreated::Lost),
        // Two pushes that both saw the ref absent: the remote rejects the
        // second one's update, not its lease. The ref then points elsewhere.
        Some(Pushed::Rejected(why)) => Err(taken_or(root, name, &commit, why)),
        None => Err(NotCreated::Refused(stderr(&output))),
    }
}

/// [`NotCreated::Lost`] when `name` now exists on [`REMOTE`] at a commit
/// other than `commit`, else [`NotCreated::Refused`] with `why`.
fn taken_or(root: &Path, name: &str, commit: &str, why: String) -> NotCreated {
    match reserved(root, name) {
        Ok(found) if found.iter().any(|r| r.name == name && r.commit != commit) => NotCreated::Lost,
        _ => NotCreated::Refused(why),
    }
}

/// Deletes `name` from [`REMOTE`] when it still points at `own`, the commit
/// [`create`] made for it.
///
/// # Errors
///
/// When the push fails: the ref points elsewhere, is gone, or the remote
/// can't be reached.
pub fn delete(root: &Path, name: &str, own: &str) -> Result<(), String> {
    let output = git(
        root,
        &[
            "push",
            "--porcelain",
            "--no-verify",
            &format!("--force-with-lease={name}:{own}"),
            REMOTE,
            &format!(":{name}"),
        ],
    )?;
    match pushed(&output, name) {
        Some(Pushed::Done) => Ok(()),
        Some(Pushed::Rejected(why)) => Err(format!("{name} was not deleted ({why})")),
        Some(Pushed::UpToDate | Pushed::Stale) => Err(format!(
            "{name} was not deleted (it no longer points at {own})"
        )),
        None => Err(format!("{name} was not deleted ({})", stderr(&output))),
    }
}

/// The owner each of `refs` names, in order: `None` for a ref whose
/// message names none. Fetches their commits from [`REMOTE`], writing no
/// ref and no `FETCH_HEAD`: `--refmap=` sets aside a configured mapping.
///
/// # Errors
///
/// When the fetch fails, or a commit can't be read (the ref moved since it
/// was listed): the reason.
pub fn owners(root: &Path, refs: &[Ref]) -> Result<Vec<Option<String>>, String> {
    if refs.is_empty() {
        return Ok(Vec::new());
    }
    let mut args = vec![
        "fetch",
        "--no-tags",
        "--no-prune",
        "--no-write-fetch-head",
        "--refmap=",
        REMOTE,
    ];
    args.extend(refs.iter().map(|r| r.name.as_str()));
    let output = git(root, &args)?;
    if !output.status.success() {
        return Err(format!("`git fetch {REMOTE}` failed ({})", stderr(&output)));
    }
    refs.iter()
        .map(|r| {
            let output = git(root, &["cat-file", "commit", &r.commit])?;
            if !output.status.success() {
                return Err(format!(
                    "the commit of {} can't be read ({})",
                    r.name,
                    stderr(&output)
                ));
            }
            Ok(owner_in(&String::from_utf8_lossy(&output.stdout)).map(str::to_string))
        })
        .collect()
}

/// The owner a ref's commit (`git cat-file commit`'s text, or its message
/// alone) names on its `Owner:` line.
#[must_use]
pub fn owner_in(commit: &str) -> Option<&str> {
    commit
        .lines()
        .find_map(|line| line.strip_prefix(OWNER))
        .map(str::trim)
        .filter(|owner| !owner.is_empty())
}

/// The message of the commit made for `name`.
fn message(name: &str, owner: &str, unique: u64) -> String {
    format!("Reserve {name}\n\n{OWNER}{owner}\nNonce: {unique:016x}\n")
}

/// A commit of the empty tree with no parent, made for `name`.
fn commit_for(root: &Path, name: &str, owner: &str) -> Result<String, String> {
    let tree = git(root, &["mktree"])?;
    if !tree.status.success() {
        return Err(format!("`git mktree` failed ({})", stderr(&tree)));
    }
    let tree = String::from_utf8_lossy(&tree.stdout).trim().to_string();
    let output = Command::new("git")
        .args(["commit-tree", &tree, "-m", &message(name, owner, nonce())])
        .env("GIT_AUTHOR_NAME", IDENTITY)
        .env("GIT_AUTHOR_EMAIL", IDENTITY_EMAIL)
        .env("GIT_COMMITTER_NAME", IDENTITY)
        .env("GIT_COMMITTER_EMAIL", IDENTITY_EMAIL)
        .current_dir(root)
        .output()
        .map_err(|e| format!("`git` did not run ({e})"))?;
    if !output.status.success() {
        return Err(format!("`git commit-tree` failed ({})", stderr(&output)));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// A random number: `RandomState`'s keys come from the system's randomness.
pub(crate) fn nonce() -> u64 {
    let mut hasher = RandomState::new().build_hasher();
    hasher.write_u128(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |t| t.as_nanos()),
    );
    hasher.finish()
}

/// What `git push --porcelain` said of one ref.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Pushed {
    /// Created, moved or deleted.
    Done,
    /// Already there: `=`.
    UpToDate,
    /// The lease failed: the ref exists (or no longer points at the lease).
    Stale,
    /// Rejected for another reason: the summary.
    Rejected(String),
}

/// The status `git push --porcelain` gave `name`, or `None` when it printed
/// no line for it (the push did not reach the remote).
fn pushed(output: &Output, name: &str) -> Option<Pushed> {
    porcelain(&String::from_utf8_lossy(&output.stdout), name)
}

/// [`pushed`] over the porcelain text: lines `<flag>\t<from>:<to>\t<summary>`.
pub(crate) fn porcelain(text: &str, name: &str) -> Option<Pushed> {
    text.lines().find_map(|line| {
        let mut fields = line.splitn(3, '\t');
        let flag = fields.next()?;
        let refs = fields.next()?;
        let summary = fields.next().unwrap_or("").trim();
        if refs.rsplit_once(':').map(|(_, to)| to) != Some(name) {
            return None;
        }
        Some(match flag {
            "*" | "-" | " " | "+" => Pushed::Done,
            "=" => Pushed::UpToDate,
            _ if summary.contains("stale info") || summary.contains("already exists") => {
                Pushed::Stale
            }
            _ => Pushed::Rejected(summary.to_string()),
        })
    })
}

/// Runs `git args` in `root`, with no prompt for a password: a push that
/// needs one is refused, not left waiting.
fn git(root: &Path, args: &[&str]) -> Result<Output, String> {
    Command::new("git")
        .args(args)
        .env("GIT_TERMINAL_PROMPT", "0")
        .current_dir(root)
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|e| format!("`git` did not run ({e})"))
}

/// The reason in `output`'s standard error: its first `fatal:` line, else
/// its last line but git's closing "failed to push some refs", else its
/// status.
fn stderr(output: &Output) -> String {
    reason(&String::from_utf8_lossy(&output.stderr))
        .map_or_else(|| output.status.to_string(), str::to_string)
}

/// [`stderr`] over the text.
fn reason(text: &str) -> Option<&str> {
    let mut lines = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with("error: failed to push some refs"));
    lines
        .clone()
        .find(|line| line.starts_with("fatal:"))
        .or_else(|| lines.next_back())
}

#[cfg(test)]
mod tests;
