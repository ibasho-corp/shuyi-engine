//! `cargo xtask tickets pr-state <branch>` and `pr-wait <branch>` (ticket
//! 4740): `shuyi-crew.ron`'s `land.pr_state` and `land.pr_wait`, what Shuyi
//! Crew's watcher hears a pull request by (its doc of the profile,
//! *Hearing a merge*). Text answers, after Shuyi Crew's own
//! listener; neither command changes anything.

use std::path::Path;

use serde::Deserialize;

use crate::api::{Ran, Runner};
use crate::ids::repo_of;

/// The events that may change what `pr-ready` answers: merged, closed, a
/// draft or not; a push; a conflict; a finished check suite; a review; a
/// comment. GitHub has none for a commit status, a check that starts or a
/// thread resolved: the watcher's timed read is for those.
pub const EVENTS: [&str; 6] = [
    "com.github.pull_request.state.changed.v1",
    "com.github.pull_request.head.changed.v1",
    "com.github.pull_request.merge_conflict.v1",
    "com.github.pull_request.check_suite.status.changed.v1",
    "com.github.pull_request.review.submitted.v1",
    "com.github.pull_request.comment.created.v1",
];

/// How long one `gh event listen` waits, as its `--timeout`.
pub const LISTEN_TIMEOUT: &str = "900s";

/// `gh event listen`'s exit code when its `--timeout` ran out first.
pub const LISTEN_TIMED_OUT: i32 = 8;

/// What `program args` answered in `root`, when it succeeded.
///
/// # Errors
///
/// It didn't start, or failed: why, with its standard error.
pub(crate) fn ok(
    runner: &dyn Runner,
    root: &Path,
    program: &str,
    args: &[&str],
) -> Result<String, String> {
    let ran = runner.run(root, program, args)?;
    if ran.ok {
        Ok(ran.stdout)
    } else {
        Err(failed(program, args, &ran))
    }
}

fn failed(program: &str, args: &[&str], ran: &Ran) -> String {
    let shown: Vec<&str> = args.iter().take(2).copied().collect();
    format!(
        "`{program} {}` failed: {}",
        shown.join(" "),
        ran.stderr.trim()
    )
}

/// `origin`'s repository, `owner/name`.
///
/// # Errors
///
/// `git` couldn't name `origin`: why.
pub(crate) fn origin(runner: &dyn Runner, root: &Path) -> Result<String, String> {
    let url = ok(runner, root, "git", &["remote", "get-url", "origin"])?;
    Ok(repo_of(url.trim()))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Pr {
    url: String,
    state: String,
    is_cross_repository: bool,
}

/// The pull request of `origin`'s branch `branch`, never a fork's of its
/// name: the open one, else the newest.
fn of_branch(root: &Path, branch: &str, runner: &dyn Runner) -> Result<Option<Pr>, String> {
    let slug = origin(runner, root)?;
    let args = [
        "pr",
        "list",
        "--repo",
        slug.as_str(),
        "--head",
        branch,
        "--state",
        "all",
        "--limit",
        "100",
        "--json",
        "url,state,isCrossRepository",
    ];
    let listed = ok(runner, root, "gh", &args)?;
    let mut prs: Vec<Pr> = serde_json::from_str(&listed)
        .map_err(|e| format!("`gh pr list --head {branch}` gave no list ({e})"))?;
    prs.retain(|pr| !pr.is_cross_repository);
    // `gh` lists the newest first.
    let at = prs.iter().position(|pr| pr.state == "OPEN").unwrap_or(0);
    Ok((at < prs.len()).then(|| prs.swap_remove(at)))
}

/// `open`, `merged`, `closed` or `none`: where `branch`'s pull request
/// stands.
///
/// # Errors
///
/// `git` or `gh` failed, or answered no state known here: why.
pub fn pr_state(root: &Path, branch: &str, runner: &dyn Runner) -> Result<&'static str, String> {
    let Some(pr) = of_branch(root, branch, runner)? else {
        return Ok("none");
    };
    match pr.state.as_str() {
        "OPEN" => Ok("open"),
        "MERGED" => Ok("merged"),
        "CLOSED" => Ok("closed"),
        other => Err(format!("{} is {other}, no state known here", pr.url)),
    }
}

/// Blocks until something about `branch`'s open pull request changed, or for
/// [`LISTEN_TIMEOUT`]. What it heard isn't said: the caller looks.
///
/// # Errors
///
/// No open pull request to listen for, or `gh` can't listen (no version
/// before 2.108 can): why. The watcher then reads on time alone.
pub fn pr_wait(root: &Path, branch: &str, runner: &dyn Runner) -> Result<(), String> {
    let pr = of_branch(root, branch, runner)?
        .filter(|pr| pr.state == "OPEN")
        .ok_or_else(|| format!("`{branch}` has no open pull request to listen for"))?;
    let events = EVENTS.join(",");
    let listen = [
        "event",
        "listen",
        "--resource",
        pr.url.as_str(),
        "--event",
        events.as_str(),
        "--timeout",
        LISTEN_TIMEOUT,
    ];
    let ran = runner.run(root, "gh", &listen)?;
    if ran.ok || ran.code == Some(LISTEN_TIMED_OUT) {
        Ok(())
    } else {
        Err(failed("gh", &listen, &ran))
    }
}

/// Gives the running program one more name beside its own on Windows, so a
/// build can replace it while it listens for minutes: Windows refuses to
/// remove the last name of a program that runs (Shuyi Crew's ticket 0209).
/// Names left by listeners that ended go first. Nothing depends on it, so
/// what fails is let be.
pub fn stay_replaceable() {
    const NAME: &str = "xtask-listening-";
    if !cfg!(windows) {
        return;
    }
    let Ok(me) = std::env::current_exe() else {
        return;
    };
    let Some(folder) = me.parent() else {
        return;
    };
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        if entry.file_name().to_string_lossy().starts_with(NAME) {
            let _ = std::fs::remove_file(entry.path());
        }
    }
    let _ = std::fs::hard_link(
        &me,
        folder.join(format!("{NAME}{}.exe", std::process::id())),
    );
}

#[cfg(test)]
mod tests;
