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
//!
//! A command is read as the shell would split it, roughly: quotes kept
//! together, `\` joining lines, a comment dropped, and a command ending at
//! a newline, `;`, `|`, `&`, a parenthesis or a backtick.

use serde_norway::{Mapping, Value};

use super::text_of;

/// The retries every downloading `curl` carries: 40 tries 10 seconds
/// apart wait 400 seconds, after any error.
pub const CURL_RETRY: &str = "--retry 40 --retry-delay 10 --retry-all-errors";

/// The least time a download's retries wait in all: six minutes.
pub const MIN_WAIT_SECONDS: u64 = 360;

/// The action whose fetch of the advisory database isn't retried.
pub const DENY_ACTION: &str = "EmbarkStudios/cargo-deny-action";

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
        if let Some(uses) = step.get("uses").and_then(Value::as_str)
            && uses
                .split('@')
                .next()
                .is_some_and(|action| action.trim() == DENY_ACTION)
        {
            errors.push(format!(
                "{at}: `{DENY_ACTION}` fetches the advisory database once, with no \
                 retry: use `./.github/actions/cargo-deny`, then `cargo deny --offline \
                 … check` (ticket 4232)"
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
/// or no URL written out (one in a variable).
fn downloads(args: &[String]) -> bool {
    let urls: Vec<&String> = args.iter().filter(|arg| arg.contains("://")).collect();
    urls.is_empty() || urls.iter().any(|url| !is_local(url))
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
