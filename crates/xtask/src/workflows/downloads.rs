//! Rule 9 of `check-workflows` (ticket 4232): CI's downloads by `curl` and
//! cargo-deny's fetch outlast a runner that loses its network for a few
//! minutes, as rule 7 makes cargo's and rustup's.
//!
//! It reads each step's `run:` in a workflow, and in a composite action
//! (`.github/actions/<name>/action.yml`), and fails:
//!
//! - a `curl` that downloads (a URL that isn't the runner's own,
//!   `localhost`, `127.0.0.1` or `[::1]`, or one in a variable) without
//!   `--retry-all-errors` and a `--retry` whose waits add up to
//!   [`MIN_WAIT_SECONDS`] (with `--retry-delay`, its count times the
//!   delay; without, curl's own doubling from one second, ten minutes at
//!   most each), and a `--retry-max-time` under them. Not
//!   `--retry-connrefused`: curl 8 (`src/tool_operate.c`) retries a
//!   failed connection with it only when the system says *refused*, and a
//!   runner without its network says *unreachable* too ("Failed to connect
//!   to github.com port 443 after 3 ms"). [`CURL_RETRY`] is the one form
//!   the repository writes.
//! - a `wget` that downloads: write it as `curl` with that form.
//! - a step that `uses:` [`DENY_ACTION`]: cargo-deny 0.22 fetches the
//!   advisory database once, with no setting to retry it, and the action
//!   runs the fetch and the check in one container.
//! - a `cargo deny … check` without `--offline`. The repository's
//!   `.github/actions/cargo-deny` fetches what the check reads, retrying
//!   for seven minutes, and the check then fetches nothing.
//! - a step that `uses:` [`INSTALL_ACTION`] (ticket 4233): at v2.90.14 it
//!   tries a download 11 times, 1 to 10 seconds apart, with `curl --retry
//!   10` and no `--retry-all-errors`, about 55 seconds against a connection
//!   that fails at once. `scripts/install-tool.sh` installs CI's tools
//!   instead, pinned and checked by SHA-256, with [`CURL_RETRY`].
//! - an `apt-get` (or `apt`) that downloads (`update`, `install`,
//!   `upgrade` and the others of [`APT_DOWNLOADS`], not simulated) without
//!   an `-o Acquire::Retries=<n>` whose waits add up to
//!   [`MIN_WAIT_SECONDS`] (ticket 4235). apt 2.3.7 and later wait
//!   `min(2^(k-1), 30)` seconds before its retry `k` of a transient
//!   failure (`apt-pkg/acquire-worker.cc`): a refused or timed-out
//!   connection, a failed name lookup, a 5xx. [`APT_RETRY`] is the form.
//! - a `pip install` or `pip download` that reaches an index (no
//!   `--no-index`) without a `--retries` whose waits add up to
//!   [`MIN_WAIT_SECONDS`]: pip gives urllib3 `Retry(total=<retries>,
//!   backoff_factor=0.25)` (`src/pip/_internal/network/session.py`), which
//!   waits nothing before its first retry, then `0.25 * 2^(k-1)` seconds,
//!   120 at most. [`PIP_RETRY`] is the form.
//! - a `playwright install` of a browser: Playwright's downloader tries
//!   five times with no wait between (`retryCount`,
//!   `server/registry/browserFetcher.ts`), and has no setting for more.
//!   It runs under [`RETRY_SCRIPT`].
//!
//! Rule 10 (ticket 4243) reads the same commands, in the same files, and
//! fails a long option (`--check`, `--strict`) given to one of
//! [`SUM_TOOLS`]: GNU's take them, and the `sha256sum` of a macOS runner
//! takes none (`usage: sha256sum [-bctwz] [files ...]`), which failed every
//! `test (macos-latest)` job at `scripts/install-tool.sh`'s check of its
//! download. A bare `--`, which ends the options, and `shasum`'s long
//! options (Perl's, the same everywhere) pass. A script checks a download
//! with [`SHA256_SCRIPT`]'s `check_sha256`, which compares the digest's text.
//!
//! Any command run under [`RETRY_SCRIPT`] passes: the script tries it
//! again after any failure for longer than [`MIN_WAIT_SECONDS`].
//!
//! It reads the scripts a `run:` runs by path the same way (ticket 4233,
//! [`check_scripts`]): `bash scripts/x.sh`, `sh`, `source` or `.` before
//! the path, or the path as the command, relative or under
//! `$GITHUB_WORKSPACE`, resolved against the folder that holds the
//! workflow's `.github`, and the scripts those scripts run in turn. Two
//! variables are followed too (ticket 4238): a reusable workflow's input
//! that names a script (`check: tools/x.sh` given to `uses:
//! ./.github/workflows/<x>.yml`, whose step runs `bash "$CHECK"` with
//! `CHECK: ${{ inputs.check }}` in its `env:`), and a path under a
//! script's own folder (`$(dirname "$0")/`, or `$here/` after
//! `here=$(cd "$(dirname "$0")" && pwd)`). A path in any other variable, a
//! script that isn't there (a template stage's workflow runs the base's),
//! or one of [`NOT_CIS`], isn't read.
//!
//! A command is read as the shell would split it, roughly: quotes kept
//! together, `\` joining lines, a comment dropped, and a command ending at
//! a newline, `;`, `|`, `&`, a parenthesis or a backtick.

use std::collections::HashSet;
use std::fs;
use std::path::Path;

use serde_norway::{Mapping, Value};

use super::text_of;

/// The retries every downloading `curl` carries: 40 tries 10 seconds
/// apart wait 400 seconds, after any error.
pub const CURL_RETRY: &str = "--retry 40 --retry-delay 10 --retry-all-errors";

/// The retries every downloading `apt-get` carries: on apt 2.3.7 and later,
/// waits of 1, 2, 4, 8 and 16 seconds, then fifteen of 30, 481 seconds in
/// all.
pub const APT_RETRY: &str = "-o Acquire::Retries=20";

/// The retries every `pip install` carries: urllib3's waits of 0, 0.5, 1
/// … 64 seconds, then three of 120, 487.5 seconds in all.
pub const PIP_RETRY: &str = "--retries 12";

/// The script that runs a command until it passes, waiting longer each
/// time (its `waits=(…)` line, which [`check_retry_script`] holds): the
/// form of a download whose tool has no retry that waits long enough.
pub const RETRY_SCRIPT: &str = "scripts/retry.sh";

/// The script whose `check_sha256 <file> <sha256>` checks a download on
/// every runner: it reads the digest and compares the text, with no tool's
/// check mode.
pub const SHA256_SCRIPT: &str = "scripts/sha256.sh";

/// The checksum tools whose long options only GNU's take (rule 10): on
/// macOS they are BSD's `md5` under these names, with short options only.
pub const SUM_TOOLS: [&str; 6] = [
    "md5sum",
    "sha1sum",
    "sha224sum",
    "sha256sum",
    "sha384sum",
    "sha512sum",
];

/// The `apt-get` commands that download.
pub const APT_DOWNLOADS: [&str; 9] = [
    "update",
    "install",
    "reinstall",
    "upgrade",
    "dist-upgrade",
    "full-upgrade",
    "download",
    "source",
    "build-dep",
];

/// The least time a download's retries wait in all: six minutes.
pub const MIN_WAIT_SECONDS: u64 = 360;

/// The action whose fetch of the advisory database isn't retried.
pub const DENY_ACTION: &str = "EmbarkStudios/cargo-deny-action";

/// The scripts CI runs that aren't CI's own: the players' installer, which
/// `binaries.yml` runs to test it, retries as a player's machine needs
/// (ticket 4233 leaves it out).
pub const NOT_CIS: [&str; 1] = ["site/static/install.sh"];

/// The action whose downloads give up after about 55 seconds.
pub const INSTALL_ACTION: &str = "taiki-e/install-action";

/// The longest wait curl's doubling reaches, in seconds.
const CURL_MAX_BACKOFF: u64 = 600;

/// The longest wait apt's doubling reaches, in seconds
/// (`Acquire::Retries::Delay::Maximum`'s default).
const APT_MAX_BACKOFF: u64 = 30;

/// The longest wait urllib3's doubling reaches under pip, in seconds
/// (`DEFAULT_BACKOFF_MAX`), and its factor in quarter seconds.
const PIP_MAX_BACKOFF: u64 = 120;

/// Words that may stand before a command's own word.
const PREFIXES: [&str; 16] = [
    "if", "then", "else", "elif", "do", "while", "until", "!", "sudo", "time", "exec", "env",
    "command", "as_root", "$as_root", "$sudo",
];

/// Rule 9 over a workflow's jobs, `display` its path.
pub fn check(display: &str, jobs: &Mapping) -> Vec<String> {
    let mut errors = Vec::new();
    for (job_id, job) in jobs {
        let job_id = text_of(job_id).unwrap_or_default();
        if let Some(steps) = job.get("steps").and_then(Value::as_sequence) {
            errors.extend(check_steps(display, &format!("job `{job_id}`"), steps));
        }
    }
    errors
}

/// Rule 9 over a composite action's file (`text`), `display` its path.
pub fn check_action(display: &str, text: &str) -> Vec<String> {
    let yaml: Value = match serde_norway::from_str(text) {
        Ok(yaml) => yaml,
        Err(e) => return vec![format!("{display}: doesn't parse as YAML: {e}")],
    };
    let steps = yaml
        .get("runs")
        .and_then(|runs| runs.get("steps"))
        .and_then(Value::as_sequence);
    steps.map_or_else(Vec::new, |steps| check_steps(display, "the action", steps))
}

/// Rule 9 over one list of steps, `owner` the job or the action.
fn check_steps(display: &str, owner: &str, steps: &[Value]) -> Vec<String> {
    let mut errors = Vec::new();
    for (index, step) in steps.iter().enumerate() {
        let name = step
            .get("name")
            .and_then(text_of)
            .unwrap_or_else(|| format!("step {}", index + 1));
        let at = format!("{display}: {owner}, step `{name}`");
        let action = step
            .get("uses")
            .and_then(Value::as_str)
            .and_then(|uses| uses.split('@').next())
            .map(str::trim);
        if action == Some(DENY_ACTION) {
            errors.push(format!(
                "{at}: `{DENY_ACTION}` fetches the advisory database once, with no \
                 retry: use `./.github/actions/cargo-deny`, then `cargo deny --offline \
                 … check` (ticket 4232)"
            ));
        }
        if action == Some(INSTALL_ACTION) {
            errors.push(format!(
                "{at}: `{INSTALL_ACTION}` gives up on a connection that fails after \
                 about 55 seconds: install with `bash scripts/install-tool.sh \
                 <tool>@<version>` (ticket 4233)"
            ));
        }
        if let Some(script) = step.get("run").and_then(Value::as_str) {
            for command in commands(script) {
                if let Some(why) = check_command(&command) {
                    let ticket = ticket_of(&why, "4232");
                    errors.push(format!("{at}: {why} (ticket {ticket})"));
                }
            }
        }
    }
    errors
}

/// Rule 9 over the scripts that the workflows and actions in `runners`
/// (each its path from `root` and its text) run by path.
pub fn check_scripts(root: &Path, runners: &[(String, String)]) -> Vec<String> {
    let mut errors = Vec::new();
    for script in scripts_run(root, runners) {
        if NOT_CIS.contains(&script.path.as_str()) {
            continue;
        }
        let text = match fs::read_to_string(root.join(&script.path)) {
            Ok(text) => text,
            Err(e) => {
                errors.push(format!("{}: {e}", script.path));
                continue;
            }
        };
        for command in commands(&text) {
            if let Some(why) = check_command(&command) {
                let ticket = ticket_of(&why, "4233");
                errors.push(format!(
                    "{}, run by {}: {why} (ticket {ticket})",
                    script.path, script.by
                ));
            }
        }
    }
    errors
}

/// Rule 9 over [`RETRY_SCRIPT`] itself: its `waits=(…)`, in seconds, add
/// up to [`MIN_WAIT_SECONDS`].
pub fn check_retry_script(root: &Path) -> Vec<String> {
    let text = match fs::read_to_string(root.join(RETRY_SCRIPT)) {
        Ok(text) => text,
        Err(e) => return vec![format!("{RETRY_SCRIPT}: {e}")],
    };
    let waits = text.lines().find_map(|line| {
        line.trim()
            .strip_prefix("waits=(")?
            .strip_suffix(')')
            .map(|list| {
                list.split_whitespace()
                    .map(str::parse::<u64>)
                    .collect::<Result<Vec<_>, _>>()
            })
    });
    match waits {
        Some(Ok(waits)) if waits.iter().sum::<u64>() >= MIN_WAIT_SECONDS => Vec::new(),
        Some(Ok(waits)) => vec![format!(
            "{RETRY_SCRIPT}: its waits add up to {} seconds, under {MIN_WAIT_SECONDS} \
             (ticket 4235)",
            waits.iter().sum::<u64>()
        )],
        _ => vec![format!(
            "{RETRY_SCRIPT}: no `waits=(…)` line of seconds, which rule 9 reads (ticket 4235)"
        )],
    }
}

/// A script that CI runs by path.
#[derive(Debug, PartialEq, Eq)]
pub struct Script {
    /// Its path from the root.
    pub path: String,
    /// The workflow, action or script that runs it first.
    pub by: String,
}

/// Every script that is there and that the workflows and actions in
/// `runners` run by path, or that those scripts run in turn, in the order
/// they are found.
pub fn scripts_run(root: &Path, runners: &[(String, String)]) -> Vec<Script> {
    let mut walk = Walk {
        root,
        seen: HashSet::new(),
        queue: Vec::new(),
        found: Vec::new(),
    };
    for (display, text) in runners {
        let base = display
            .find(".github/")
            .map_or("", |at| &display[..at])
            .to_string();
        walk.queue.push(Run {
            base: base.clone(),
            by: display.clone(),
            folder: None,
            shell: runs_of(text).join("\n"),
        });
        for (relative, by) in input_scripts(root, &base, display, text) {
            walk.visit(&base, &relative, by);
        }
    }
    let mut next = 0;
    while let Some(run) = walk.queue.get(next).cloned() {
        next += 1;
        let vars = run.folder.as_ref().map(|_| folder_vars(&run.shell));
        let own = run.folder.as_deref().zip(vars.as_deref());
        for command in commands(&run.shell) {
            if let Some(relative) = script_path(&command, own) {
                walk.visit(&run.base, &relative, run.by.clone());
            }
        }
    }
    walk.found
}

/// A shell [`scripts_run`] reads.
#[derive(Clone)]
struct Run {
    /// The folder that holds `.github`, from the root.
    base: String,
    /// Who runs it: a workflow, an action or a script.
    by: String,
    /// A script's own folder, from `base` (`""` at its top); `None` for a
    /// workflow's or an action's `run:`s.
    folder: Option<String>,
    /// The shell.
    shell: String,
}

/// [`scripts_run`]'s queue and what it found.
struct Walk<'a> {
    root: &'a Path,
    seen: HashSet<String>,
    queue: Vec<Run>,
    found: Vec<Script>,
}

impl Walk<'_> {
    /// Reads the script at `relative` (from `base`) once, if it is there,
    /// `by` what runs it.
    fn visit(&mut self, base: &str, relative: &str, by: String) {
        let path = format!("{base}{relative}");
        if !self.seen.insert(path.clone()) {
            return;
        }
        let Ok(text) = fs::read_to_string(self.root.join(&path)) else {
            return;
        };
        let folder = Path::new(relative)
            .parent()
            .map_or(String::new(), |folder| {
                folder.to_string_lossy().into_owned()
            });
        self.queue.push(Run {
            base: base.to_string(),
            by: path.clone(),
            folder: Some(folder),
            shell: text,
        });
        self.found.push(Script { path, by });
    }
}

/// The scripts a workflow (`display`, its `text`) hands a reusable
/// workflow of its own as an input (ticket 4238): a job's `with:` value
/// ending `.sh`, given to `uses: ./.github/workflows/<x>.yml`, whose step
/// takes that input into an `env:` variable and runs `bash "$<VAR>"`. Each
/// is its path from `base`, and what runs it.
fn input_scripts(root: &Path, base: &str, display: &str, text: &str) -> Vec<(String, String)> {
    let Ok(yaml) = serde_norway::from_str::<Value>(text) else {
        return Vec::new();
    };
    let Some(jobs) = yaml.get("jobs").and_then(Value::as_mapping) else {
        return Vec::new();
    };
    let mut scripts = Vec::new();
    for job in jobs.values() {
        let Some(callee) = job
            .get("uses")
            .and_then(Value::as_str)
            .and_then(|uses| uses.trim().strip_prefix("./"))
            .filter(|uses| uses.starts_with(".github/workflows/"))
        else {
            continue;
        };
        let Some(with) = job.get("with").and_then(Value::as_mapping) else {
            continue;
        };
        let callee = format!("{base}{callee}");
        let Ok(callee_text) = fs::read_to_string(root.join(&callee)) else {
            continue;
        };
        let inputs = script_inputs(&callee_text);
        for (key, value) in with {
            let (Some(key), Some(value)) = (key.as_str(), value.as_str()) else {
                continue;
            };
            let value = value.trim();
            if inputs.contains(key) && Path::new(value).extension().is_some_and(|ext| ext == "sh") {
                let relative = value.strip_prefix("./").unwrap_or(value);
                let by = format!("{display} (input `{key}` of {callee})");
                scripts.push((relative.to_string(), by));
            }
        }
    }
    scripts
}

/// The inputs of a reusable workflow (`text`) that one of its steps runs
/// as a script: the step's `env:` holds `<VAR>: ${{ inputs.<name> }}`, and
/// its `run:` runs `bash "$<VAR>"` (or `sh`, `source`, `.`).
fn script_inputs(text: &str) -> HashSet<String> {
    let mut inputs = HashSet::new();
    let Ok(yaml) = serde_norway::from_str::<Value>(text) else {
        return inputs;
    };
    let Some(jobs) = yaml.get("jobs").and_then(Value::as_mapping) else {
        return inputs;
    };
    let steps = jobs
        .values()
        .filter_map(|job| job.get("steps").and_then(Value::as_sequence))
        .flatten();
    for step in steps {
        let (Some(env), Some(run)) = (
            step.get("env").and_then(Value::as_mapping),
            step.get("run").and_then(Value::as_str),
        ) else {
            continue;
        };
        let words: Vec<String> = commands(run)
            .iter()
            .filter_map(|command| script_word(command).map(str::to_string))
            .collect();
        for (var, value) in env {
            let (Some(var), Some(value)) = (var.as_str(), value.as_str()) else {
                continue;
            };
            let value: String = value.chars().filter(|c| !c.is_whitespace()).collect();
            let Some(name) = value
                .strip_prefix("${{inputs.")
                .and_then(|rest| rest.strip_suffix("}}"))
            else {
                continue;
            };
            if words
                .iter()
                .any(|word| *word == format!("${var}") || *word == format!("${{{var}}}"))
            {
                inputs.insert(name.to_string());
            }
        }
    }
    inputs
}

/// The ways a script names its own path, in `$(dirname …)`.
const OWN_PATHS: [&str; 3] = ["$0", "${0}", "${BASH_SOURCE[0]}"];

/// The variables a script (`text`) sets to its own folder (ticket 4238):
/// `here=$(cd "$(dirname "$0")" && pwd)` or `here=$(dirname "$0")`, quotes
/// or none, `$0` or `${BASH_SOURCE[0]}`.
fn folder_vars(text: &str) -> Vec<String> {
    let forms: Vec<String> = OWN_PATHS
        .iter()
        .flat_map(|own| {
            [
                format!("$(dirname {own})"),
                format!("$(cd $(dirname {own}) && pwd)"),
                format!("$(cd $(dirname {own}); pwd)"),
            ]
        })
        .collect();
    text.lines()
        .filter_map(|line| {
            let line = line.trim().replace('"', "");
            let (name, value) = line.split_once('=')?;
            let name_ok =
                !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
            (name_ok && forms.iter().any(|form| *form == value)).then(|| name.to_string())
        })
        .collect()
}

/// `path` without its start that names the script's own folder: a
/// variable of `vars` (`$here/`, `${here}/`) or `$(dirname "$0")/`.
fn in_own_folder<'a>(path: &'a str, vars: &[String]) -> Option<&'a str> {
    let starts = OWN_PATHS
        .iter()
        .map(|own| format!("$(dirname {own})/"))
        .chain(
            vars.iter()
                .flat_map(|var| [format!("${var}/"), format!("${{{var}}}/")]),
        );
    starts
        .into_iter()
        .find_map(|start| path.strip_prefix(start.as_str()))
}

/// The shell of every `run:` in a workflow's or an action's YAML (none if
/// it doesn't parse: [`check`] says so).
fn runs_of(text: &str) -> Vec<String> {
    fn walk(value: &Value, runs: &mut Vec<String>) {
        match value {
            Value::Mapping(map) => {
                for (key, value) in map {
                    match (key.as_str(), value.as_str()) {
                        (Some("run"), Some(shell)) => runs.push(shell.to_string()),
                        _ => walk(value, runs),
                    }
                }
            }
            Value::Sequence(items) => items.iter().for_each(|item| walk(item, runs)),
            _ => {}
        }
    }
    let mut runs = Vec::new();
    if let Ok(yaml) = serde_norway::from_str::<Value>(text) {
        walk(&yaml, &mut runs);
    }
    runs
}

/// The word one command runs as a script: the path after `bash`, `sh`,
/// `source` or `.`, or the command's own word.
fn script_word(words: &[String]) -> Option<&str> {
    let start = words
        .iter()
        .position(|word| !PREFIXES.contains(&word.as_str()) && !is_assignment(word))?;
    let program = words[start].as_str();
    if matches!(program, "bash" | "sh" | "source" | ".") {
        words[start + 1..]
            .iter()
            .find(|word| !word.starts_with('-'))
            .map(String::as_str)
    } else {
        Some(program)
    }
}

/// The script one command runs by path, relative to the folder that holds
/// `.github`, if any. `own` is a script's own folder (from that folder)
/// and the variables it sets to it ([`folder_vars`]), for a path under it.
fn script_path(words: &[String], own: Option<(&str, &[String])>) -> Option<String> {
    let path = script_word(words)?;
    let path = ["$GITHUB_WORKSPACE/", "${GITHUB_WORKSPACE}/"]
        .iter()
        .find_map(|workspace| path.strip_prefix(workspace))
        .unwrap_or(path);
    let (folder, path) = own
        .and_then(|(folder, vars)| Some((folder, in_own_folder(path, vars)?)))
        .unwrap_or(("", path));
    let path = path.strip_prefix("./").unwrap_or(path);
    let plain = !path.contains('$') && !path.starts_with('/') && !path.contains("..");
    let shell = Path::new(path)
        .extension()
        .is_some_and(|extension| extension == "sh");
    let path = if folder.is_empty() {
        path.to_string()
    } else {
        format!("{folder}/{path}")
    };
    (plain && shell).then_some(path)
}

/// The ticket that made the rule `why` names: 4243 for a checksum tool's
/// long option, 4235 for apt, pip and Playwright, else `otherwise`.
fn ticket_of<'a>(why: &str, otherwise: &'a str) -> &'a str {
    let newer = ["`apt-get ", "`pip ", "`playwright "];
    let sum = SUM_TOOLS.iter().any(|tool| {
        why.strip_prefix('`')
            .is_some_and(|rest| rest.starts_with(tool))
    });
    if sum {
        "4243"
    } else if newer.iter().any(|start| why.starts_with(start)) {
        "4235"
    } else {
        otherwise
    }
}

/// Rule 10: the long option a checksum tool of [`SUM_TOOLS`] is given, if
/// any. A bare `--` ends the options, and what follows it names files.
fn sum_long_option(program: &str, args: &[String]) -> Option<String> {
    if !SUM_TOOLS.contains(&program) {
        return None;
    }
    let option = args
        .iter()
        .take_while(|arg| *arg != "--")
        .find(|arg| arg.starts_with("--"))?;
    Some(format!(
        "`{program} {option}` is GNU's alone: a macOS runner's `{program}` takes no long \
         option. Check a download with `check_sha256 <file> <sha256>` of \
         `{SHA256_SCRIPT}`, or write the short option"
    ))
}

/// What is wrong with one command, if anything.
fn check_command(words: &[String]) -> Option<String> {
    let start = words
        .iter()
        .position(|word| !PREFIXES.contains(&word.as_str()) && !is_assignment(word))?;
    let program = words[start].rsplit(['/', '\\']).next().unwrap_or_default();
    let args = &words[start + 1..];
    if matches!(program, "bash" | "sh") && runs_retry_script(args) {
        return None;
    }
    let playwright = if program == "playwright" {
        Some(args)
    } else {
        args.iter()
            .position(|word| word == "playwright")
            .map(|at| &args[at + 1..])
    };
    if playwright.is_some_and(|rest| {
        rest.first().is_some_and(|word| word == "install") && !rest.iter().any(|w| w == "--dry-run")
    }) {
        return Some(format!(
            "`playwright install` downloads with five tries and no wait between: run it \
             under `bash {RETRY_SCRIPT}`"
        ));
    }
    if args.len() >= 2 && args[0] == "-m" && args[1] == "pip" {
        return pip_fetches(&args[2..]);
    }
    if let Some(why) = sum_long_option(program, args) {
        return Some(why);
    }
    match program {
        "apt-get" | "apt" => apt_fetches(args),
        "pip" | "pip3" => pip_fetches(args),
        _ if program.starts_with("pip3.") => pip_fetches(args),
        "curl" if downloads(args) => curl_retry(args)
            .err()
            .map(|why| format!("`curl` downloads {why}: write `curl {CURL_RETRY}`")),
        "wget" if downloads(args) => Some(format!(
            "`wget` downloads with no retry of a refused connection: write it as \
             `curl {CURL_RETRY}`"
        )),
        "cargo" => {
            let mut rest = args.iter().skip_while(|word| word.starts_with('+'));
            (rest.next().is_some_and(|word| word == "deny"))
                .then(|| deny_fetches(args))
                .flatten()
        }
        "cargo-deny" => deny_fetches(args),
        _ => None,
    }
}

/// Whether a `bash` or `sh` runs [`RETRY_SCRIPT`] (from any folder).
fn runs_retry_script(args: &[String]) -> bool {
    args.iter()
        .find(|word| !word.starts_with('-'))
        .is_some_and(|script| {
            script == RETRY_SCRIPT || script.ends_with(&format!("/{RETRY_SCRIPT}"))
        })
}

/// The value of an option written `-o X=v`, `-oX=v` or `--option X=v`
/// (the last one written), for apt's `name`.
fn apt_option<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    let mut found = None;
    for (at, arg) in args.iter().enumerate() {
        let setting = match arg.as_str() {
            "-o" | "--option" => args.get(at + 1).map(String::as_str),
            _ => arg.strip_prefix("-o"),
        };
        if let Some(value) = setting
            .and_then(|s| s.strip_prefix(name))
            .and_then(|s| s.strip_prefix('='))
        {
            found = Some(value);
        }
    }
    found
}

/// What is wrong with an `apt-get`'s retries, if it downloads.
fn apt_fetches(args: &[String]) -> Option<String> {
    let command = args
        .iter()
        .find(|word| !word.starts_with('-') && !word.contains("::"))?;
    let simulated = args.iter().any(|word| {
        matches!(
            word.as_str(),
            "-s" | "--simulate"
                | "--dry-run"
                | "--just-print"
                | "--no-act"
                | "--recon"
                | "--print-uris"
        )
    });
    if !APT_DOWNLOADS.contains(&command.as_str()) || simulated {
        return None;
    }
    let why = if apt_option(args, "Acquire::Retries::Delay")
        .is_some_and(|v| matches!(v, "false" | "0" | "no"))
    {
        "with `Acquire::Retries::Delay` off, retries that don't wait".to_string()
    } else {
        match apt_option(args, "Acquire::Retries").map(str::parse::<u64>) {
            None => "with apt's three retries, 7 seconds in all".to_string(),
            Some(Err(_)) => "with an `Acquire::Retries` that isn't a number".to_string(),
            Some(Ok(tries)) => {
                let waits: u64 = (0..tries.min(64))
                    .map(|i| (1u64 << i).min(APT_MAX_BACKOFF))
                    .sum();
                if waits >= MIN_WAIT_SECONDS {
                    return None;
                }
                format!("with retries that wait {waits} seconds in all, under {MIN_WAIT_SECONDS}")
            }
        }
    };
    Some(format!(
        "`apt-get {command}` downloads {why}: write `apt-get {APT_RETRY}`"
    ))
}

/// What is wrong with a `pip`'s retries, if it reaches an index.
fn pip_fetches(args: &[String]) -> Option<String> {
    let command = args.iter().find(|word| !word.starts_with('-'))?;
    if !matches!(command.as_str(), "install" | "download") || args.iter().any(|w| w == "--no-index")
    {
        return None;
    }
    let tries = args
        .iter()
        .position(|arg| arg == "--retries")
        .map(|at| args.get(at + 1).map_or("", String::as_str))
        .or_else(|| args.iter().find_map(|arg| arg.strip_prefix("--retries=")));
    let why = match tries.map(str::parse::<u64>) {
        None => "with pip's five retries, 7.5 seconds in all".to_string(),
        Some(Err(_)) => "with a `--retries` that isn't a number".to_string(),
        Some(Ok(tries)) => {
            // In quarter seconds: none before the first retry, then 2^(k-1).
            let quarters: u64 = (1..tries.min(64))
                .map(|i| (1u64 << i).min(PIP_MAX_BACKOFF * 4))
                .sum();
            if quarters >= MIN_WAIT_SECONDS * 4 {
                return None;
            }
            format!(
                "with retries that wait {} seconds in all, under {MIN_WAIT_SECONDS}",
                quarters / 4
            )
        }
    };
    Some(format!(
        "`pip {command}` downloads {why}: write `pip {command} {PIP_RETRY}`"
    ))
}

/// Whether a word is a variable's assignment (`A=b`), not a command.
fn is_assignment(word: &str) -> bool {
    word.split_once('=').is_some_and(|(name, _)| {
        !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    })
}

/// Whether a `curl` or a `wget` downloads: any URL not the runner's own,
/// or no URL written out (one in a variable). A bare word with no
/// arguments is a name, as in `needed+=(curl)`.
fn downloads(args: &[String]) -> bool {
    let urls: Vec<&String> = args.iter().filter(|arg| arg.contains("://")).collect();
    !args.is_empty() && (urls.is_empty() || urls.iter().any(|url| !is_local(url)))
}

/// Whether a URL is the runner's own.
fn is_local(url: &str) -> bool {
    let host = url.split_once("://").map_or(url, |(_, rest)| rest);
    ["localhost", "127.0.0.1", "[::1]"].iter().any(|local| {
        host.strip_prefix(local)
            .is_some_and(|after| after.is_empty() || after.starts_with([':', '/']))
    })
}

/// Whether a `cargo deny` fetches: a `check` without `--offline`.
fn deny_fetches(args: &[String]) -> Option<String> {
    let checks = args.iter().any(|word| word == "check");
    let offline = args
        .iter()
        .any(|word| word == "--offline" || word == "--frozen");
    (checks && !offline).then(|| {
        "`cargo deny … check` fetches the advisory database once, with no retry: fetch \
         with `./.github/actions/cargo-deny`, and check with `cargo deny --offline`"
            .to_string()
    })
}

/// Whether a `curl`'s arguments retry for [`MIN_WAIT_SECONDS`] after any
/// error; the error says what is missing.
fn curl_retry(args: &[String]) -> Result<(), String> {
    let value = |flag: &str| {
        args.iter()
            .position(|arg| arg == flag)
            .map(|at| args.get(at + 1).map_or("", String::as_str))
    };
    let number = |flag: &str| -> Result<Option<u64>, String> {
        value(flag)
            .map(|text| {
                text.parse::<u64>()
                    .map_err(|_| format!("with `{flag} {text}`, not a number"))
            })
            .transpose()
    };
    if !args.iter().any(|arg| arg == "--retry-all-errors") {
        return Err(
            "without `--retry-all-errors` (`--retry` alone doesn't retry a \
                    connection that fails)"
                .to_string(),
        );
    }
    let Some(tries) = number("--retry")? else {
        return Err("without `--retry`".to_string());
    };
    let waits = match number("--retry-delay")? {
        Some(delay) => tries.saturating_mul(delay),
        None => (0..tries.min(64))
            .map(|i| (1u64 << i).min(CURL_MAX_BACKOFF))
            .sum(),
    };
    if waits < MIN_WAIT_SECONDS {
        return Err(format!(
            "with retries that wait {waits} seconds in all, under {MIN_WAIT_SECONDS}"
        ));
    }
    match number("--retry-max-time")? {
        Some(limit) if limit != 0 && limit < MIN_WAIT_SECONDS => Err(format!(
            "with `--retry-max-time {limit}`, under {MIN_WAIT_SECONDS} seconds"
        )),
        _ => Ok(()),
    }
}

/// The commands of a shell script, each its words, as [`check_command`]
/// reads them (the module's doc says how).
fn commands(script: &str) -> Vec<Vec<String>> {
    let mut commands = Vec::new();
    let mut words: Vec<String> = Vec::new();
    let mut word = String::new();
    let mut in_word = false;
    let mut quote: Option<char> = None;
    let mut chars = script.chars().peekable();
    let end_word = |words: &mut Vec<String>, word: &mut String, in_word: &mut bool| {
        if *in_word {
            words.push(std::mem::take(word));
            *in_word = false;
        }
    };
    while let Some(c) = chars.next() {
        if let Some(q) = quote {
            match c {
                _ if c == q => quote = None,
                '\\' if q == '"' => {
                    if let Some(next) = chars.next() {
                        word.push(next);
                    }
                }
                _ => word.push(c),
            }
            continue;
        }
        match c {
            '\'' | '"' => {
                quote = Some(c);
                in_word = true;
            }
            '\\' => match chars.next() {
                Some('\n') | None => {}
                Some(next) => {
                    word.push(next);
                    in_word = true;
                }
            },
            '#' if !in_word => {
                while chars.peek().is_some_and(|&next| next != '\n') {
                    chars.next();
                }
            }
            '\n' | ';' | '|' | '&' | '(' | ')' | '`' => {
                end_word(&mut words, &mut word, &mut in_word);
                if !words.is_empty() {
                    commands.push(std::mem::take(&mut words));
                }
            }
            _ if c.is_whitespace() => end_word(&mut words, &mut word, &mut in_word),
            _ => {
                word.push(c);
                in_word = true;
            }
        }
    }
    end_word(&mut words, &mut word, &mut in_word);
    if !words.is_empty() {
        commands.push(words);
    }
    commands
}

#[cfg(test)]
mod tests {
    use super::*;

    fn errors(step: &str) -> Vec<String> {
        let text = format!(
            "on: push\njobs:\n  build:\n    runs-on: ubuntu-latest\n    steps:\n      {step}\n"
        );
        let yaml: Value = serde_norway::from_str(&text).expect("YAML");
        let jobs = yaml.get("jobs").and_then(Value::as_mapping).expect("jobs");
        check("ci.yml", jobs)
    }

    fn run(script: &str) -> Vec<String> {
        let indented = script.replace('\n', "\n          ");
        errors(&format!(
            "- name: Get\n        run: |\n          {indented}"
        ))
    }

    #[test]
    fn a_curl_that_downloads_without_retries_fails() {
        // #1049's yq download, as ci.yml had it.
        let found = run(
            r#"curl -fsSL -o "$guard/tools/yq" "https://github.com/mikefarah/yq/releases/download/v4/yq""#,
        );
        assert_eq!(
            found,
            [format!(
                "ci.yml: job `build`, step `Get`: `curl` downloads without \
                 `--retry-all-errors` (`--retry` alone doesn't retry a connection that \
                 fails): write `curl {CURL_RETRY}` (ticket 4232)"
            )]
        );
    }

    #[test]
    fn the_retry_form_passes() {
        let script = format!("curl -fsSL {CURL_RETRY} -o out \"$FEED_URL\"");
        assert_eq!(run(&script), Vec::<String>::new());
        let joined = format!("curl -fsSL \\\n  {CURL_RETRY} \\\n  -o out https://example.com/a");
        assert_eq!(run(&joined), Vec::<String>::new());
    }

    #[test]
    fn short_or_refused_only_retries_fail() {
        // The template's engine-changes.yml, before: seconds, not minutes.
        let three = run("curl -fsSL --retry 3 -o \"$feed\" \"$FEED_URL\"");
        assert!(
            three[0].contains("without `--retry-all-errors`"),
            "{three:#?}"
        );
        let refused =
            run("curl --retry 40 --retry-delay 10 --retry-connrefused -o a https://x.org/a");
        assert!(
            refused[0].contains("without `--retry-all-errors`"),
            "{refused:#?}"
        );
        let few = run("curl --retry 8 --retry-all-errors -o a https://x.org/a");
        assert!(few[0].contains("wait 255 seconds"), "{few:#?}");
        let nine = run("curl --retry 9 --retry-all-errors -o a https://x.org/a");
        assert_eq!(nine, Vec::<String>::new());
        let capped = run(&format!(
            "curl {CURL_RETRY} --retry-max-time 60 https://x.org/a"
        ));
        assert!(capped[0].contains("`--retry-max-time 60`"), "{capped:#?}");
        let variable = run("curl --retry \"$N\" --retry-all-errors https://x.org/a");
        assert!(variable[0].contains("not a number"), "{variable:#?}");
    }

    #[test]
    fn a_curl_of_the_runner_itself_or_no_curl_is_no_download() {
        let local = "for i in 1 2 3; do\n  if curl -fsS http://127.0.0.1:7777/healthz; then break; fi\ndone\ncurl -fsS http://localhost/stats";
        assert_eq!(run(local), Vec::<String>::new());
        let mentions = "# curl https://x.org/a\necho curl https://x.org/a\nls curl-x";
        assert_eq!(run(mentions), Vec::<String>::new());
    }

    #[test]
    fn a_curl_after_an_operator_or_inside_a_substitution_is_read() {
        let found = run("set -e; version=$(curl -fsSL https://x.org/v) && echo \"$version\"");
        assert_eq!(found.len(), 1, "{found:#?}");
        let piped = run("echo a | sudo curl -o b https://x.org/a");
        assert_eq!(piped.len(), 1, "{piped:#?}");
        let assigned = run("A=1 curl -o b https://x.org/a");
        assert_eq!(assigned.len(), 1, "{assigned:#?}");
    }

    #[test]
    fn a_wget_that_downloads_fails() {
        let found = run("wget -q https://x.org/a");
        assert!(found[0].contains("`wget` downloads"), "{found:#?}");
    }

    #[test]
    fn cargo_deny_checks_offline_after_the_action_fetches() {
        let action = errors(&format!(
            "- uses: {DENY_ACTION}@0000\n        with:\n          command: check"
        ));
        assert_eq!(action.len(), 1, "{action:#?}");
        assert!(action[0].contains("step `step 1`"), "{action:#?}");
        let online = run("cargo deny --all-features check advisories");
        assert_eq!(online.len(), 1, "{online:#?}");
        let direct = run("cargo-deny check");
        assert_eq!(direct.len(), 1, "{direct:#?}");
        let offline = run("cargo deny --offline --all-features check\ncargo deny fetch db");
        assert_eq!(offline, Vec::<String>::new());
        let other = run("cargo test --workspace -- check");
        assert_eq!(other, Vec::<String>::new());
    }

    #[test]
    fn install_action_fails() {
        let found = errors(&format!(
            "- uses: {INSTALL_ACTION}@b5eb9569 # v2.90.14\n        with:\n          tool: typos"
        ));
        assert_eq!(found.len(), 1, "{found:#?}");
        assert!(
            found[0].contains("`bash scripts/install-tool.sh <tool>@<version>`"),
            "{found:#?}"
        );
    }

    #[test]
    fn an_apt_get_that_downloads_without_retries_fails() {
        // ci.yml's Valgrind step, as it was.
        let found = run(
            "sudo apt-get update || echo \"::warning::apt-get update failed\"\nsudo apt-get install -y --no-install-recommends valgrind",
        );
        assert_eq!(
            found,
            [
                format!(
                    "ci.yml: job `build`, step `Get`: `apt-get update` downloads with apt's \
                     three retries, 7 seconds in all: write `apt-get {APT_RETRY}` (ticket 4235)"
                ),
                format!(
                    "ci.yml: job `build`, step `Get`: `apt-get install` downloads with apt's \
                     three retries, 7 seconds in all: write `apt-get {APT_RETRY}` (ticket 4235)"
                ),
            ]
        );
    }

    #[test]
    fn the_apt_retry_form_passes() {
        let script = format!(
            "sudo apt-get {APT_RETRY} update\nsudo env DEBIAN_FRONTEND=noninteractive apt-get {APT_RETRY} install -y x\nas_root apt-get -oAcquire::Retries=16 install x\n$sudo apt-get --option Acquire::Retries=20 install x"
        );
        assert_eq!(run(&script), Vec::<String>::new());
        let not_downloads = "apt-get install -s x\napt-get --print-uris install x\napt-cache policy x\napt-get clean\necho apt-get install x";
        assert_eq!(run(not_downloads), Vec::<String>::new());
    }

    #[test]
    fn short_or_waitless_apt_retries_fail() {
        let short = run("apt-get -o Acquire::Retries=15 install x");
        assert!(short[0].contains("wait 331 seconds"), "{short:#?}");
        let waitless = run(&format!(
            "apt-get {APT_RETRY} -o Acquire::Retries::Delay=false install x"
        ));
        assert!(
            waitless[0].contains("`Acquire::Retries::Delay` off"),
            "{waitless:#?}"
        );
        let hidden = run("$as_root apt install x");
        assert!(hidden[0].contains("`apt-get install`"), "{hidden:#?}");
        let variable = run("apt-get -o Acquire::Retries=$N install x");
        assert!(variable[0].contains("isn't a number"), "{variable:#?}");
    }

    #[test]
    fn a_pip_install_without_retries_fails() {
        // ci.yml's checker, as it was.
        let found = run(
            "\"$RUNNER_TEMP/web-check/bin/pip\" install --require-hashes -r tools/web-check/requirements.txt",
        );
        assert_eq!(
            found,
            [format!(
                "ci.yml: job `build`, step `Get`: `pip install` downloads with pip's five \
                 retries, 7.5 seconds in all: write `pip install {PIP_RETRY}` (ticket 4235)"
            )]
        );
        let module = run("python3 -m pip install x");
        assert_eq!(module.len(), 1, "{module:#?}");
        let short = run("pip3 install --retries 10 x");
        assert!(short[0].contains("wait 247 seconds"), "{short:#?}");
    }

    #[test]
    fn the_pip_retry_form_passes() {
        let script = format!(
            "\"$v/bin/pip\" install {PIP_RETRY} --require-hashes -r r.txt\npip download --retries=11 x\npip install --no-index ./x\npip list\npython3 -m venv v"
        );
        assert_eq!(run(&script), Vec::<String>::new());
    }

    #[test]
    fn a_playwright_install_runs_under_the_retry_script() {
        let found = run("\"$python\" -m playwright install \"$browser\"");
        assert_eq!(
            found,
            [format!(
                "ci.yml: job `build`, step `Get`: `playwright install` downloads with five \
                 tries and no wait between: run it under `bash {RETRY_SCRIPT}` (ticket 4235)"
            )]
        );
        let bare = run("npx playwright install chromium");
        assert_eq!(bare.len(), 1, "{bare:#?}");
        let script = format!(
            "bash {RETRY_SCRIPT} \"$python\" -m playwright install chromium\nbash \"$(dirname \"$0\")/../../{RETRY_SCRIPT}\" playwright install\n\"$python\" -m playwright install-deps --dry-run chromium\nplaywright install --dry-run"
        );
        assert_eq!(run(&script), Vec::<String>::new());
    }

    #[test]
    fn a_checksum_tools_long_option_fails() {
        // scripts/install-tool.sh's check, as it was: every macOS leg failed.
        let found = run("echo \"$sha256  $archive\" | sha256sum --check --strict");
        assert_eq!(
            found,
            [format!(
                "ci.yml: job `build`, step `Get`: `sha256sum --check` is GNU's alone: a macOS \
                 runner's `sha256sum` takes no long option. Check a download with \
                 `check_sha256 <file> <sha256>` of `{SHA256_SCRIPT}`, or write the short \
                 option (ticket 4243)"
            )]
        );
        for tool in SUM_TOOLS {
            let found = run(&format!("sudo /usr/bin/{tool} --quiet -c sums.txt"));
            assert_eq!(found.len(), 1, "{tool}: {found:#?}");
            assert!(
                found[0].contains(&format!("`{tool} --quiet` is GNU's alone"))
                    && found[0].ends_with("(ticket 4243)"),
                "{found:#?}"
            );
        }
    }

    #[test]
    fn a_checksum_tools_short_options_and_shasum_pass() {
        let script = "echo \"$sha  $file\" | sha256sum -c -\n(cd release && sha256sum -- *) > SHA256SUMS\nsha256sum -- --odd-name\nsha1sum < \"$file\" | cut -d' ' -f1\necho \"$sha  $file\" | shasum -a 256 --check\necho sha256sum --check\nsha256sum shuyi-* > SHA256SUMS";
        assert_eq!(run(script), Vec::<String>::new());
    }

    #[test]
    fn a_checksum_tools_long_option_in_a_sourced_script_fails() {
        let workflow = workflow_running("bash scripts/get.sh");
        let root = tree(
            "sums",
            &[
                (".github/workflows/ci.yml", &workflow),
                (
                    "scripts/get.sh",
                    "source \"$(dirname \"${BASH_SOURCE[0]}\")/sum.sh\"\ncheck a b\n",
                ),
                (
                    "scripts/sum.sh",
                    "check() {\n  echo \"$2  $1\" | sha512sum --check\n}\n",
                ),
            ],
        );
        let runners = vec![(".github/workflows/ci.yml".to_string(), workflow.clone())];
        let found = check_scripts(&root, &runners);
        assert_eq!(found.len(), 1, "{found:#?}");
        assert!(
            found[0].starts_with(
                "scripts/sum.sh, run by scripts/get.sh: `sha512sum --check` is GNU's alone"
            ) && found[0].ends_with("(ticket 4243)"),
            "{found:#?}"
        );
        let _ = fs::remove_dir_all(&root);
    }

    /// The scripts that check a download are read by rule 10, the helper
    /// they source too, and each checks with it.
    #[test]
    fn the_scripts_that_check_a_download_use_the_sha256_script() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .expect("xtask is at <repo>/crates/xtask");
        let mut runners = Vec::new();
        for path in [
            ".github/workflows/ci.yml",
            ".github/actions/setup-zola/action.yml",
        ] {
            let text = fs::read_to_string(root.join(path)).expect("read");
            runners.push((path.to_string(), text));
        }
        let scripts = scripts_run(root, &runners);
        for (script, by) in [
            (SHA256_SCRIPT, "scripts/install-tool.sh"),
            ("scripts/install-tool.sh", ".github/workflows/ci.yml"),
            (
                "scripts/setup-zola.sh",
                ".github/actions/setup-zola/action.yml",
            ),
        ] {
            assert!(
                scripts.iter().any(|s| s.path == script && s.by == by),
                "{script} by {by} not among {scripts:#?}"
            );
        }
        for path in ["scripts/install-tool.sh", "scripts/setup-zola.sh"] {
            let text = fs::read_to_string(root.join(path)).expect("read");
            assert!(
                text.contains("\ncheck_sha256 ") || text.contains("  check_sha256 "),
                "{path}"
            );
        }
    }

    /// A script the `test` job's macOS leg runs is a `macos` path of the
    /// classifier, so a pull request that changes one runs that leg: 4233
    /// changed `scripts/install-tool.sh` with no macOS run, and the break
    /// showed on `main` (ticket 4243).
    #[test]
    fn the_scripts_the_macos_leg_runs_are_macos_paths() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .expect("xtask is at <repo>/crates/xtask");
        let ci = fs::read_to_string(root.join(".github/workflows/ci.yml")).expect("read");
        let yaml: Value = serde_norway::from_str(&ci).expect("YAML");
        let steps = yaml
            .get("jobs")
            .and_then(|jobs| jobs.get("test"))
            .and_then(|test| test.get("steps"))
            .and_then(Value::as_sequence)
            .expect("the test job's steps");
        // A step for one other system (`if: matrix.os == 'ubuntu-latest'`)
        // never runs on macOS.
        let shell: Vec<&str> = steps
            .iter()
            .filter(|step| {
                step.get("if")
                    .and_then(Value::as_str)
                    .is_none_or(|when| !when.contains("matrix.os == '") || when.contains("macos"))
            })
            .filter_map(|step| step.get("run").and_then(Value::as_str))
            .collect();
        let leg = workflow_running(&shell.join("\n"));
        let runners = vec![(".github/workflows/ci.yml".to_string(), leg)];
        let scripts = scripts_run(root, &runners);
        assert!(
            scripts.iter().any(|s| s.path == "scripts/install-tool.sh")
                && scripts.iter().any(|s| s.path == SHA256_SCRIPT),
            "{scripts:#?}"
        );
        let classifier = fs::read_to_string(root.join("scripts/ci-changes.sh")).expect("read");
        let rule = classifier
            .lines()
            .find(|line| line.trim_end().ends_with("macos=true ;;"))
            .and_then(|line| line.trim().split_once(')'))
            .map(|(paths, _)| paths)
            .expect("the classifier's macos rule");
        let paths: Vec<&str> = rule.split('|').collect();
        for script in scripts {
            assert!(
                paths.contains(&script.path.as_str()),
                "{} runs on the macOS leg (by {}) and isn't a `macos` path of \
                 scripts/ci-changes.sh",
                script.path,
                script.by
            );
        }
    }

    #[test]
    fn the_retry_script_waits_six_minutes() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .expect("xtask is at <repo>/crates/xtask");
        assert_eq!(check_retry_script(root), Vec::<String>::new());
        let short = tree(
            "retry",
            &[(
                RETRY_SCRIPT,
                "waits=(15 30 60)\nuntil \"$@\"; do sleep 1; done\n",
            )],
        );
        assert_eq!(
            check_retry_script(&short),
            [format!(
                "{RETRY_SCRIPT}: its waits add up to 105 seconds, under {MIN_WAIT_SECONDS} \
                 (ticket 4235)"
            )]
        );
        fs::write(
            short.join(RETRY_SCRIPT),
            "until \"$@\"; do sleep 600; done\n",
        )
        .expect("write");
        assert!(check_retry_script(&short)[0].contains("no `waits=(…)` line"));
        let _ = fs::remove_dir_all(&short);
    }

    /// `setup-linux.sh` also runs in `SteamRT`'s sniper, whose apt 2.2 retries
    /// without waiting: its own loop outlasts the blip there.
    #[test]
    fn setup_linuxs_apt_loop_waits_six_minutes() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .expect("xtask is at <repo>/crates/xtask");
        for path in [
            "scripts/setup-linux.sh",
            "templates/shuyi-default/base/scripts/setup-linux.sh",
        ] {
            let text = fs::read_to_string(root.join(path)).expect("read");
            let list = text
                .split_once("waits=(")
                .and_then(|(_, rest)| rest.split_once(')'))
                .map(|(list, _)| list)
                .expect("a waits=(…) list");
            let sum: u64 = list
                .split_whitespace()
                .map(|wait| wait.parse::<u64>().expect("seconds"))
                .sum();
            assert!(sum >= MIN_WAIT_SECONDS, "{path}: {sum} seconds");
        }
    }

    /// A folder of `files` (path, text) under the system's temporary
    /// folder, made afresh.
    fn tree(name: &str, files: &[(&str, &str)]) -> std::path::PathBuf {
        let root =
            std::env::temp_dir().join(format!("xtask-downloads-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        for (path, text) in files {
            let path = root.join(path);
            fs::create_dir_all(path.parent().expect("a folder")).expect("folder");
            fs::write(path, text).expect("write");
        }
        root
    }

    fn workflow_running(shell: &str) -> String {
        let indented = shell.replace('\n', "\n          ");
        format!(
            "on: push\njobs:\n  build:\n    runs-on: ubuntu-latest\n    steps:\n      - run: |\n          {indented}\n"
        )
    }

    #[test]
    fn a_script_a_workflow_runs_is_read_with_the_scripts_it_runs() {
        let workflow = workflow_running(
            "bash scripts/a.sh\nsh -e ./scripts/b.sh x\nsource \"$GITHUB_WORKSPACE/scripts/c.sh\"\nbash \"$guard/step.sh\"\nbash scripts/gone.sh",
        );
        let root = tree(
            "follow",
            &[
                (".github/workflows/ci.yml", &workflow),
                (
                    "scripts/a.sh",
                    "set -e\ncurl -fsSL -o z.tgz https://x.org/z.tgz\n",
                ),
                ("scripts/b.sh", "bash scripts/d.sh\nneeded+=(curl)\n"),
                ("scripts/c.sh", "curl -fsS http://localhost:8080/ping\n"),
                (
                    "scripts/d.sh",
                    "wget -q https://x.org/a\nas_root apt-get install -y x\n",
                ),
            ],
        );
        let runners = vec![(".github/workflows/ci.yml".to_string(), workflow.clone())];
        let paths: Vec<String> = scripts_run(&root, &runners)
            .into_iter()
            .map(|script| format!("{} by {}", script.path, script.by))
            .collect();
        assert_eq!(
            paths,
            [
                "scripts/a.sh by .github/workflows/ci.yml",
                "scripts/b.sh by .github/workflows/ci.yml",
                "scripts/c.sh by .github/workflows/ci.yml",
                "scripts/d.sh by scripts/b.sh",
            ]
        );
        let found = check_scripts(&root, &runners);
        assert_eq!(found.len(), 3, "{found:#?}");
        assert!(
            found[0].starts_with(
                "scripts/a.sh, run by .github/workflows/ci.yml: `curl` downloads without \
                 `--retry-all-errors`"
            ),
            "{found:#?}"
        );
        assert!(found[0].ends_with("(ticket 4233)"), "{found:#?}");
        assert!(
            found[1].starts_with("scripts/d.sh, run by scripts/b.sh: `wget` downloads"),
            "{found:#?}"
        );
        assert!(
            found[2].starts_with("scripts/d.sh, run by scripts/b.sh: `apt-get install` downloads")
                && found[2].ends_with("(ticket 4235)"),
            "{found:#?}"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_script_is_found_against_the_folder_that_holds_its_github() {
        let workflow = workflow_running("bash scripts/setup.sh");
        let fixed = format!("curl -fsSL {CURL_RETRY} -o a https://x.org/a\n");
        let root = tree(
            "base",
            &[
                ("t/base/.github/workflows/ci.yml", &workflow),
                ("t/base/scripts/setup.sh", "curl -o a https://x.org/a\n"),
                ("scripts/setup.sh", &fixed),
            ],
        );
        let runners = vec![(
            "t/base/.github/workflows/ci.yml".to_string(),
            workflow.clone(),
        )];
        let found = check_scripts(&root, &runners);
        assert_eq!(found.len(), 1, "{found:#?}");
        assert!(
            found[0].starts_with("t/base/scripts/setup.sh, run by"),
            "{found:#?}"
        );
        fs::write(root.join("t/base/scripts/setup.sh"), &fixed).expect("write");
        assert_eq!(check_scripts(&root, &runners), Vec::<String>::new());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn the_scripts_ci_downloads_with_are_read() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .expect("xtask is at <repo>/crates/xtask");
        let mut runners = Vec::new();
        for path in [
            ".github/workflows/ci.yml",
            ".github/workflows/pages.yml",
            ".github/actions/setup-zola/action.yml",
            "templates/shuyi-default/base/.github/workflows/ci.yml",
        ] {
            let text = fs::read_to_string(root.join(path)).expect("read");
            runners.push((path.to_string(), text));
        }
        let paths: Vec<String> = scripts_run(root, &runners)
            .into_iter()
            .map(|script| script.path)
            .collect();
        for downloading in [
            "scripts/install-tool.sh",
            "scripts/setup-linux.sh",
            "scripts/setup-zola.sh",
            "site/fetch-changes.sh",
            "templates/shuyi-default/base/scripts/setup-linux.sh",
            "tools/export-check/ci.sh",
            "tools/export-check/identity.sh",
            "tools/export-check/recipient.sh",
            "tools/web-check/install-browser.sh",
        ] {
            assert!(
                paths.iter().any(|path| path == downloading),
                "{downloading} not among {paths:#?}"
            );
        }
    }

    #[test]
    fn a_script_a_reusable_workflow_runs_from_its_input_is_read() {
        let caller = "on: push\njobs:\n  a:\n    uses: ./.github/workflows/reuse.yml\n    with:\n      check: tools/c.sh\n      dir: x.sh\n";
        let reuse = "on:\n  workflow_call:\n    inputs:\n      check:\n        type: string\n      dir:\n        type: string\njobs:\n  b:\n    runs-on: ubuntu-latest\n    steps:\n      - env:\n          CHECK: ${{ inputs.check }}\n          DIR: ${{inputs.dir}}\n        run: bash \"$CHECK\" \"$DIR\"\n";
        let root = tree(
            "input",
            &[
                (".github/workflows/ci.yml", caller),
                (".github/workflows/reuse.yml", reuse),
                ("tools/c.sh", "curl -o a https://x.org/a\n"),
                ("x.sh", "curl -o a https://x.org/a\n"),
            ],
        );
        let runners = vec![
            (".github/workflows/ci.yml".to_string(), caller.to_string()),
            (".github/workflows/reuse.yml".to_string(), reuse.to_string()),
        ];
        let found = check_scripts(&root, &runners);
        assert_eq!(found.len(), 1, "{found:#?}");
        assert!(
            found[0].starts_with(
                "tools/c.sh, run by .github/workflows/ci.yml (input `check` of \
                 .github/workflows/reuse.yml): `curl` downloads"
            ),
            "{found:#?}"
        );
        let fixed = format!("curl -fsSL {CURL_RETRY} -o a https://x.org/a\n");
        fs::write(root.join("tools/c.sh"), fixed).expect("write");
        assert_eq!(check_scripts(&root, &runners), Vec::<String>::new());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_script_under_a_scripts_own_folder_is_read() {
        let workflow = workflow_running("bash tools/t/ci.sh");
        let root = tree(
            "here",
            &[
                (".github/workflows/ci.yml", &workflow),
                (
                    "tools/t/ci.sh",
                    "here=$(cd \"$(dirname \"$0\")\" && pwd)\nbash \"$here/a.sh\"\n\
                     bash \"$(dirname \"$0\")/b.sh\"\nbash \"$other/c.sh\"\n",
                ),
                ("tools/t/a.sh", "apt-get install -y x\n"),
                (
                    "tools/t/b.sh",
                    "dir=\"$(dirname \"${BASH_SOURCE[0]}\")\"\nbash \"${dir}/d.sh\"\n",
                ),
                ("tools/t/c.sh", "apt-get install -y x\n"),
                ("tools/t/d.sh", "pip install x\n"),
            ],
        );
        let runners = vec![(".github/workflows/ci.yml".to_string(), workflow.clone())];
        let paths: Vec<String> = scripts_run(&root, &runners)
            .into_iter()
            .map(|script| format!("{} by {}", script.path, script.by))
            .collect();
        assert_eq!(
            paths,
            [
                "tools/t/ci.sh by .github/workflows/ci.yml",
                "tools/t/a.sh by tools/t/ci.sh",
                "tools/t/b.sh by tools/t/ci.sh",
                "tools/t/d.sh by tools/t/b.sh",
            ]
        );
        let found = check_scripts(&root, &runners);
        assert_eq!(found.len(), 2, "{found:#?}");
        assert!(
            found[0].starts_with("tools/t/a.sh, run by tools/t/ci.sh: `apt-get install`"),
            "{found:#?}"
        );
        assert!(
            found[1].starts_with("tools/t/d.sh, run by tools/t/b.sh: `pip install`"),
            "{found:#?}"
        );
        fs::write(
            root.join("tools/t/a.sh"),
            format!("apt-get {APT_RETRY} install -y x\n"),
        )
        .expect("write");
        fs::write(
            root.join("tools/t/d.sh"),
            format!("pip install {PIP_RETRY} x\n"),
        )
        .expect("write");
        assert_eq!(check_scripts(&root, &runners), Vec::<String>::new());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_composite_actions_steps_are_read() {
        let text = "runs:\n  using: composite\n  steps:\n    - name: Get\n      shell: bash\n      run: curl -o a https://x.org/a\n";
        let found = check_action(".github/actions/x/action.yml", text);
        assert_eq!(found.len(), 1, "{found:#?}");
        assert!(found[0].starts_with(".github/actions/x/action.yml: the action, step `Get`"));
        assert_eq!(
            check_action("a.yml", "runs:\n  using: node24\n"),
            Vec::<String>::new()
        );
    }
}
