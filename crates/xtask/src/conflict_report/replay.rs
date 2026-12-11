//! The replay of two concurrent PRs from their own heads, in a bare clone
//! of the checkout (ticket 3571).
//!
//! For A merged before B: A0 is A's head (`refs/pull/<A>/head`), and B0
//! B's newest first-parent commit that doesn't hold A's squash commit. A
//! squash commit already holds B's merge of A, so the pair is replayed as
//! `git merge-tree --write-tree --merge-base=$(git merge-base A0 B0) A0 B0`.
//!
//! When every commit of B's own holds A (B was rebased onto it), B0 is the
//! `beforeCommit` of B's last force-push whose `afterCommit` holds A, when
//! that `beforeCommit` doesn't hold A. Without one the pair is unreplayable:
//! never clean.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;

/// A force-push of a PR's branch: its `beforeCommit` and `afterCommit`.
pub type ForcePush = (String, String);

/// A PR's first-parent commits of its own, newest first, each with the
/// newest commit of `main` it holds.
pub type Chain = Vec<(String, Option<usize>)>;

/// What a replay found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Clean,
    /// The files that conflicted, sorted.
    Conflict(Vec<String>),
    /// Why the pair can't be replayed from B's own commits.
    Unreplayable(String),
}

/// A bare clone, removed when dropped unless it was asked to be kept.
pub struct Clone {
    pub dir: PathBuf,
    /// Where the PRs' heads are fetched from.
    url: String,
    keep: bool,
    /// Each commit of `main`'s first-parent line, oldest first, by id.
    main: HashMap<String, usize>,
}

impl Drop for Clone {
    fn drop(&mut self) {
        if !self.keep {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }
}

/// The output of `git <args>` in `dir`, or why it failed.
pub fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let (code, out) = git_status(dir, args)?;
    if code == 0 {
        Ok(out)
    } else {
        Err(format!("`git {}` exited with {code}", args.join(" ")))
    }
}

/// `git <args>` in `dir`: its exit code and its output.
fn git_status(dir: &Path, args: &[&str]) -> Result<(i32, String), String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .map_err(|e| format!("git doesn't run: {e}"))?;
    let code = output.status.code().unwrap_or(-1);
    if code > 1 {
        return Err(format!(
            "`git {}` failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok((code, String::from_utf8_lossy(&output.stdout).into_owned()))
}

impl Clone {
    /// A bare clone of the checkout at `root` in `dir` (made when it isn't
    /// there), with `main` and every PR's head fetched from `url`. A clone
    /// in a folder of the caller's is kept.
    pub fn open(root: &Path, url: &str, dir: Option<&Path>) -> Result<Self, String> {
        let keep = dir.is_some();
        let dir = dir.map_or_else(
            || std::env::temp_dir().join(format!("xtask-conflict-report-{}", std::process::id())),
            Path::to_path_buf,
        );
        if !dir.join("HEAD").exists() {
            let target = dir.to_string_lossy().into_owned();
            git(root, &["clone", "--bare", "--quiet", ".", &target])?;
        }
        let mut clone = Clone {
            dir,
            url: url.to_string(),
            keep,
            main: HashMap::new(),
        };
        // A clone of a shallow checkout is shallow: fetch the rest.
        let shallow = clone.git(&["rev-parse", "--is-shallow-repository"])?;
        let mut fetch = vec!["fetch", "--quiet", "--force"];
        if shallow.trim() == "true" {
            fetch.push("--unshallow");
        }
        fetch.extend([
            url,
            "+refs/heads/main:refs/remotes/origin/main",
            "+refs/pull/*/head:refs/pull/*/head",
        ]);
        clone.git(&fetch)?;
        let line = clone.git(&["rev-list", "--first-parent", "--reverse", MAIN])?;
        clone.main = line
            .lines()
            .enumerate()
            .map(|(i, c)| (c.to_string(), i))
            .collect();
        Ok(clone)
    }

    pub fn git(&self, args: &[&str]) -> Result<String, String> {
        git(&self.dir, args)
    }

    /// Where `commit` is on `main`'s line, if it is one of its commits.
    pub fn position(&self, commit: &str) -> Option<usize> {
        self.main.get(commit).copied()
    }

    /// The newest commit of `main` that `commit` holds, as its position.
    fn held(&self, commit: &str) -> Option<usize> {
        self.position(commit).or_else(|| {
            let base = self.git(&["merge-base", commit, MAIN]).ok()?;
            self.position(base.trim())
        })
    }

    /// Whether `commit` is here, fetching it from the URL when it isn't.
    fn fetched(&self, commit: &str) -> bool {
        let object = format!("{commit}^{{commit}}");
        self.git(&["cat-file", "-e", &object]).is_ok()
            || (self.git(&["fetch", "--quiet", &self.url, commit]).is_ok()
                && self.git(&["cat-file", "-e", &object]).is_ok())
    }

    /// B's first-parent commits of its own, newest first, each with the
    /// newest commit of `main` it holds; `None` when `head` isn't here.
    pub fn chain(&self, head: &str) -> Option<Chain> {
        let out = self
            .git(&[
                "rev-list",
                "--first-parent",
                "--parents",
                head,
                "--not",
                MAIN,
            ])
            .ok()?;
        let lines: Vec<Vec<&str>> = out.lines().map(|l| l.split(' ').collect()).collect();
        let mut bases: Vec<Option<usize>> = vec![None; lines.len()];
        for i in (0..lines.len()).rev() {
            let parents = &lines[i][1..];
            let mut newest = None;
            for (k, parent) in parents.iter().enumerate() {
                // The first parent is the commit below in the chain, if any.
                let h = if k == 0 && i + 1 < lines.len() {
                    bases[i + 1]
                } else {
                    self.held(parent)
                };
                newest = newest.max(h);
            }
            bases[i] = newest;
        }
        Some(
            lines
                .iter()
                .zip(bases)
                .map(|(line, h)| (line[0].to_string(), h))
                .collect(),
        )
    }

    /// B0 for A's squash commit at `squash` on `main`: B's newest commit of
    /// its own not holding it, else the `beforeCommit` of B's last
    /// force-push in `pushes` (oldest first) whose `afterCommit` holds it.
    pub fn b0(
        &self,
        chain: &[(String, Option<usize>)],
        squash: usize,
        pushes: &mut dyn FnMut() -> Result<Vec<ForcePush>, String>,
    ) -> Result<String, String> {
        if let Some((commit, _)) = chain.iter().find(|(_, h)| h.is_none_or(|h| h < squash)) {
            return Ok(commit.clone());
        }
        let pushes = pushes()?;
        let holds = |c: &str| self.fetched(c) && self.held(c).is_some_and(|h| h >= squash);
        let Some((before, _)) = pushes.iter().rev().find(|(_, after)| holds(after)) else {
            return Err("rebased onto A, and no force-push says from where".to_string());
        };
        if self.fetched(before) && self.held(before).is_none_or(|h| h < squash) {
            Ok(before.clone())
        } else {
            Err(format!(
                "rebased onto A, and {before} can't be fetched or holds A"
            ))
        }
    }

    /// The merge of `a0` and `b0` from their merge base.
    pub fn merge(&self, a0: &str, b0: &str) -> Outcome {
        let Ok(base) = self.git(&["merge-base", a0, b0]) else {
            return Outcome::Unreplayable(format!("{a0} and {b0} have no merge base"));
        };
        let base = format!("--merge-base={}", base.trim());
        let args = [
            "merge-tree",
            "--write-tree",
            "--name-only",
            "--no-messages",
            "-z",
            &base,
            a0,
            b0,
        ];
        match git_status(&self.dir, &args) {
            Ok((0, _)) => Outcome::Clean,
            Ok((_, out)) => {
                // The tree, then each conflicted file, then an empty field.
                let mut files: Vec<String> = out
                    .split('\0')
                    .skip(1)
                    .take_while(|f| !f.is_empty())
                    .map(str::to_string)
                    .collect();
                files.sort();
                files.dedup();
                Outcome::Conflict(files)
            }
            Err(e) => Outcome::Unreplayable(e),
        }
    }
}

/// `main` as the clone fetched it.
pub const MAIN: &str = "refs/remotes/origin/main";

/// PR `number`'s force-pushes, oldest first, from GitHub's GraphQL
/// timeline (`HeadRefForcePushedEvent`): its last 100, or an error when it
/// has more, so a lost one never reads as absent.
pub fn gh_force_pushes(root: &Path, repo: &str, number: u64) -> Result<Vec<ForcePush>, String> {
    let (owner, name) = repo
        .split_once('/')
        .ok_or_else(|| format!("`{repo}` is no owner/name"))?;
    let query = "query($owner:String!,$name:String!,$number:Int!){repository(owner:$owner,\
                 name:$name){pullRequest(number:$number){timelineItems(itemTypes:\
                 [HEAD_REF_FORCE_PUSHED_EVENT],last:100){pageInfo{hasPreviousPage}nodes{...on \
                 HeadRefForcePushedEvent{beforeCommit{oid} afterCommit{oid}}}}}}}";
    let output = Command::new("gh")
        .args(["api", "graphql", "-f"])
        .arg(format!("query={query}"))
        .args([
            "-F",
            &format!("owner={owner}"),
            "-F",
            &format!("name={name}"),
        ])
        .args(["-F", &format!("number={number}")])
        .current_dir(root)
        .output()
        .map_err(|e| format!("`gh` is not available ({e})"))?;
    if !output.status.success() {
        return Err(format!(
            "`gh api graphql` failed for #{number}: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    force_pushes(&String::from_utf8_lossy(&output.stdout), number)
}

/// The force-pushes in GitHub's answer to [`gh_force_pushes`]' query.
pub fn force_pushes(json: &str, number: u64) -> Result<Vec<ForcePush>, String> {
    let value: serde_json::Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let items = "/data/repository/pullRequest/timelineItems";
    let more = value.pointer(&format!("{items}/pageInfo/hasPreviousPage"));
    if more.and_then(serde_json::Value::as_bool) != Some(false) {
        return Err(format!(
            "#{number} has more than 100 force-pushes, or none read"
        ));
    }
    let nodes = value
        .pointer(&format!("{items}/nodes"))
        .and_then(serde_json::Value::as_array)
        .cloned()
        .unwrap_or_default();
    Ok(nodes
        .iter()
        .filter_map(|n| {
            let oid = |k: &str| n.get(k)?.get("oid")?.as_str().map(str::to_string);
            Some((oid("beforeCommit")?, oid("afterCommit")?))
        })
        .collect())
}
