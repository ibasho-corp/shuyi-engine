//! `shuyi-guard`: the floor's guards as a check.
//!
//! A harness's pre-tool hook hands it the tool call as JSON on stdin
//! (Claude Code's and Codex's `PreToolUse`, Cursor's
//! `beforeShellExecution`). It splits the shell command into its simple
//! commands ([`bash`], [`powershell`], as [`words`]), parses each one's
//! program, global options and subcommand, and refuses ([`rules`]):
//!
//! - a forced push, to any branch: `--force`, `-f`, `+refspec`,
//!   `--force-with-lease`, `--mirror`;
//! - `git branch -m`/`-M` of a branch with an open PR (asked of `gh`, the
//!   answer cached), and GitHub's own rename through `gh api`;
//! - a bare `git stash pop` or `drop`, and `git stash clear`;
//! - `git worktree remove` or `move` of a relative path or a bare name,
//!   which git may match to another worktree;
//! - `--no-verify` on a commit, a push or a merge (`git commit -n` too);
//! - a change to `core.hooksPath`: `git config`, `git -c`, `--config-env`,
//!   `GIT_CONFIG_PARAMETERS` and `GIT_CONFIG_COUNT`/`KEY_n`/`VALUE_n`;
//! - `git reset --hard` and `git clean -f` outside a scratch folder.
//!
//! It fails closed: what it can't read is refused, with why and the form
//! that is allowed. Git's own hooks hold what must hold in every harness
//! (ADR-0187 §6); this refuses earlier, and where they can't (a hook
//! skipped with `--no-verify`).

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

pub mod bash;
pub mod powershell;
pub mod rules;
pub mod words;

/// What the guard asks of the machine: the environment, git and `gh`.
pub trait World {
    /// An environment variable of the guard's process.
    fn var(&self, name: &str) -> Option<String>;
    /// The branch checked out in `dir`.
    fn branch(&self, dir: &Path) -> Result<String, String>;
    /// The number of the open PR whose head is `branch`, if any, in `repo`
    /// (`owner/name`) or, without one, in `dir`'s repository.
    fn open_pr(&self, dir: &Path, repo: Option<&str>, branch: &str) -> Result<Option<u64>, String>;
    /// `alias.<name>` in `dir`'s git configuration.
    fn alias(&self, dir: &Path, name: &str) -> Option<String>;
}

/// The shell a command is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shell {
    /// A POSIX shell: Bash, `sh`, Git Bash.
    Bash,
    /// PowerShell, Windows' or 7's.
    PowerShell,
    /// Cursor's hook doesn't say: both readings are checked.
    Either,
}

/// A shell command a harness is about to run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    /// The shell that runs it.
    pub shell: Shell,
    /// Its text.
    pub command: String,
    /// Where it runs, when the hook says.
    pub cwd: Option<PathBuf>,
    /// The input had Cursor's shape (a top-level `command`), whose hook
    /// answers in JSON.
    pub cursor: bool,
}

/// The call in a hook's input, `None` when it is no shell command (a hook
/// matched wider than the shell tools), or why the input can't be read.
pub fn read_call(json: &str) -> Result<Option<Call>, String> {
    let value: serde_json::Value =
        serde_json::from_str(json).map_err(|e| format!("the hook's input isn't JSON ({e})"))?;
    let cwd = value
        .get("cwd")
        .and_then(serde_json::Value::as_str)
        .filter(|cwd| !cwd.is_empty())
        .map(PathBuf::from);
    if let Some(tool) = value.get("tool_name").and_then(serde_json::Value::as_str) {
        let shell = match tool {
            "Bash" | "shell" | "exec_command" | "local_shell" => Shell::Bash,
            "PowerShell" => Shell::PowerShell,
            _ => return Ok(None),
        };
        let command = value
            .pointer("/tool_input/command")
            .ok_or("the hook's input has no `tool_input.command`")?;
        let command = match command {
            serde_json::Value::String(text) => text.clone(),
            // An argv: its words, quoted for the shell.
            serde_json::Value::Array(words) => words
                .iter()
                .map(|w| {
                    w.as_str()
                        .map(|w| format!("'{}'", w.replace('\'', r"'\''")))
                })
                .collect::<Option<Vec<_>>>()
                .ok_or("the hook's `tool_input.command` has a word that isn't text")?
                .join(" "),
            _ => return Err("the hook's `tool_input.command` isn't text".into()),
        };
        return Ok(Some(Call {
            shell,
            command,
            cwd,
            cursor: false,
        }));
    }
    match value.get("command").and_then(serde_json::Value::as_str) {
        Some(command) => Ok(Some(Call {
            shell: Shell::Either,
            command: command.to_owned(),
            cwd,
            cursor: true,
        })),
        None => Err("the hook's input names no tool and no command".into()),
    }
}

/// `Ok` when `call` may run; else the message that refuses it.
pub fn judge(call: &Call, world: &dyn World, fallback_cwd: &Path) -> Result<(), String> {
    let cwd = call.cwd.clone().unwrap_or_else(|| fallback_cwd.to_owned());
    let check = |powershell: bool| -> Result<(), rules::Refusal> {
        let items = if powershell {
            powershell::split(&call.command)
        } else {
            bash::split(&call.command)
        }
        .map_err(|why| rules::Refusal {
            what: format!("a command it can't read ({why}), so it refuses it"),
            allowed: rules::PARSE,
        })?;
        let mut walk = rules::Walk::new(world, cwd.clone(), powershell);
        walk.items(&items)?;
        walk.finish()
    };
    let found = match call.shell {
        Shell::Bash => check(false),
        Shell::PowerShell => check(true),
        // Refused when either reading refuses something it read; a
        // command neither shell reads is refused too.
        Shell::Either => {
            let both = [check(false), check(true)];
            let read = both.iter().find_map(|found| match found {
                Err(refusal) if refusal.allowed != rules::PARSE => Some(refusal.clone()),
                _ => None,
            });
            match (read, &both[0]) {
                (Some(refusal), _) => Err(refusal),
                (None, Err(unread)) if both[1].is_err() => Err(unread.clone()),
                _ => Ok(()),
            }
        }
    };
    found.map_err(|refusal| message(&refusal))
}

/// The refusal as the agent reads it: the rule and the allowed form.
pub fn message(refusal: &rules::Refusal) -> String {
    format!(
        "shuyi-guard refused this command: {}.\nAllowed: {}.\n(The floor's guards, ticket 3741: \
         crates/guard.)",
        refusal.what, refusal.allowed
    )
}

/// The machine itself: git, `gh` and the process's environment.
pub struct System;

/// How long `gh`'s answer that a branch has an open PR is kept, in
/// seconds. That it has none is never kept: a PR opened since would let a
/// rename through.
const PR_CACHE_SECONDS: u64 = 300;

impl System {
    fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
        let output = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(args)
            .output()
            .map_err(|e| format!("git doesn't run: {e}"))?;
        if !output.status.success() {
            return Err(format!(
                "`git {}` failed: {}",
                args.join(" "),
                String::from_utf8_lossy(&output.stderr).trim()
            ));
        }
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
    }

    /// `<git common dir>/shuyi/guard-prs.tsv`: the repository (`-` for
    /// the checkout's own), the branch, its open PR's number, and the
    /// second it was asked.
    fn cache(dir: &Path) -> Option<PathBuf> {
        let common = Self::git(
            dir,
            &["rev-parse", "--path-format=absolute", "--git-common-dir"],
        )
        .ok()?;
        Some(PathBuf::from(common).join("shuyi").join("guard-prs.tsv"))
    }
}

/// The cache's key of `branch` in `repo` (`-`: the checkout's own).
fn cache_key(repo: Option<&str>, branch: &str) -> String {
    format!("{}\t{branch}", repo.unwrap_or("-"))
}

/// The open PR the cache's `text` holds for `key`, asked less than
/// [`PR_CACHE_SECONDS`] before `now`.
fn cached(text: &str, key: &str, now: u64) -> Option<u64> {
    text.lines().rev().find_map(|line| {
        let (name, at) = line.rsplit_once('\t')?;
        let (name, number) = name.rsplit_once('\t')?;
        let at: u64 = at.parse().ok()?;
        (name == key && now.saturating_sub(at) < PR_CACHE_SECONDS)
            .then(|| number.parse().ok())
            .flatten()
    })
}

/// The cache's `text` with `key`'s line, open PR `number` asked at `now`,
/// in place of any it had.
fn remembered(text: &str, key: &str, number: u64, now: u64) -> String {
    let mut out = String::new();
    for line in text.lines().filter(|line| {
        line.rsplit_once('\t')
            .and_then(|(rest, _)| rest.rsplit_once('\t'))
            .map(|(name, _)| name)
            != Some(key)
    }) {
        let _ = writeln!(out, "{line}");
    }
    let _ = writeln!(out, "{key}\t{number}\t{now}");
    out
}

/// `gh`'s answer: the open PR whose head is `branch`. It needs `gh` signed
/// in to GitHub, which no test machine is sure to have; what is done with
/// its answer is [`cached`] and [`remembered`], tested.
fn ask_gh(dir: &Path, repo: Option<&str>, branch: &str) -> Result<Option<u64>, String> {
    let mut gh = Command::new("gh");
    gh.args(["pr", "list", "--state", "open", "--head", branch])
        .args(["--json", "number", "--jq", ".[0].number"])
        .current_dir(dir);
    if let Some(repo) = repo {
        gh.args(["--repo", repo]);
    }
    let output = gh.output().map_err(|e| format!("`gh` doesn't run: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "`gh pr list` failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().parse().ok())
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

impl World for System {
    fn var(&self, name: &str) -> Option<String> {
        std::env::var(name).ok().filter(|v| !v.is_empty())
    }

    fn branch(&self, dir: &Path) -> Result<String, String> {
        Self::git(dir, &["symbolic-ref", "--short", "HEAD"])
    }

    fn open_pr(&self, dir: &Path, repo: Option<&str>, branch: &str) -> Result<Option<u64>, String> {
        let cache = Self::cache(dir);
        let text = cache
            .as_ref()
            .and_then(|path| std::fs::read_to_string(path).ok())
            .unwrap_or_default();
        let key = cache_key(repo, branch);
        if let Some(number) = cached(&text, &key, now()) {
            return Ok(Some(number));
        }
        let answer = ask_gh(dir, repo, branch)?;
        if let (Some(path), Some(number)) = (cache, answer) {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let _ = std::fs::write(path, remembered(&text, &key, number, now()));
        }
        Ok(answer)
    }

    fn alias(&self, dir: &Path, name: &str) -> Option<String> {
        Self::git(dir, &["config", "--get", &format!("alias.{name}")])
            .ok()
            .filter(|value| !value.is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cache_keeps_an_open_pr_for_five_minutes() {
        let key = cache_key(Some("o/r"), "t1-x");
        assert_eq!(key, "o/r\tt1-x");
        assert_eq!(cache_key(None, "t1-x"), "-\tt1-x");
        let text = remembered("", &key, 812, 1_000);
        assert_eq!(text, "o/r\tt1-x\t812\t1000\n");
        assert_eq!(cached(&text, &key, 1_000), Some(812));
        assert_eq!(cached(&text, &key, 1_299), Some(812));
        // At five minutes it is asked again.
        assert_eq!(cached(&text, &key, 1_300), None);
        assert_eq!(cached(&text, "-\tt1-x", 1_000), None);
        // A newer answer takes the key's line; the others stay, each whole.
        let both = remembered(&remembered(&text, "-\tother", 7, 1_000), &key, 900, 1_100);
        assert_eq!(both, "-\tother\t7\t1000\no/r\tt1-x\t900\t1100\n");
        assert_eq!(cached(&both, &key, 1_100), Some(900));
        assert_eq!(cached(&both, "-\tother", 1_100), Some(7));
        assert_eq!(cached("not a line\n-\tx\tnan\t1\n", "-\tx", 1), None);
    }

    /// A temporary repository on `branch`, with an alias.
    fn repository(name: &str, branch: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("shuyi-guard-lib-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for args in [
            vec!["init", "-q", &format!("--initial-branch={branch}")],
            vec!["config", "alias.p", "push -f"],
        ] {
            let status = Command::new("git")
                .args(&args)
                .current_dir(&dir)
                .status()
                .unwrap();
            assert!(status.success(), "git {args:?}");
        }
        dir
    }

    #[test]
    fn the_system_reads_git_and_the_cache() {
        let dir = repository("system", "t1-x");
        assert_eq!(System.branch(&dir), Ok("t1-x".to_owned()));
        assert_eq!(System.alias(&dir, "p"), Some("push -f".to_owned()));
        assert_eq!(System.alias(&dir, "none"), None);
        assert!(System.var("PATH").is_some());
        assert_eq!(System.var("SHUYI_GUARD_NEVER_SET"), None);
        // A fresh answer in the cache is read without asking `gh`.
        let cache = System::cache(&dir).unwrap();
        assert!(
            cache.ends_with("shuyi/guard-prs.tsv"),
            "{}",
            cache.display()
        );
        std::fs::create_dir_all(cache.parent().unwrap()).unwrap();
        std::fs::write(&cache, remembered("", &cache_key(None, "t1-x"), 812, now())).unwrap();
        assert_eq!(System.open_pr(&dir, None, "t1-x"), Ok(Some(812)));
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Cursor's hook names no shell: a command only one reads is judged by
    /// that one.
    #[test]
    fn a_command_only_powershell_reads_is_judged_by_it() {
        let call = |command: &str| Call {
            shell: Shell::Either,
            command: command.to_owned(),
            cwd: None,
            cursor: true,
        };
        let here = std::env::temp_dir();
        assert_eq!(judge(&call("echo (1)"), &System, &here), Ok(()));
        assert!(judge(&call("echo (git stash pop)"), &System, &here).is_err());
        assert!(judge(&call("echo (1"), &System, &here).is_err());
        // Bash runs the backticks; PowerShell reads them as escapes. A
        // refusal either reading finds stands.
        assert!(judge(&call("echo `git stash pop`"), &System, &here).is_err());
    }

    #[test]
    fn a_hook_names_where_its_command_runs() {
        let input = serde_json::json!({
            "tool_name": "Bash",
            "tool_input": { "command": "git status" },
            "cwd": "/work/x",
        });
        let call = read_call(&input.to_string()).unwrap().unwrap();
        assert_eq!(call.cwd, Some(PathBuf::from("/work/x")));
        let empty = input.to_string().replace("/work/x", "");
        assert_eq!(read_call(&empty).unwrap().unwrap().cwd, None);
    }

    /// An answer older than five minutes, by the clock, is asked again.
    #[test]
    fn a_stale_answer_is_not_read() {
        let dir = repository("stale", "t1-x");
        let cache = System::cache(&dir).unwrap();
        std::fs::create_dir_all(cache.parent().unwrap()).unwrap();
        let asked = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs()
            - 1_000;
        std::fs::write(&cache, remembered("", &cache_key(None, "t1-x"), 812, asked)).unwrap();
        // `gh` is asked now: whatever it says (no PR, or an error where it
        // isn't signed in), it isn't the stale 812.
        assert_ne!(System.open_pr(&dir, None, "t1-x"), Ok(Some(812)));
        let _ = std::fs::remove_dir_all(dir);
    }
}
