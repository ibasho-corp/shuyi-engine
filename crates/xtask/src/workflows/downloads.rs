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
//!
//! It reads the scripts a `run:` runs by path the same way (ticket 4233,
//! [`check_scripts`]): `bash scripts/x.sh`, `sh`, `source` or `.` before
//! the path, or the path as the command, relative or under
//! `$GITHUB_WORKSPACE`, resolved against the folder that holds the
//! workflow's `.github`, and the scripts those scripts run in turn. A path
//! in any other variable, a script that isn't there (a template stage's
//! workflow runs the base's), or one of [`NOT_CIS`], isn't read.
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

/// Words that may stand before a command's own word.
const PREFIXES: [&str; 13] = [
    "if", "then", "else", "elif", "do", "while", "until", "!", "sudo", "time", "exec", "env",
    "command",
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
                    errors.push(format!("{at}: {why} (ticket 4232)"));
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
                errors.push(format!(
                    "{}, run by {}: {why} (ticket 4233)",
                    script.path, script.by
                ));
            }
        }
    }
    errors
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
    let mut found: Vec<Script> = Vec::new();
    let mut seen = HashSet::new();
    // (the folder that holds `.github`, who runs it, the shell it runs)
    let mut queue: Vec<(String, String, String)> = runners
        .iter()
        .map(|(display, text)| {
            let base = display
                .find(".github/")
                .map_or("", |at| &display[..at])
                .to_string();
            (base, display.clone(), runs_of(text).join("\n"))
        })
        .collect();
    let mut next = 0;
    while let Some((base, by, shell)) = queue.get(next).cloned() {
        next += 1;
        for command in commands(&shell) {
            let Some(relative) = script_path(&command) else {
                continue;
            };
            let path = format!("{base}{relative}");
            if !seen.insert(path.clone()) {
                continue;
            }
            let Ok(text) = fs::read_to_string(root.join(&path)) else {
                continue;
            };
            queue.push((base.clone(), path.clone(), text));
            found.push(Script {
                path,
                by: by.clone(),
            });
        }
    }
    found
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

/// The script one command runs by path, relative to the folder that holds
/// `.github`, if any.
fn script_path(words: &[String]) -> Option<String> {
    let start = words
        .iter()
        .position(|word| !PREFIXES.contains(&word.as_str()) && !is_assignment(word))?;
    let program = words[start].as_str();
    let path = if matches!(program, "bash" | "sh" | "source" | ".") {
        words[start + 1..]
            .iter()
            .find(|word| !word.starts_with('-'))?
            .as_str()
    } else {
        program
    };
    let path = ["$GITHUB_WORKSPACE/", "${GITHUB_WORKSPACE}/"]
        .iter()
        .find_map(|workspace| path.strip_prefix(workspace))
        .unwrap_or(path);
    let path = path.strip_prefix("./").unwrap_or(path);
    let plain = !path.contains('$') && !path.starts_with('/') && !path.contains("..");
    let shell = Path::new(path)
        .extension()
        .is_some_and(|extension| extension == "sh");
    (plain && shell).then(|| path.to_string())
}

/// What is wrong with one command, if anything.
fn check_command(words: &[String]) -> Option<String> {
    let start = words
        .iter()
        .position(|word| !PREFIXES.contains(&word.as_str()) && !is_assignment(word))?;
    let program = words[start].rsplit(['/', '\\']).next().unwrap_or_default();
    let args = &words[start + 1..];
    match program {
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
                ("scripts/d.sh", "wget -q https://x.org/a\n"),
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
        assert_eq!(found.len(), 2, "{found:#?}");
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
        ] {
            assert!(
                paths.iter().any(|path| path == downloading),
                "{downloading} not among {paths:#?}"
            );
        }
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
