//! Rule 9 of `check-workflows` (ticket 4231): each job installs the pinned
//! Rust through `scripts/install-rust.sh`, which tries again through a
//! runner's network blip, before it runs cargo or rustup, and every other
//! rustup download goes through it too.
//!
//! rustup 1.29.1 fetches the channel's manifest and its `.sha256` once
//! (`src/dist/download.rs`), and retries a component's download with no
//! wait between tries (`src/dist/manifestation.rs`): no environment
//! variable makes it ride out a blip (run 49488286388), so the script
//! retries the whole command, waiting longer each time.
//!
//! A job fails when its first step that runs cargo or rustup comes before a
//! step that installs. A step runs them when its `run:` does (as rule 7,
//! `retries.rs`, finds them), or when it `uses:` an action of this
//! repository's whose folder's name has `cargo` or `rustup` as a
//! `-`-separated word (`./.github/actions/cargo-deny`): such an action runs
//! on the runner, and its cargo reaches rustup. A step installs when its
//! `run:` calls `install-rust.sh` with no argument (the pinned Rust) or
//! with `toolchain install` (the job's own, as the minimum Rust's job
//! does), or `setup-linux.sh`, which installs the pinned Rust through it.
//! A step's lines are read in order, so a step that installs, then runs
//! cargo, passes. A step's `if:` isn't read: the
//! steps are taken in the order they are written. Another repository's
//! action isn't read: `EmbarkStudios/cargo-deny-action` is a Docker action
//! with its own Rust in its image, which no install on the runner reaches.
//!
//! A step fails, anywhere, whose `run:` calls `rustup` with a command that
//! downloads ([`DOWNLOADS`]) rather than `install-rust.sh` with it.

use serde_norway::{Mapping, Value};

use super::retries::{command_words, runs_a_command};
use super::text_of;

/// The script that installs with retries.
const INSTALL: &str = "install-rust.sh";

/// The script that sets up Linux, and installs the pinned Rust through
/// [`INSTALL`].
const SETUP_LINUX: &str = "setup-linux.sh";

/// rustup's commands that download: a toolchain, a target or a component.
const DOWNLOADS: [&str; 8] = [
    "install",
    "update",
    "toolchain install",
    "toolchain add",
    "toolchain update",
    "target add",
    "target install",
    "component add",
];

/// What a step does first, of the two this rule reads.
#[derive(Debug, PartialEq, Eq)]
enum First {
    /// It installs the pinned Rust with retries.
    Installs,
    /// It runs cargo or rustup.
    Runs,
}

/// Rule 9 over a workflow's jobs, `display` its path.
pub fn check(display: &str, jobs: &Mapping) -> Vec<String> {
    let mut errors = Vec::new();
    for (job_id, job) in jobs {
        let job_id = text_of(job_id).unwrap_or_default();
        let Some(steps) = job.get("steps").and_then(Value::as_sequence) else {
            continue;
        };
        let mut installed = false;
        for (index, step) in steps.iter().enumerate() {
            let name = step
                .get("name")
                .and_then(text_of)
                .unwrap_or_else(|| format!("step {}", index + 1));
            let run = step.get("run").and_then(Value::as_str).unwrap_or_default();
            for download in run.lines().filter_map(bare_download) {
                errors.push(format!(
                    "{display}: job `{job_id}`, step `{name}`, runs `rustup {download}`, \
                     which fetches once and retries with no wait: run it as \
                     `bash scripts/{INSTALL} {download} …` (ticket 4231)"
                ));
            }
            if installed {
                continue;
            }
            let local_tool = step
                .get("uses")
                .and_then(Value::as_str)
                .is_some_and(is_a_local_tool_action);
            let first = if local_tool {
                Some(First::Runs)
            } else {
                first_of(run)
            };
            match first {
                Some(First::Installs) => installed = true,
                Some(First::Runs) => {
                    installed = true;
                    errors.push(format!(
                        "{display}: job `{job_id}`, step `{name}`, runs cargo or rustup \
                         before the job installs the pinned Rust: run \
                         `bash scripts/{INSTALL}` first, which tries again through a \
                         network blip (ticket 4231)"
                    ));
                }
                None => {}
            }
        }
    }
    errors
}

/// Whether a `uses:` names an action of this repository (`./…`) whose
/// folder's name has `cargo` or `rustup` as a `-`-separated word.
fn is_a_local_tool_action(uses: &str) -> bool {
    uses.strip_prefix("./").is_some_and(|path| {
        path.trim_end_matches('/')
            .rsplit('/')
            .next()
            .is_some_and(|folder| {
                folder
                    .split('-')
                    .any(|word| ["cargo", "rustup"].contains(&word))
            })
    })
}

/// What a `run:` script does first: installs, runs cargo or rustup, or
/// neither.
fn first_of(script: &str) -> Option<First> {
    for line in script.lines() {
        if installs(line) {
            return Some(First::Installs);
        }
        if runs_a_command(line) {
            return Some(First::Runs);
        }
    }
    None
}

/// Whether a line calls [`SETUP_LINUX`], or [`INSTALL`] with no argument
/// (what follows it on the line is an operator, a redirection or a
/// comment) or with `toolchain install`.
fn installs(line: &str) -> bool {
    if line.trim_start().starts_with('#') {
        return false;
    }
    let tokens: Vec<&str> = line.split_whitespace().collect();
    tokens.iter().enumerate().any(|(at, token)| {
        let word = token.trim_matches(['"', '\'']);
        let word = word.rsplit(['/', '\\']).next().unwrap_or(word);
        if word == SETUP_LINUX {
            return true;
        }
        let next = tokens.get(at + 1);
        word == INSTALL
            && (next.is_none_or(|next| next.starts_with([';', '&', '|', ')', '>', '#']))
                || tokens.get(at + 1..at + 3) == Some(&["toolchain", "install"][..]))
    })
}

/// The download a line runs with `rustup` itself, if it does: `rustup`'s
/// next words, past its flags and a `+toolchain`, start with one of
/// [`DOWNLOADS`].
fn bare_download(line: &str) -> Option<&'static str> {
    let words = command_words(line);
    words.iter().enumerate().find_map(|(at, word)| {
        if word != "rustup" {
            return None;
        }
        let rest: Vec<&str> = words[at + 1..]
            .iter()
            .map(String::as_str)
            .skip_while(|w| w.starts_with('-') || w.starts_with('+'))
            .take(2)
            .collect();
        DOWNLOADS.into_iter().find(|download| {
            let parts: Vec<&str> = download.split(' ').collect();
            rest.len() >= parts.len() && rest[..parts.len()] == parts[..]
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn errors(steps: &str) -> Vec<String> {
        let text = format!(
            "on: push\njobs:\n  build:\n    runs-on: ubuntu-latest\n    steps:\n      \
             - uses: actions/checkout@0000\n{steps}"
        );
        let yaml: Value = serde_norway::from_str(&text).expect("YAML");
        let jobs = yaml.get("jobs").and_then(Value::as_mapping).expect("jobs");
        check("ci.yml", jobs)
    }

    #[test]
    fn a_job_that_runs_cargo_build_first_fails() {
        let found = errors("      - name: Build\n        run: cargo build\n");
        assert_eq!(
            found,
            [
                "ci.yml: job `build`, step `Build`, runs cargo or rustup before the job \
              installs the pinned Rust: run `bash scripts/install-rust.sh` first, which \
              tries again through a network blip (ticket 4231)"
            ]
        );
        let show = errors("      - run: rustup show\n      - run: bash scripts/install-rust.sh\n");
        assert_eq!(show.len(), 1, "{show:#?}");
        assert!(show[0].contains("step `step 2`"), "{show:#?}");
    }

    #[test]
    fn a_job_that_runs_the_install_first_passes() {
        let steps = "      - run: bash scripts/install-rust.sh\n      - run: cargo build\n      \
                     - uses: EmbarkStudios/cargo-deny-action@0000\n";
        assert_eq!(errors(steps), Vec::<String>::new());
        let one = "      - run: |\n          bash scripts/install-rust.sh && echo done\n          \
                   cargo test\n";
        assert_eq!(errors(one), Vec::<String>::new());
        let setup = "      - run: bash scripts/setup-linux.sh --web\n      - run: cargo test\n";
        assert_eq!(errors(setup), Vec::<String>::new());
    }

    #[test]
    fn an_install_of_another_download_first_is_no_install_of_the_pin() {
        let found = errors(
            "      - run: bash scripts/install-rust.sh target add wasm32-wasip1\n      \
             - run: cargo build\n",
        );
        assert_eq!(found.len(), 1, "{found:#?}");
        assert!(found[0].contains("step `step 3`"), "{found:#?}");
    }

    #[test]
    fn a_local_cargo_action_first_fails() {
        let found = errors("      - uses: ./.github/actions/cargo-deny\n");
        assert_eq!(found.len(), 1, "{found:#?}");
        let after = "      - run: bash scripts/install-rust.sh\n      \
                     - uses: ./.github/actions/cargo-deny\n";
        assert_eq!(errors(after), Vec::<String>::new());
        assert!(!is_a_local_tool_action("./.github/actions/private-files"));
        assert!(!is_a_local_tool_action("someone/cargo-thing@v1"));
    }

    #[test]
    fn an_action_that_brings_its_own_rust_needs_no_install() {
        let found = errors("      - uses: EmbarkStudios/cargo-deny-action@0000\n");
        assert_eq!(found, Vec::<String>::new());
    }

    #[test]
    fn a_job_that_runs_neither_needs_no_install() {
        assert_eq!(errors("      - run: npm test\n"), Vec::<String>::new());
        let comment = "      - run: |\n          # cargo test runs elsewhere\n          echo hi\n";
        assert_eq!(errors(comment), Vec::<String>::new());
    }

    #[test]
    fn a_bare_rustup_download_fails_even_after_the_install() {
        let steps = "      - run: bash scripts/install-rust.sh\n      \
                     - run: rustup target add wasm32-wasip1\n      \
                     - run: rustup toolchain install \"$NIGHTLY\" --profile minimal\n      \
                     - run: rustup +nightly component add miri\n";
        let found = errors(steps);
        assert_eq!(found.len(), 3, "{found:#?}");
        assert!(found[0].contains("`rustup target add`"), "{found:#?}");
        assert!(
            found[1].contains("`rustup toolchain install`"),
            "{found:#?}"
        );
        assert!(found[2].contains("`rustup component add`"), "{found:#?}");
    }

    #[test]
    fn rustup_that_downloads_nothing_or_through_the_script_passes() {
        let steps = "      - run: bash scripts/install-rust.sh\n      \
                     - run: bash scripts/install-rust.sh target add wasm32-wasip1\n      \
                     - run: |\n          rustup show\n          rustup target list --installed\n          \
                     rustup component list\n";
        assert_eq!(errors(steps), Vec::<String>::new());
    }

    #[test]
    fn the_install_is_found_with_its_path_quoted_or_absolute() {
        assert!(installs("bash scripts/install-rust.sh"));
        assert!(installs(
            "bash \"$GITHUB_WORKSPACE/scripts/install-rust.sh\""
        ));
        assert!(installs("bash scripts/install-rust.sh # the pin"));
        assert!(installs("bash scripts/install-rust.sh > log 2>&1"));
        assert!(installs(
            "bash scripts/install-rust.sh toolchain install \"$MSRV\""
        ));
        assert!(!installs(
            "bash scripts/install-rust.sh target add wasm32-wasip1"
        ));
        assert!(!installs("# bash scripts/install-rust.sh"));
        assert!(installs("bash scripts/setup-linux.sh"));
    }
}
