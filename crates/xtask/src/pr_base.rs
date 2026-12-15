//! The commit a PR's working tree is counted from (ticket 3940).
//!
//! While a merge waits for its commit (it stopped on a conflict, or ran with
//! `--no-commit`), `HEAD` is still the PR's last commit, `MERGE_HEAD` names
//! what is merged in, and the working tree already holds what the merge
//! brings. `git merge-base <base> HEAD` is then the PR's old base, and a
//! diff of the working tree against it counts the base's new commits as the
//! PR's. The base of the merge to be is `git merge-base <base> HEAD
//! <each MERGE_HEAD>`: with `MERGE_HEAD` the base itself, that is the base.
//!
//! Every xtask command that diffs the working tree or the index against a
//! merge base with `HEAD` takes it from [`pr_base`]; the guard test in
//! `pr_base/tests.rs` fails on another such call.

use std::path::Path;
use std::process::Command;

fn git(repo_root: &Path, args: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(repo_root)
        .output()
        .map_err(|e| format!("git did not run ({e})"))?;
    if !output.status.success() {
        return Err(format!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// A way to run git in the repository: its arguments, its stdout.
pub type Git<'a> = &'a dyn Fn(&[&str]) -> Result<String, String>;

/// The commits a pending merge brings in, one a line of `MERGE_HEAD` (an
/// octopus merge has several); none when no merge is pending.
fn merge_heads(repo_root: &Path, git: Git) -> Result<Vec<String>, String> {
    let path = git(&["rev-parse", "--git-path", "MERGE_HEAD"])?;
    read_merge_head(&repo_root.join(path.trim()))
}

fn read_merge_head(path: &Path) -> Result<Vec<String>, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(text
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_owned)
            .collect()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(format!("{} can't be read: {e}", path.display())),
    }
}

/// The error of a `MERGE_HEAD` that exists and can't be read: a caller
/// that takes a failed [`pr_base`] for "no base to compare with" checks
/// this first, so a pending merge it can't read is not taken for none.
pub fn unreadable_merge_head(repo_root: &Path, git: Git) -> Option<String> {
    let path = git(&["rev-parse", "--git-path", "MERGE_HEAD"]).ok()?;
    read_merge_head(&repo_root.join(path.trim())).err()
}

/// Where the working tree (and the index) of `repo_root` left `base`: the
/// merge base of `base` with `HEAD`, and with each commit of a pending
/// merge. The full hash, trimmed.
pub fn pr_base(repo_root: &Path, base: &str) -> Result<String, String> {
    pr_base_via(repo_root, base, &|args| git(repo_root, args))
}

/// [`pr_base`], running git through `git` (a caller that tests with a fake
/// one).
pub fn pr_base_via(repo_root: &Path, base: &str, git: Git) -> Result<String, String> {
    let heads = merge_heads(repo_root, git)?;
    let mut args = vec!["merge-base", base, "HEAD"];
    args.extend(heads.iter().map(String::as_str));
    Ok(git(&args)?.trim().to_owned())
}

/// Where `HEAD`, the commit, left `base`, a pending merge or not: for a
/// count of what `HEAD` holds, as a commit's count before it is.
pub fn head_base(repo_root: &Path, base: &str) -> Result<String, String> {
    Ok(git(repo_root, &["merge-base", base, "HEAD"])?
        .trim()
        .to_owned())
}

#[cfg(test)]
mod tests;
