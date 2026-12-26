//! Rule 7 of `check-workflows` (ticket 4226): a workflow that runs `cargo`
//! or `rustup` sets their download retries at its top `env:`, so a job
//! outlasts a runner that loses its network for a few minutes.
//!
//! A workflow runs them when a step's `run:` has `cargo` or `rustup` as a
//! command word (a shell comment's line aside), or a step `uses:` an action
//! whose repository's name has `cargo` or `rustup` as a `-`-separated word
//! (`EmbarkStudios/cargo-deny-action`). A job that calls a reusable
//! workflow is no step: the called file is checked on its own, as its
//! caller's `env:` doesn't reach it.
//!
//! Both variables are set at the top `env:`, each to a whole number at
//! least its floor:
//!
//! - [`CARGO_NET_RETRY`]: cargo 0.101.0 (Rust 1.100.0,
//!   `src/util/network/retry.rs`) sleeps 0.5 to 1.5 seconds before its
//!   first retry, 3.5 before its second, 6.5 before its third and 10 before
//!   each later one. Forty retries wait at least 380 seconds when every
//!   try fails at once (a name that doesn't resolve), past the six minutes
//!   run 49198236046 lost. Its default is 3: about 11 seconds.
//! - [`RUSTUP_MAX_RETRIES`]: rustup 1.29.1 (`src/dist/manifestation.rs`)
//!   retries a component's download, with no wait between tries, when it
//!   breaks off. It doesn't cover the channel's manifest and its `.sha256`,
//!   which rustup fetches once (run 49488286388); ticket 4231 retries the
//!   toolchain's install for that.

use serde_norway::{Mapping, Value};

use super::text_of;

/// cargo's retries of a download (`net.retry`), at least.
pub const CARGO_NET_RETRY: u32 = 40;

/// rustup's retries of a component's download, at least.
pub const RUSTUP_MAX_RETRIES: u32 = 10;

/// The variables and their floors.
const RETRIES: [(&str, u32); 2] = [
    ("CARGO_NET_RETRY", CARGO_NET_RETRY),
    ("RUSTUP_MAX_RETRIES", RUSTUP_MAX_RETRIES),
];

/// The commands whose downloads the variables retry.
const COMMANDS: [&str; 2] = ["cargo", "rustup"];

/// Rule 7 over a workflow (`yaml`), `display` its path.
pub fn check(display: &str, yaml: &Value, jobs: &Mapping) -> Vec<String> {
    let Some(at) = first_use(jobs) else {
        return Vec::new();
    };
    let env = yaml.get("env").and_then(Value::as_mapping);
    let mut errors = Vec::new();
    for (name, floor) in RETRIES {
        let value = env.and_then(|env| env.get(name)).and_then(text_of);
        let why = match value.as_deref().map(str::trim).map(str::parse::<u32>) {
            None => "doesn't set it".to_string(),
            Some(Ok(n)) if n >= floor => continue,
            Some(Ok(n)) => format!("sets it to {n}"),
            Some(Err(_)) => format!("sets it to `{}`, not a number", value.unwrap_or_default()),
        };
        errors.push(format!(
            "{display}: {at} runs cargo or rustup, and the top `env:` {why}: \
             set `{name}: {floor}` or more (ticket 4226)"
        ));
    }
    errors
}

/// The first step that runs cargo or rustup, as the job and the step a failure names.
fn first_use(jobs: &Mapping) -> Option<String> {
    for (job_id, job) in jobs {
        let job_id = text_of(job_id).unwrap_or_default();
        let Some(steps) = job.get("steps").and_then(Value::as_sequence) else {
            continue;
        };
        for (index, step) in steps.iter().enumerate() {
            let runs = step
                .get("run")
                .and_then(Value::as_str)
                .is_some_and(runs_a_command);
            let uses = step
                .get("uses")
                .and_then(Value::as_str)
                .is_some_and(is_a_tool_action);
            if runs || uses {
                let name = step
                    .get("name")
                    .and_then(text_of)
                    .unwrap_or_else(|| format!("step {}", index + 1));
                return Some(format!("job `{job_id}`, step `{name}`,"));
            }
        }
    }
    None
}

/// Whether a `run:` script has `cargo` or `rustup` as a command word,
/// its comment lines aside. A word is split at spaces and the shell's
/// operators and quotes, and read by its last path component
/// (`~/.cargo/bin/cargo`).
pub(super) fn runs_a_command(script: &str) -> bool {
    script
        .lines()
        .flat_map(command_words)
        .any(|word| COMMANDS.contains(&word.as_str()))
}

/// A script line's words, read by their last path component: none on a
/// comment's line. Quoted text is left out but a `$(…)` inside double
/// quotes (`echo "run cargo"` runs no cargo, `v="$(rustup show)"` runs
/// rustup), and a word is split at spaces and the shell's operators.
pub(super) fn command_words(line: &str) -> Vec<String> {
    if line.trim_start().starts_with('#') {
        return Vec::new();
    }
    unquoted(line)
        .split(|c: char| c.is_whitespace() || ";&|()`${}<>=".contains(c))
        .filter(|word| !word.is_empty())
        .map(|word| word.rsplit(['/', '\\']).next().unwrap_or(word).to_string())
        .collect()
}

/// `line` with its quoted text blanked, but the `$(…)` inside double
/// quotes, and a backslash's escaped character dropped.
fn unquoted(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars().peekable();
    // Inside single quotes, inside double quotes, and how deep in `$(`
    // inside double quotes.
    let (mut single, mut double, mut depth) = (false, false, 0_usize);
    while let Some(c) = chars.next() {
        if single {
            single = c != '\'';
            out.push(' ');
            continue;
        }
        let kept = !double || depth > 0;
        match c {
            '\\' => {
                chars.next();
                out.push(' ');
            }
            '\'' if kept => {
                single = true;
                out.push(' ');
            }
            '"' if depth == 0 => {
                double = !double;
                out.push(' ');
            }
            '$' if double && chars.peek() == Some(&'(') => {
                chars.next();
                depth += 1;
                out.push_str(" (");
            }
            '(' if depth > 0 => {
                depth += 1;
                out.push(c);
            }
            ')' if depth > 0 => {
                depth -= 1;
                out.push(c);
            }
            _ if kept => out.push(c),
            _ => out.push(' '),
        }
    }
    out
}

/// Whether a `uses:` names an action whose repository's name has `cargo` or
/// `rustup` as a `-`-separated word.
fn is_a_tool_action(uses: &str) -> bool {
    let action = uses.split('@').next().unwrap_or(uses);
    action
        .split('/')
        .nth(1)
        .is_some_and(|repository| repository.split('-').any(|word| COMMANDS.contains(&word)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn errors(text: &str) -> Vec<String> {
        let yaml: Value = serde_norway::from_str(text).expect("YAML");
        let jobs = yaml.get("jobs").and_then(Value::as_mapping).expect("jobs");
        check("ci.yml", &yaml, jobs)
    }

    fn workflow(env: &str, step: &str) -> String {
        format!(
            "on: push\n{env}jobs:\n  build:\n    runs-on: ubuntu-latest\n    steps:\n      \
             - uses: actions/checkout@0000\n      {step}\n"
        )
    }

    const BOTH: &str = "env:\n  CARGO_NET_RETRY: 40\n  RUSTUP_MAX_RETRIES: 10\n";

    #[test]
    fn a_workflow_that_runs_cargo_with_neither_set_fails_naming_both() {
        let found = errors(&workflow("", "- name: Test\n        run: cargo test"));
        assert_eq!(
            found,
            [
                "ci.yml: job `build`, step `Test`, runs cargo or rustup, and the top `env:` \
                 doesn't set it: set `CARGO_NET_RETRY: 40` or more (ticket 4226)",
                "ci.yml: job `build`, step `Test`, runs cargo or rustup, and the top `env:` \
                 doesn't set it: set `RUSTUP_MAX_RETRIES: 10` or more (ticket 4226)",
            ]
        );
    }

    #[test]
    fn a_workflow_with_both_set_passes() {
        assert_eq!(
            errors(&workflow(BOTH, "- run: cargo test")),
            Vec::<String>::new()
        );
        let more = "env:\n  CARGO_NET_RETRY: '60'\n  RUSTUP_MAX_RETRIES: 12\n";
        assert_eq!(
            errors(&workflow(more, "- run: rustup show")),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_value_below_its_floor_or_not_a_number_fails() {
        let env = "env:\n  CARGO_NET_RETRY: 3\n  RUSTUP_MAX_RETRIES: ${{ vars.R }}\n";
        let found = errors(&workflow(env, "- run: rustup show"));
        assert_eq!(found.len(), 2, "{found:#?}");
        assert!(found[0].contains("sets it to 3"), "{found:#?}");
        assert!(found[1].contains("not a number"), "{found:#?}");
    }

    #[test]
    fn a_job_level_env_is_not_the_top_one() {
        let text = "on: push\njobs:\n  build:\n    runs-on: ubuntu-latest\n    env:\n      \
                    CARGO_NET_RETRY: 40\n      RUSTUP_MAX_RETRIES: 10\n    steps:\n      \
                    - run: cargo build\n";
        assert_eq!(errors(text).len(), 2);
    }

    #[test]
    fn a_workflow_that_runs_neither_needs_neither() {
        assert_eq!(
            errors(&workflow("", "- run: npm test")),
            Vec::<String>::new()
        );
        let comment = "- run: |\n          # cargo test runs elsewhere\n          echo Cargo.toml";
        assert_eq!(errors(&workflow("", comment)), Vec::<String>::new());
        let cache = "- uses: Swatinem/rust-cache@0000";
        assert_eq!(errors(&workflow("", cache)), Vec::<String>::new());
    }

    #[test]
    fn command_words_are_found_after_operators_and_paths() {
        assert!(runs_a_command("set -e; cargo xtask gates"));
        assert!(runs_a_command("version=$(rustup show active-toolchain)"));
        assert!(runs_a_command("~/.cargo/bin/cargo build"));
        assert!(runs_a_command("if true; then\n  cargo test\nfi"));
        assert!(!runs_a_command("ls ~/.cargo/registry"));
        assert!(!runs_a_command("cargo-deny check"));
        assert!(!runs_a_command("  # cargo test"));
        assert!(!runs_a_command(
            "echo \"::error::run `cargo generate-lockfile`\""
        ));
        assert!(!runs_a_command("grep -q 'rust, cargo, rustup' listed.txt"));
        assert!(runs_a_command("version=\"$(rustup --version)\""));
        assert!(runs_a_command("echo \"it's\" && cargo test"));
    }

    #[test]
    fn a_cargo_or_rustup_action_runs_them() {
        assert!(is_a_tool_action("EmbarkStudios/cargo-deny-action@0000"));
        assert!(is_a_tool_action("someone/setup-rustup@v1"));
        assert!(!is_a_tool_action("Swatinem/rust-cache@0000"));
        assert!(!is_a_tool_action("./.github/actions/private-files"));
        assert!(!is_a_tool_action("actions/checkout@0000"));
    }
}
