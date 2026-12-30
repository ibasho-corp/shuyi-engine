//! `cargo xtask check-workflows`: CI's caches are saved from the default
//! branch only (ticket 3923, ADR-0207), and no job is skipped silently
//! after a job that runs past skips (ticket 3953).
//!
//! It reads every workflow file that `check-pins` reads (a `*.yml` or
//! `*.yaml` in any `.github/workflows` folder) and fails on:
//!
//! 1. a `Swatinem/rust-cache` step whose `with:` lacks `save-if:` set to
//!    exactly [`SAVE_IF`];
//! 2. an `actions/cache` step, which saves on every ref, or an
//!    `actions/cache/save` step whose `if:` doesn't hold [`DEFAULT_BRANCH`]
//!    as one of its top-level `&&` terms (an `if:` with a top-level `||`
//!    fails, as it may save on another ref), but the mutants' outcome list
//!    of a pull request, a few KB under [`OUTCOMES_KEY`] (ADR-0281);
//! 3. a `Swatinem/rust-cache` step whose `workspaces:` names a matrix value
//!    (`matrix.<name>` or `matrix['<name>']` inside a `${{ }}`) that its
//!    effective key doesn't name the same way: `shared-key:`
//!    when it is set and not empty (the pinned rust-cache then ignores
//!    `key:`), `key:` otherwise. Legs that build different workspaces under
//!    one key overwrite each other's cache.
//! 4. a job that needs a job running past skipped or failed jobs (whose
//!    `if:` calls `always()`, `cancelled()` or `failure()`, as a gather
//!    job like `ci-result` does) while its own `if:` calls none of the
//!    three (ticket 3953). GitHub gives such an `if:` an implicit
//!    `success()`, false once any job before it in the `needs` chain was
//!    skipped, so the job is skipped silently. An explicit `success()` is
//!    the same condition, and fails too.
//! 5. in a workflow whose `reuse` job takes code jobs' results from an
//!    earlier run of a pull request (ticket 3991, ADR-0226), a
//!    `concurrency.group` that doesn't name `github.run_id`, and a `reuse`
//!    job whose `JOBS` isn't exactly the jobs its result job needs that skip
//!    on a reuse (`workflows/reuse.rs`).
//! 6. in the repository's `ci.yml` and the workflows it calls, more macOS
//!    runners on a pull request than `tools/ci-jobs.ron`'s `macos_per_pr`
//!    (ticket 4202, `workflows/macos.rs`): their queue was the tail of the
//!    slowest pull requests' runs.
//! 7. a workflow that runs `cargo` or `rustup` whose top `env:` doesn't set
//!    `CARGO_NET_RETRY` and `RUSTUP_MAX_RETRIES` to at least their floors,
//!    so a download outlasts a runner's network blip (ticket 4226,
//!    `workflows/retries.rs`).
//! 8. a job whose first step that runs `cargo` or `rustup` comes before
//!    `bash scripts/install-rust.sh`, which installs the pinned Rust and
//!    tries again through a network blip, and a `rustup` download run
//!    outside it (ticket 4231, `workflows/install.rs`).
//! 9. a `curl` that downloads without retries that wait six minutes after
//!    any error, a `wget` that downloads, `EmbarkStudios/cargo-deny-action`,
//!    or a `cargo deny … check` without `--offline`, so a download and
//!    cargo-deny's fetch of the advisory database outlast a runner's
//!    network blip (ticket 4232, `workflows/downloads.rs`). It reads the
//!    composite actions' steps too (`.github/actions/<name>/action.yml`),
//!    and the scripts a `run:` runs by path (ticket 4233), and fails
//!    `taiki-e/install-action`, whose downloads give up after about 55
//!    seconds (`scripts/install-tool.sh` installs CI's tools instead).
//! 10. a long option (`--check`, `--strict`) given to `sha256sum` or one of
//!     its kin (`md5sum`, `sha1sum`, `sha224sum`, `sha384sum`, `sha512sum`),
//!     in a `run:` or a script one runs: GNU's take them, and a macOS
//!     runner's take none, which failed every `test (macos-latest)` job
//!     (ticket 4243, `workflows/downloads.rs`). A script checks a download
//!     with `check_sha256` of `scripts/sha256.sh`.
//!
//! A file that doesn't parse fails too. Each failure names the file, the
//! job and the step (rule 4: the job and its need).

use std::fs;
use std::path::Path;

use serde_norway::{Mapping, Value};

use crate::links::display_path;
use crate::pins::{all_files, is_workflow};

mod downloads;
mod expr;
mod install;
mod macos;
// Ticket 3547's: the mutants workflow a game calls, and its outcome cache.
#[cfg(test)]
mod mutants;
// Ticket 4247's guard: a test, so only built for tests.
#[cfg(test)]
mod packages;
mod retries;
mod reuse;

/// The condition under which a run saves a cache: a run on the
/// repository's default branch (not `main`: a game's may be named
/// otherwise). A scheduled run always runs on the default branch, and its
/// event carries no `repository`, so it is named apart.
pub const DEFAULT_BRANCH: &str = "github.ref == format('refs/heads/{0}', \
     github.event.repository.default_branch) || github.event_name == 'schedule'";

/// The `save-if:` every `Swatinem/rust-cache` step carries.
pub const SAVE_IF: &str = "${{ github.ref == format('refs/heads/{0}', \
     github.event.repository.default_branch) || github.event_name == 'schedule' }}";

const RUST_CACHE: &str = "Swatinem/rust-cache";
const CACHE: &str = "actions/cache";
const CACHE_SAVE: &str = "actions/cache/save";

/// The start of the `key:` of the mutants' outcome list, and its `path:`
/// (ADR-0281).
const OUTCOMES_KEY: &str = "mutants-outcomes-";
const OUTCOMES_PATH: &str = "mutants-outcomes";

/// Checks the repository at `root` and returns every error (empty means
/// clean).
pub fn run(root: &Path) -> Vec<String> {
    let mut files = Vec::new();
    let mut errors = Vec::new();
    if let Err(e) = all_files(root, root, &mut files) {
        errors.push(format!("{}: {e}", root.display()));
    }
    files.sort();
    let mut runners = Vec::new();
    for file in files {
        let display = display_path(root, &file);
        let check: fn(&str, &str) -> Vec<String> = if is_workflow(&display) {
            check
        } else if is_action(&display) {
            downloads::check_action
        } else {
            continue;
        };
        match fs::read_to_string(&file) {
            Ok(text) => {
                errors.extend(check(&display, &text));
                runners.push((display, text));
            }
            Err(e) => errors.push(format!("{display}: {e}")),
        }
    }
    errors.extend(downloads::check_scripts(root, &runners));
    errors.extend(downloads::check_retry_script(root));
    errors.extend(macos::check(root));
    errors
}

/// The errors of one workflow file, `display` its path from the root.
pub fn check(display: &str, text: &str) -> Vec<String> {
    let yaml: Value = match serde_norway::from_str(text) {
        Ok(yaml) => yaml,
        Err(e) => return vec![format!("{display}: doesn't parse as YAML: {e}")],
    };
    let mut errors = Vec::new();
    let Some(jobs) = yaml.get("jobs").and_then(Value::as_mapping) else {
        return errors;
    };
    errors.extend(check_needs(display, jobs));
    errors.extend(reuse::check(display, &yaml, jobs));
    errors.extend(retries::check(display, &yaml, jobs));
    errors.extend(install::check(display, jobs));
    errors.extend(downloads::check(display, jobs));
    for (job_id, job) in jobs {
        let job_id = text_of(job_id).unwrap_or_default();
        let Some(steps) = job.get("steps").and_then(Value::as_sequence) else {
            continue;
        };
        for (index, step) in steps.iter().enumerate() {
            let Some(uses) = step.get("uses").and_then(Value::as_str) else {
                continue;
            };
            let action = uses.split('@').next().unwrap_or(uses).trim();
            let at = format!(
                "{display}: job `{job_id}`, step `{}`",
                step_name(step, index, action)
            );
            let with = step.get("with").and_then(Value::as_mapping);
            match action {
                RUST_CACHE => errors.extend(check_rust_cache(&at, with)),
                CACHE => errors.push(format!(
                    "{at}: `{CACHE}` saves on every ref; restore with \
                     `{CACHE}/restore` and save with `{CACHE_SAVE}` under `if: {DEFAULT_BRANCH}`"
                )),
                CACHE_SAVE if !saves_outcomes(with) => {
                    let condition = step.get("if").and_then(text_of).unwrap_or_default();
                    if let Err(why) = saves_on_default_branch_only(&condition) {
                        errors.push(format!("{at}: {why}"));
                    }
                }
                _ => {}
            }
        }
    }
    errors
}

/// Whether an `actions/cache/save` step's `with:` saves the mutants' outcome
/// list and nothing else: the one cache a run saves off the default branch.
fn saves_outcomes(with: Option<&Mapping>) -> bool {
    let text = |key: &str| {
        with.and_then(|with| with.get(key))
            .and_then(text_of)
            .unwrap_or_default()
    };
    text("path") == OUTCOMES_PATH && text("key").starts_with(OUTCOMES_KEY)
}

/// Whether `display`, a path from the root, is a composite action's file
/// in a `.github/actions` folder (rule 9).
fn is_action(display: &str) -> bool {
    let in_actions =
        display.starts_with(".github/actions/") || display.contains("/.github/actions/");
    in_actions && (display.ends_with("/action.yml") || display.ends_with("/action.yaml"))
}

/// A step's name for an error: its `name:`, or its action and its place.
fn step_name(step: &Value, index: usize, action: &str) -> String {
    step.get("name")
        .and_then(text_of)
        .unwrap_or_else(|| format!("{action} (step {})", index + 1))
}

/// The status functions that run a job after a job before it was skipped
/// or failed: all of them but `success()`, GitHub's implicit one.
const PAST_SKIPS: [&str; 3] = ["always", "cancelled", "failure"];

/// Rule 4 over a workflow's jobs: a job after a job that runs past skips
/// runs past them too.
fn check_needs(display: &str, jobs: &Mapping) -> Vec<String> {
    let condition = |job: &Value| job.get("if").and_then(text_of).unwrap_or_default();
    let mut errors = Vec::new();
    for (job_id, job) in jobs {
        if runs_past_skips(&condition(job)) {
            continue;
        }
        let job_id = text_of(job_id).unwrap_or_default();
        for need in needs_of(job) {
            let Some(needed) = jobs.get(need.as_str()) else {
                continue;
            };
            let needed_if = condition(needed);
            if runs_past_skips(&needed_if) {
                errors.push(format!(
                    "{display}: job `{job_id}` needs `{need}`, which runs past skipped jobs \
                     (`if: {}`), but its own `if:` calls none of `always()`, `cancelled()` \
                     or `failure()`: GitHub adds `success()`, false once any job before it \
                     was skipped, so it is skipped silently; start its `if:` with \
                     `always() && needs.{need}.result == 'success'`",
                    unwrap_expression(&needed_if)
                ));
            }
        }
    }
    errors
}

/// A job's `needs:`, written as one id or a list of them.
fn needs_of(job: &Value) -> Vec<String> {
    match job.get("needs") {
        Some(Value::Sequence(needs)) => needs.iter().filter_map(text_of).collect(),
        Some(need) => text_of(need).into_iter().collect(),
        None => Vec::new(),
    }
}

/// Whether an `if:` calls one of [`PAST_SKIPS`], outside its quoted
/// strings and as a whole name, in any case (GitHub's function names are).
fn runs_past_skips(condition: &str) -> bool {
    let masked = mask_strings(condition).to_ascii_lowercase();
    PAST_SKIPS.iter().any(|name| calls(&masked, name))
}

/// Whether `masked` (an expression with its strings blanked) calls the
/// function `name`: the name, not inside a longer one, then `(`.
fn calls(masked: &str, name: &str) -> bool {
    let is_name = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.';
    masked.match_indices(name).any(|(at, _)| {
        let before = masked[..at].chars().next_back();
        let after = masked[at + name.len()..].trim_start();
        !before.is_some_and(is_name) && after.starts_with('(')
    })
}

/// Rules 1 and 3 on a `Swatinem/rust-cache` step's `with:`.
fn check_rust_cache(at: &str, with: Option<&Mapping>) -> Vec<String> {
    let input = |name: &str| with.and_then(|w| w.get(name)).and_then(text_of);
    let mut errors = Vec::new();
    match input("save-if") {
        Some(value) if value.trim() == SAVE_IF => {}
        Some(value) => errors.push(format!(
            "{at}: `save-if: {}` isn't `save-if: {SAVE_IF}`",
            value.trim()
        )),
        None => errors.push(format!(
            "{at}: no `save-if`: a pull request's run would save its own caches \
             and evict the default branch's; add `save-if: {SAVE_IF}`"
        )),
    }
    if let Some(workspaces) = input("workspaces") {
        // The keys the step may run under. A `shared-key:` made only of
        // expressions may evaluate empty, and rust-cache then uses `key:`.
        let key = input("key").unwrap_or_default();
        let keys = match input("shared-key") {
            Some(shared) if !shared.trim().is_empty() => {
                if split_expressions(&shared).1.trim().is_empty() {
                    vec![shared, key]
                } else {
                    vec![shared]
                }
            }
            _ => vec![key],
        };
        let keyed: Vec<Vec<String>> = keys.iter().map(|key| matrix_names(key)).collect();
        for name in matrix_names(&workspaces) {
            if keyed.iter().any(|names| !names.contains(&name)) {
                errors.push(format!(
                    "{at}: `workspaces:` names `matrix.{name}`, which its key \
                     doesn't: its legs would overwrite each other's cache"
                ));
            }
        }
    }
    errors
}

/// Whether an `actions/cache/save` step's `if:` saves on the default
/// branch only, or why not.
fn saves_on_default_branch_only(condition: &str) -> Result<(), String> {
    let condition = unwrap_expression(condition);
    if condition == DEFAULT_BRANCH {
        return Ok(());
    }
    if split_top_level(condition, "||").len() > 1 {
        return Err(format!(
            "`if: {condition}` has a top-level `||`, so it may save on another ref"
        ));
    }
    let holds = split_top_level(condition, "&&")
        .into_iter()
        .any(|term| strip_parens(term) == DEFAULT_BRANCH);
    if holds {
        Ok(())
    } else {
        Err(format!(
            "`if: {condition}` saves on other refs: add `&& ({DEFAULT_BRANCH})`"
        ))
    }
}

/// `text` without `${{ }}` and the spaces around it.
fn unwrap_expression(text: &str) -> &str {
    let text = text.trim();
    text.strip_prefix("${{")
        .and_then(|rest| rest.strip_suffix("}}"))
        .map_or(text, str::trim)
}

/// `text` without the parentheses that wrap it whole, and its spaces.
fn strip_parens(mut text: &str) -> &str {
    loop {
        text = text.trim();
        let Some(inner) = text.strip_prefix('(').and_then(|t| t.strip_suffix(')')) else {
            return text;
        };
        // `(a) && (b)` starts and ends with parentheses that aren't a pair.
        if !balanced(inner) {
            return text;
        }
        text = inner;
    }
}

/// Whether `text`'s parentheses, outside quotes, never close more than
/// they opened and end even.
fn balanced(text: &str) -> bool {
    let mut depth = 0_i32;
    let mut quoted = false;
    for c in text.chars() {
        match c {
            '\'' => quoted = !quoted,
            '(' if !quoted => depth += 1,
            ')' if !quoted => {
                depth -= 1;
                if depth < 0 {
                    return false;
                }
            }
            _ => {}
        }
    }
    depth == 0
}

/// `text` split on `operator` outside parentheses and quotes.
fn split_top_level<'a>(text: &'a str, operator: &str) -> Vec<&'a str> {
    let mut parts = Vec::new();
    let mut depth = 0_i32;
    let mut quoted = false;
    let mut start = 0;
    let mut i = 0;
    while i < text.len() {
        let rest = &text[i..];
        let c = rest.chars().next().unwrap_or_default();
        match c {
            '\'' => quoted = !quoted,
            '(' if !quoted => depth += 1,
            ')' if !quoted => depth -= 1,
            _ if !quoted && depth == 0 && rest.starts_with(operator) => {
                parts.push(&text[start..i]);
                i += operator.len();
                start = i;
                continue;
            }
            _ => {}
        }
        i += c.len_utf8();
    }
    parts.push(&text[start..]);
    parts
}

/// The matrix values `text`'s expressions (`${{ … }}`) name, as
/// `matrix.<name>` or `matrix['<name>']`, sorted, once each. Text outside
/// an expression is literal, so it names none.
fn matrix_names(text: &str) -> Vec<String> {
    let (expressions, _) = split_expressions(text);
    let mut names: Vec<String> = expressions
        .into_iter()
        .flat_map(matrix_references)
        .collect();
    names.sort();
    names.dedup();
    names
}

/// `text`'s expressions (`${{ … }}`, without the braces) and its literal
/// text outside them. An expression ends at the first `}}` outside its
/// single-quoted strings (a `''` inside one is a quote, and toggles twice).
fn split_expressions(text: &str) -> (Vec<&str>, String) {
    let mut expressions = Vec::new();
    let mut literal = String::new();
    let mut rest = text;
    while let Some(open) = rest.find("${{") {
        literal.push_str(&rest[..open]);
        let inside = &rest[open + "${{".len()..];
        let mut quoted = false;
        let mut end = None;
        for (at, c) in inside.char_indices() {
            if c == '\'' {
                quoted = !quoted;
            } else if !quoted && inside[at..].starts_with("}}") {
                end = Some(at);
                break;
            }
        }
        let end = end.unwrap_or(inside.len());
        expressions.push(&inside[..end]);
        rest = inside.get(end + "}}".len()..).unwrap_or("");
    }
    literal.push_str(rest);
    (expressions, literal)
}

/// The matrix values one expression names, by `.` or by `['…']`. A
/// `matrix` inside a quoted string is text, not a reference.
fn matrix_references(expression: &str) -> Vec<String> {
    let is_name = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
    let masked = mask_strings(expression);
    let mut names = Vec::new();
    let mut from = 0;
    while let Some(found) = masked[from..].find("matrix") {
        let at = from + found;
        from = at + "matrix".len();
        let before = masked[..at].chars().next_back();
        if before.is_some_and(|c| is_name(c) || c == '.') {
            continue;
        }
        // The name is read from the expression itself: an index's quoted
        // name is masked.
        let rest = &expression[from..];
        let name: String = if let Some(dotted) = rest.strip_prefix('.') {
            dotted.chars().take_while(|c| is_name(*c)).collect()
        } else if let Some(indexed) = rest.trim_start().strip_prefix('[') {
            let indexed = indexed.trim_start();
            let quote = indexed.chars().next().filter(|c| *c == '\'' || *c == '"');
            quote
                .and_then(|quote| indexed[1..].split_once(quote))
                .map_or_else(String::new, |(name, _)| name.to_string())
        } else {
            String::new()
        };
        if !name.is_empty() {
            names.push(name);
        }
    }
    names
}

/// `expression` with the text of its single-quoted strings blanked, each
/// character by as many spaces as its bytes, so offsets stay the same.
fn mask_strings(expression: &str) -> String {
    let mut masked = String::with_capacity(expression.len());
    let mut quoted = false;
    for c in expression.chars() {
        if c == '\'' {
            quoted = !quoted;
            masked.push(c);
        } else if quoted {
            masked.extend(std::iter::repeat_n(' ', c.len_utf8()));
        } else {
            masked.push(c);
        }
    }
    masked
}

/// A scalar's text: a string as it is, a number or a bool as written.
fn text_of(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Bool(flag) => Some(flag.to_string()),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A workflow of one job whose steps are `steps`, indented as a job's.
    fn workflow(steps: &str) -> String {
        let mut indented = String::new();
        for line in steps.lines() {
            indented.push_str("      ");
            indented.push_str(line);
            indented.push('\n');
        }
        let steps = indented;
        format!("on: push\njobs:\n  build:\n    runs-on: ubuntu-latest\n    steps:\n{steps}")
    }

    fn errors(steps: &str) -> Vec<String> {
        check("ci.yml", &workflow(steps))
    }

    fn rust_cache(with: &str) -> String {
        let mut step = "- uses: Swatinem/rust-cache@0000 # v2\n".to_string();
        if !with.is_empty() {
            step.push_str("  with:\n");
            for line in with.lines() {
                step.push_str("    ");
                step.push_str(line);
                step.push('\n');
            }
        }
        step
    }

    fn save_if() -> String {
        format!("save-if: {SAVE_IF}")
    }

    #[test]
    fn a_rust_cache_step_with_the_save_if_passes() {
        assert_eq!(errors(&rust_cache(&save_if())), Vec::<String>::new());
    }

    #[test]
    fn a_rust_cache_step_with_no_save_if_fails_naming_the_file_job_and_step() {
        let found = errors(&rust_cache(""));
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].starts_with(
                "ci.yml: job `build`, step `Swatinem/rust-cache (step 1)`: no `save-if`"
            ),
            "{found:?}"
        );
        let named = errors(&format!(
            "- name: Cache\n  {}",
            rust_cache("key: lint").trim_start_matches("- ")
        ));
        assert!(named[0].contains("step `Cache`"), "{named:?}");
    }

    #[test]
    fn a_save_if_that_names_main_fails() {
        let found = errors(&rust_cache(
            "save-if: ${{ github.ref == 'refs/heads/main' }}",
        ));
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains("isn't `save-if:"), "{found:?}");
    }

    #[test]
    fn an_actions_cache_step_fails() {
        let found =
            errors("- uses: actions/cache@0000 # v6\n  with:\n    path: target\n    key: build");
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains("saves on every ref"), "{found:?}");
    }

    #[test]
    fn a_restore_step_passes() {
        let found = errors(
            "- uses: actions/cache/restore@0000 # v6\n  with:\n    path: corpus\n    key: corpus",
        );
        assert_eq!(found, Vec::<String>::new());
    }

    #[test]
    fn a_save_step_without_the_condition_fails() {
        let found = errors(
            "- name: Save\n  if: github.event_name != 'pull_request'\n  uses: actions/cache/save@0000 # v6",
        );
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].starts_with("ci.yml: job `build`, step `Save`: "),
            "{found:?}"
        );
        let none = errors("- uses: actions/cache/save@0000 # v6");
        assert_eq!(none.len(), 1, "{none:?}");
    }

    #[test]
    fn a_save_step_with_the_condition_as_an_and_term_passes() {
        for condition in [
            DEFAULT_BRANCH.to_string(),
            format!("${{{{ {DEFAULT_BRANCH} }}}}"),
            format!("github.event_name != 'pull_request' && ({DEFAULT_BRANCH})"),
            format!("${{{{ ({DEFAULT_BRANCH}) && success() }}}}"),
        ] {
            let found = errors(&format!(
                "- if: \"{condition}\"\n  uses: actions/cache/save@0000 # v6"
            ));
            assert_eq!(found, Vec::<String>::new(), "{condition}");
        }
    }

    #[test]
    fn a_save_step_with_a_top_level_or_fails() {
        let found = errors(&format!(
            "- if: \"always() || ({DEFAULT_BRANCH})\"\n  uses: actions/cache/save@0000 # v6"
        ));
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains("top-level `||`"), "{found:?}");
    }

    #[test]
    fn the_mutants_outcome_list_alone_is_saved_off_the_default_branch() {
        let save = |path: &str, key: &str| {
            errors(&format!(
                "- uses: actions/cache/save@0000 # v6\n  with:\n    path: {path}\n    key: {key}"
            ))
            .len()
        };
        assert_eq!(save("mutants-outcomes", "mutants-outcomes-pr7-run1-1"), 0);
        assert_eq!(save("target", "mutants-outcomes-pr7"), 1, "another path");
        assert_eq!(save("mutants-outcomes", "mutants-pr7"), 1, "another key");
        assert_eq!(save("mutants-outcomes", "x-mutants-outcomes-"), 1);
    }

    #[test]
    fn workspaces_from_the_matrix_need_a_key_that_names_it() {
        let found = errors(&rust_cache(&format!(
            "{}\nworkspaces: ${{{{ matrix.step }}}}\nkey: tutorial",
            save_if()
        )));
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains("names `matrix.step`"), "{found:?}");
    }

    #[test]
    fn a_shared_key_hides_the_key_that_names_the_matrix_value() {
        let found = errors(&rust_cache(&format!(
            "{}\nworkspaces: ${{{{ matrix.step }}}}\nkey: step-${{{{ matrix.step }}}}\nshared-key: tutorial",
            save_if()
        )));
        assert_eq!(found.len(), 1, "{found:?}");
    }

    #[test]
    fn an_empty_shared_key_leaves_the_key() {
        let found = errors(&rust_cache(&format!(
            "{}\nworkspaces: ${{{{ matrix.step }}}}\nkey: step-${{{{ matrix.step }}}}\nshared-key: ''",
            save_if()
        )));
        assert_eq!(found, Vec::<String>::new());
    }

    #[test]
    fn a_matrix_over_os_and_shards_under_one_key_pass() {
        let text = format!(
            "on: push\njobs:\n  test:\n    strategy:\n      matrix:\n        os: [ubuntu-latest, windows-latest]\n        shard: [0, 1]\n    runs-on: ${{{{ matrix.os }}}}\n    steps:\n      - uses: Swatinem/rust-cache@0000 # v2\n        with:\n          key: skills\n          {}\n",
            save_if()
        );
        assert_eq!(check("ci.yml", &text), Vec::<String>::new());
    }

    #[test]
    fn a_file_that_doesnt_parse_fails() {
        let found = check("ci.yml", "jobs:\n  build: [\n");
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].starts_with("ci.yml: doesn't parse as YAML"),
            "{found:?}"
        );
    }

    #[test]
    fn matrix_names_are_whole_names() {
        assert_eq!(
            matrix_names("a-${{ matrix.step }}-${{ matrix.steps }}"),
            ["step", "steps"]
        );
        assert_eq!(
            matrix_names("${{ inputs.matrix.step }}"),
            Vec::<String>::new()
        );
    }

    #[test]
    fn matrix_names_are_read_by_index_and_only_inside_expressions() {
        assert_eq!(
            matrix_names("${{ matrix['step'] }}-${{ matrix[ \"os\" ] }}"),
            ["os", "step"]
        );
        assert_eq!(matrix_names("tutorial-matrix.step"), Vec::<String>::new());
        // A `}}` inside a quoted string doesn't end the expression.
        assert_eq!(
            matrix_names(
                "${{ fromJSON('{\"paths\":{\"a\":\"one\",\"b\":\"two\"}}').paths[matrix.step] }}"
            ),
            ["step"]
        );
        assert_eq!(matrix_names("${{ format('it''s }}', matrix.os) }}"), ["os"]);
        // A quoted string's text is a constant, not a reference.
        assert_eq!(
            matrix_names("${{ '}}matrix.step' }}-${{ format('matrix.os') }}"),
            Vec::<String>::new()
        );
        assert_eq!(matrix_names("${{ matrix['step'] }}"), ["step"]);
    }

    #[test]
    fn a_shared_key_of_expressions_alone_may_be_empty_so_the_key_names_it_too() {
        let fallback_missing = errors(&rust_cache(&format!(
            "{}\nworkspaces: ${{{{ matrix.step }}}}\nkey: tutorial\nshared-key: ${{{{ matrix.step }}}}",
            save_if()
        )));
        assert_eq!(fallback_missing.len(), 1, "{fallback_missing:?}");
        let both = errors(&rust_cache(&format!(
            "{}\nworkspaces: ${{{{ matrix.step }}}}\nkey: step-${{{{ matrix.step }}}}\nshared-key: ${{{{ matrix.step }}}}",
            save_if()
        )));
        assert_eq!(both, Vec::<String>::new());
        let literal_prefix = errors(&rust_cache(&format!(
            "{}\nworkspaces: ${{{{ matrix.step }}}}\nkey: tutorial\nshared-key: step-${{{{ matrix.step }}}}",
            save_if()
        )));
        assert_eq!(literal_prefix, Vec::<String>::new());
    }

    #[test]
    fn workspaces_indexed_from_the_matrix_need_a_key_that_names_it() {
        let found = errors(&rust_cache(&format!(
            "{}\nworkspaces: ${{{{ matrix['step'] }}}}\nkey: tutorial",
            save_if()
        )));
        assert_eq!(found.len(), 1, "{found:?}");
        let literal = errors(&rust_cache(&format!(
            "{}\nworkspaces: ${{{{ matrix.step }}}}\nkey: tutorial-matrix.step",
            save_if()
        )));
        assert_eq!(literal.len(), 1, "{literal:?}");
        let indexed_key = errors(&rust_cache(&format!(
            "{}\nworkspaces: ${{{{ matrix.step }}}}\nkey: step-${{{{ matrix['step'] }}}}",
            save_if()
        )));
        assert_eq!(indexed_key, Vec::<String>::new());
    }

    /// A workflow of a gather job, `gather`, whose `if:` is `gather_if`,
    /// and a job `after` that needs it (`needs` written as given), whose
    /// `if:` is `after_if` (none when empty).
    fn after_gather(gather_if: &str, needs: &str, after_if: &str) -> Vec<String> {
        let after_if = if after_if.is_empty() {
            String::new()
        } else {
            format!("    if: \"{after_if}\"\n")
        };
        let text = format!(
            "on: push\njobs:\n  build:\n    if: github.event_name == 'pull_request'\n    runs-on: ubuntu-latest\n    steps: []\n  gather:\n    needs: build\n    if: \"{gather_if}\"\n    runs-on: ubuntu-latest\n    steps: []\n  after:\n    needs: {needs}\n{after_if}    runs-on: ubuntu-latest\n    steps: []\n"
        );
        check("ci.yml", &text)
    }

    #[test]
    fn a_job_after_a_gather_job_with_no_status_function_fails() {
        let found = after_gather(
            "always()",
            "gather",
            "github.event_name == 'push' && github.ref == 'refs/heads/main'",
        );
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].starts_with(
                "ci.yml: job `after` needs `gather`, which runs past skipped jobs (`if: always()`)"
            ),
            "{found:?}"
        );
        assert!(
            found[0].contains("`always() && needs.gather.result == 'success'`"),
            "{found:?}"
        );
    }

    #[test]
    fn a_job_after_a_gather_job_fails_with_no_if_success_or_a_quoted_always() {
        for after_if in [
            "",
            "success()",
            "success() && github.ref == 'refs/heads/main'",
            "needs.gather.result == 'success'",
            "github.event.head_commit.message != 'always()'",
            "${{ github.ref == 'refs/heads/main' }}",
        ] {
            for gather_if in ["always()", "${{ !cancelled() }}", "failure()", "ALWAYS()"] {
                let found = after_gather(gather_if, "[build, gather]", after_if);
                assert_eq!(found.len(), 1, "{gather_if} then {after_if:?}: {found:?}");
            }
        }
    }

    #[test]
    fn a_job_after_a_gather_job_that_runs_past_skips_passes() {
        for after_if in [
            "always() && needs.gather.result == 'success'",
            "${{ !cancelled() && needs.gather.result == 'success' }}",
            "failure()",
            "always ( )",
            "ALWAYS() && needs.gather.result == 'success'",
            "!Cancelled()",
        ] {
            for needs in ["gather", "[gather]", "[build, gather]"] {
                let found = after_gather("always()", needs, after_if);
                assert_eq!(found, Vec::<String>::new(), "{needs} then {after_if}");
            }
        }
    }

    #[test]
    fn a_job_after_an_ordinary_skippable_job_passes() {
        for gather_if in [
            "github.event_name == 'push'",
            "success()",
            "steps.always.outputs.ran == 'true'",
            "contains(github.event.head_commit.message, 'always()')",
            "inputs.notalways()",
        ] {
            let found = after_gather(gather_if, "gather", "github.ref == 'refs/heads/main'");
            assert_eq!(found, Vec::<String>::new(), "{gather_if}");
        }
    }

    #[test]
    fn the_repository_own_workflows_pass() {
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .expect("xtask is at <repo>/crates/xtask");
        let found = run(repo_root);
        assert!(found.is_empty(), "check-workflows: {found:#?}");
    }
}
