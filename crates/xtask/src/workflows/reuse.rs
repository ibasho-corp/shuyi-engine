//! Rule 5 of `check-workflows` (ticket 3991, ADR-0226): a workflow whose
//! `reuse` job takes code jobs' results from an earlier run
//! (`scripts/ci-reuse.sh wait`) keeps two things so.
//!
//! - **Its pull requests' runs share no concurrency group**: the group
//!   names `github.run_id`. A shared group would cancel the run a
//!   docs-only push reuses, before `changes` has looked.
//! - **The `reuse` job's `JOBS` lists exactly the jobs that skip on a
//!   reuse**, among those the result job (the one that needs `reuse`)
//!   needs. A job skips on a reuse when each `||` branch of its `if:` has a
//!   `&&` term among [`SKIPS_ON_REUSE`] or [`FALSE_ON_A_PR`], spaces outside
//!   quotes aside. A job that skips and isn't listed would pass with its
//!   result in the reused run never read; one listed that doesn't skip runs
//!   twice over; a name listed that is no job of the result's is stale. A
//!   wait step with no `JOBS` fails too.
//! - **No job that skips on a reuse runs xtask's tests** (ticket 4236,
//!   ADR-0243), but those [`XTASK_ALLOWED`] names with why. xtask's tests
//!   read the repository's docs and tickets, so a reused result of theirs
//!   would answer for docs the push changed: `cargo test`, `cargo nextest
//!   run` or `cargo llvm-cov` with `-p xtask`, or with `--workspace` and no
//!   `--exclude xtask`, in the root's workspace (no `working-directory`, no
//!   `cd` before it, no `--manifest-path`).

use serde_norway::{Mapping, Value};

use super::{needs_of, split_top_level, strip_parens, text_of, unwrap_expression};

/// The `if:` terms, spaces outside quotes taken out, that are false on a
/// reuse: `changes` sets these flags to `'false'` and `reuse` to the reused
/// run's id. `crates` keeps the pull request's value, as the `api` job it
/// gates reads the ticket's notes (ADR-0226).
pub const SKIPS_ON_REUSE: [&str; 5] = [
    "needs.changes.outputs.code=='true'",
    "needs.changes.outputs.sound=='true'",
    "needs.changes.outputs.assets=='true'",
    "needs.changes.outputs.trails_server=='true'",
    "needs.changes.outputs.reuse==''",
];

/// The `if:` terms, spaces outside quotes taken out, that are false on every
/// pull request's run, so on every reuse.
pub const FALSE_ON_A_PR: [&str; 2] = [
    "github.event_name=='push'",
    "github.event_name!='pull_request'",
];

/// The jobs a result job needs that are neither checked nor listed: the
/// classifier, and the `reuse` job itself.
const NOT_LISTED: [&str; 2] = ["changes", "reuse"];

/// The jobs that skip on a reuse and still run xtask's tests, each with
/// why its reused result answers for no docs a push changed.
pub const XTASK_ALLOWED: [(&str, &str); 1] = [(
    "sound-give-up",
    "it runs xtask's tests on the tree giving up the sound chain leaves, which no other job \
     builds, and only when `sound` is set; the footprint's own test, \
     `giving_up_covers_all_the_chain_added`, reads the docs it edits in `xtask-tests` on \
     every push",
)];

/// Rule 5 over a workflow (`yaml`), `display` its path.
pub fn check(display: &str, yaml: &Value, jobs: &Mapping) -> Vec<String> {
    let Some(listed) = reuse_jobs(jobs) else {
        return Vec::new();
    };
    let mut errors = Vec::new();
    let listed = listed.map_err(|why| errors.push(format!("{display}: {why}")));
    let group = match yaml.get("concurrency") {
        Some(Value::Mapping(concurrency)) => concurrency.get("group").and_then(text_of),
        Some(other) => text_of(other),
        None => None,
    };
    if !group
        .as_deref()
        .is_some_and(|g| g.contains("github.run_id"))
    {
        errors.push(format!(
            "{display}: its `reuse` job reuses an earlier run of a pull request, but its \
             `concurrency.group` ({}) doesn't name `github.run_id`: a pull request's push \
             would cancel the run it reuses; write \
             `ci-${{{{ github.run_id }}}}` (ADR-0235)",
            group.as_deref().unwrap_or("none")
        ));
    }
    let Some((result_id, result)) = jobs
        .iter()
        .find(|(_, job)| needs_of(job).iter().any(|need| need == "reuse"))
    else {
        errors.push(format!(
            "{display}: no job needs `reuse`, so its verdict on the reused run reaches no result"
        ));
        return errors;
    };
    let result_id = text_of(result_id).unwrap_or_default();
    // With no `JOBS`, the list can't be held to the jobs: the error above says so.
    let Ok(listed) = listed else {
        return errors;
    };
    let mut seen = Vec::new();
    for need in needs_of(result) {
        if NOT_LISTED.contains(&need.as_str()) {
            continue;
        }
        let Some(job) = jobs.get(need.as_str()) else {
            continue;
        };
        let name = top_name(&need, job);
        let skips = skips_on_reuse(job);
        let is_listed = listed.contains(&name);
        seen.push(name.clone());
        if skips
            && runs_xtask_tests(job)
            && !XTASK_ALLOWED.iter().any(|(allowed, _)| *allowed == need)
        {
            errors.push(format!(
                "{display}: job `{need}` skips on a reuse and runs xtask's tests, which read the \
                 repository's docs and tickets: a docs push would take its result from the \
                 reused run. Run them in a job that runs on every push (`xtask-tests`), with \
                 `--exclude xtask` here (ticket 4236, ADR-0243)"
            ));
        }
        if skips && !is_listed {
            errors.push(format!(
                "{display}: job `{need}` skips on a reuse, but the `reuse` job's JOBS doesn't \
                 list `{name}`: a reuse would pass without reading its result in the reused run"
            ));
        } else if !skips && is_listed {
            errors.push(format!(
                "{display}: the `reuse` job's JOBS lists `{name}`, but job `{need}` runs on a \
                 reuse too (a `||` branch of its `if:` has no `&&` term among {}): take it off \
                 the list, or skip it on a reuse",
                SKIPS_ON_REUSE
                    .iter()
                    .chain(&FALSE_ON_A_PR)
                    .map(|term| format!("`{term}`"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
    }
    for name in listed.iter().filter(|name| !seen.contains(name)) {
        errors.push(format!(
            "{display}: the `reuse` job's JOBS lists `{name}`, which is no job `{result_id}` needs"
        ));
    }
    errors
}

/// The `JOBS` of the `reuse` job's step that runs `ci-reuse.sh wait`: none
/// when the workflow has no such step, an error when the step sets none.
fn reuse_jobs(jobs: &Mapping) -> Option<Result<Vec<String>, String>> {
    let steps = jobs.get("reuse")?.get("steps")?.as_sequence()?;
    let step = steps.iter().find(|step| {
        step.get("run")
            .and_then(Value::as_str)
            .is_some_and(|run| run.contains("ci-reuse.sh wait"))
    })?;
    Some(
        step.get("env")
            .and_then(|env| env.get("JOBS"))
            .and_then(text_of)
            .map(|list| list.split_whitespace().map(str::to_owned).collect())
            .ok_or_else(|| {
                "the `reuse` job's step that runs `ci-reuse.sh wait` sets no `env.JOBS`: \
                 the script would stop, and nothing says which results it takes"
                    .to_owned()
            }),
    )
}

/// Whether a job runs xtask's tests in the root's workspace: a step with no
/// `working-directory` whose `run` has `cargo test`, `cargo nextest run` or
/// `cargo llvm-cov` with `-p xtask`, or with `--workspace` and no
/// `--exclude xtask`, before any `cd` and with no `--manifest-path`.
pub fn runs_xtask_tests(job: &Value) -> bool {
    let Some(steps) = job.get("steps").and_then(Value::as_sequence) else {
        return false;
    };
    steps
        .iter()
        .filter(|step| step.get("working-directory").is_none())
        .filter_map(|step| step.get("run").and_then(Value::as_str))
        .any(run_tests_xtask)
}

/// Whether a step's script runs xtask's tests ([`runs_xtask_tests`]).
pub fn run_tests_xtask(run: &str) -> bool {
    if run.contains("--manifest-path") {
        return false;
    }
    // One command a line: a line ending in `\` goes on in the next.
    let joined = run.replace("\\\r\n", " ").replace("\\\n", " ");
    for line in joined.lines().map(str::trim) {
        if line.starts_with("cd ") || line.contains("(cd ") || line.contains("&& cd ") {
            return false;
        }
        if !["cargo test", "cargo nextest run", "cargo llvm-cov"]
            .iter()
            .any(|command| line.contains(command))
        {
            continue;
        }
        let words: Vec<&str> = line.split_whitespace().collect();
        let pair = |first: &[&str], second: &str| {
            words
                .windows(2)
                .any(|w| first.contains(&w[0]) && w[1] == second)
        };
        let named = pair(&["-p", "--package"], "xtask");
        let whole = words.contains(&"--workspace") && !pair(&["--exclude"], "xtask");
        if named || whole {
            return true;
        }
    }
    false
}

/// A job's name as the API shows its legs' prefix: its `name:` before a
/// matrix's ` (…)`, or its id.
fn top_name(id: &str, job: &Value) -> String {
    let name = job
        .get("name")
        .and_then(text_of)
        .unwrap_or_else(|| id.to_owned());
    name.split(" (").next().unwrap_or(&name).trim().to_owned()
}

/// Whether a job's `if:` is false on a reuse: each of its top-level `||`
/// branches has a top-level `&&` term among [`SKIPS_ON_REUSE`] or
/// [`FALSE_ON_A_PR`]. A term in one branch only leaves the others to run.
fn skips_on_reuse(job: &Value) -> bool {
    let condition = job.get("if").and_then(text_of).unwrap_or_default();
    let expression = strip_parens(unwrap_expression(&condition));
    if expression.is_empty() {
        return false;
    }
    split_top_level(expression, "||").into_iter().all(|branch| {
        split_top_level(strip_parens(branch), "&&")
            .into_iter()
            .map(|term| compact(strip_parens(term)))
            .any(|term| {
                SKIPS_ON_REUSE.contains(&term.as_str()) || FALSE_ON_A_PR.contains(&term.as_str())
            })
    })
}

/// `text` with its spaces taken out, but those inside quotes.
fn compact(text: &str) -> String {
    let mut quoted = false;
    text.chars()
        .filter(|c| {
            if *c == '\'' {
                quoted = !quoted;
            }
            quoted || !c.is_whitespace()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::check as check_file;

    const CONCURRENCY: &str = "concurrency:\n  group: ci-${{ github.event_name == 'pull_request' \
                               && github.run_id || github.ref }}\n  cancel-in-progress: true\n";

    /// A workflow with `concurrency`, a code job, a docs job, the `reuse`
    /// job listing `jobs`, and a result job needing them all.
    fn workflow(concurrency: &str, code_if: &str, jobs: &str) -> String {
        format!(
            "on: pull_request\n{concurrency}jobs:\n\
             \x20 changes:\n    uses: ./.github/workflows/changes.yml\n\
             \x20 test:\n    name: test (${{{{ matrix.os }}}})\n    needs: changes\n    if: {code_if}\n    runs-on: x\n    steps: []\n\
             \x20 tickets:\n    runs-on: x\n    steps: []\n\
             \x20 reuse:\n    needs: changes\n    runs-on: x\n    steps:\n      \
             - run: bash scripts/ci-reuse.sh wait\n        env:\n          JOBS: {jobs}\n\
             \x20 ci-result:\n    if: always()\n    needs: [changes, test, tickets, reuse]\n    runs-on: x\n    steps: []\n"
        )
    }

    fn errors(text: &str) -> Vec<String> {
        check_file("ci.yml", text)
    }

    const CODE_IF: &str = "needs.changes.outputs.code == 'true'";

    #[test]
    fn the_engines_ci_is_held_to_the_rule_and_passes() {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows/ci.yml");
        let text = std::fs::read_to_string(path).unwrap();
        let yaml: serde_norway::Value = serde_norway::from_str(&text).unwrap();
        let jobs = yaml["jobs"].as_mapping().unwrap();
        let listed = super::reuse_jobs(jobs)
            .expect("ci.yml's `reuse` job")
            .expect("its JOBS");
        assert!(listed.len() > 20, "{listed:?}");
        assert_eq!(
            super::check(".github/workflows/ci.yml", &yaml, jobs),
            Vec::<String>::new()
        );
        // xtask's tests run, in a job no reuse skips (ticket 4236).
        let every_push: Vec<String> = jobs
            .iter()
            .filter(|(_, job)| !super::skips_on_reuse(job) && super::runs_xtask_tests(job))
            .filter_map(|(id, _)| id.as_str().map(str::to_owned))
            .collect();
        assert_eq!(every_push, ["xtask-tests"]);
    }

    /// Rule 5's errors alone, without the other rules' on a fixture's steps.
    fn rule_5(text: &str) -> Vec<String> {
        let yaml: serde_norway::Value = serde_norway::from_str(text).unwrap();
        super::check("ci.yml", &yaml, yaml["jobs"].as_mapping().unwrap())
    }

    /// The `test` job of [`workflow`] running `run`.
    fn testing(run: &str) -> String {
        workflow(CONCURRENCY, CODE_IF, "test").replace(
            "    if: needs.changes.outputs.code == 'true'\n    runs-on: x\n    steps: []\n",
            &format!(
                "    if: needs.changes.outputs.code == 'true'\n    runs-on: x\n    steps:\n      - run: {run}\n"
            ),
        )
    }

    #[test]
    fn a_reused_job_that_runs_xtasks_tests_fails() {
        for run in [
            "cargo test --workspace --locked",
            "cargo nextest run --workspace --exclude shuyi-app",
            "cargo test -p shuyi-app -p xtask",
            "cargo llvm-cov --package xtask",
            "|\n          cargo test \\\n            --workspace --locked",
        ] {
            let found = rule_5(&testing(run));
            assert_eq!(found.len(), 1, "{run}: {found:?}");
            assert!(
                found[0].contains("job `test` skips on a reuse and runs xtask's tests"),
                "{found:?}"
            );
        }
    }

    #[test]
    fn a_reused_job_that_leaves_xtask_out_or_tests_elsewhere_passes() {
        for run in [
            "cargo test --workspace --exclude xtask --locked",
            "cargo test -p shuyi-core",
            "cargo test --manifest-path tools/m/Cargo.toml --workspace",
            "cd site/tutorial/01-new && cargo test --workspace",
            "cargo check --workspace",
            "|\n          cargo test --workspace \\\n            --exclude xtask --locked",
        ] {
            assert_eq!(rule_5(&testing(run)), Vec::<String>::new(), "{run}");
        }
    }

    #[test]
    fn a_workflow_held_to_the_rule_passes() {
        assert_eq!(
            errors(&workflow(CONCURRENCY, CODE_IF, "test")),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_workflow_with_no_reuse_job_is_not_held_to_it() {
        let text = "on: push\nconcurrency:\n  group: ci-${{ github.ref }}\njobs:\n  a:\n    runs-on: x\n    steps: []\n";
        assert_eq!(errors(text), Vec::<String>::new());
    }

    #[test]
    fn a_concurrency_group_shared_by_a_pull_requests_runs_fails() {
        let shared = "concurrency:\n  group: ci-${{ github.ref }}\n  cancel-in-progress: true\n";
        let found = errors(&workflow(shared, CODE_IF, "test"));
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].contains("doesn't name `github.run_id`"),
            "{found:?}"
        );
        let found = errors(&workflow("", CODE_IF, "test"));
        assert!(found[0].contains("(none)"), "{found:?}");
    }

    #[test]
    fn a_job_that_skips_unlisted_fails() {
        let found = errors(&workflow(CONCURRENCY, CODE_IF, "''"));
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].contains(
                "job `test` skips on a reuse, but the `reuse` job's JOBS doesn't list `test`"
            ),
            "{found:?}"
        );
    }

    #[test]
    fn a_listed_job_that_runs_on_a_reuse_fails() {
        // `!= 'true'` runs on a reuse: no skipping term.
        let found = errors(&workflow(
            CONCURRENCY,
            "needs.changes.outputs.code != 'true'",
            "test",
        ));
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].contains("lists `test`, but job `test` runs on a reuse too"),
            "{found:?}"
        );
    }

    #[test]
    fn a_stale_name_in_the_list_fails() {
        let found = errors(&workflow(CONCURRENCY, CODE_IF, "test gone"));
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].contains("lists `gone`, which is no job `ci-result` needs"),
            "{found:?}"
        );
    }

    #[test]
    fn a_reuse_flag_term_skips_whatever_its_spacing() {
        // A plain scalar over two lines, which YAML folds to one.
        let text = workflow(
            CONCURRENCY,
            "always() &&\n      needs.changes.outputs.reuse   == ''",
            "test",
        );
        assert_eq!(errors(&text), Vec::<String>::new());
    }

    #[test]
    fn a_compact_equality_skips_as_a_spaced_one_does() {
        let compact = "needs.changes.outputs.code=='true'";
        assert_eq!(
            errors(&workflow(CONCURRENCY, compact, "test")),
            Vec::<String>::new()
        );
        let found = errors(&workflow(CONCURRENCY, compact, "''"));
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].contains("job `test` skips on a reuse"),
            "{found:?}"
        );
        let found = errors(&workflow(CONCURRENCY, CODE_IF, "''"));
        assert!(
            found[0].contains("job `test` skips on a reuse"),
            "{found:?}"
        );
    }

    #[test]
    fn a_skip_term_in_one_or_branch_leaves_the_job_running() {
        // Every pull request runs it, reuse or not.
        let runs = "needs.changes.outputs.code == 'true' || github.event_name == 'pull_request'";
        let found = errors(&workflow(CONCURRENCY, runs, "test"));
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains("runs on a reuse too"), "{found:?}");
        assert_eq!(
            errors(&workflow(CONCURRENCY, runs, "''")),
            Vec::<String>::new()
        );
        // A push's own branch is false on every pull request.
        let push = "needs.changes.outputs.code == 'true' || github.event_name == 'push'";
        assert_eq!(
            errors(&workflow(CONCURRENCY, push, "test")),
            Vec::<String>::new()
        );
        // A term joined to the whole condition by `&&` gates it.
        let gated = "${{ !cancelled() && (needs.changes.outputs.code == 'true') }}";
        assert_eq!(
            errors(&workflow(CONCURRENCY, gated, "test")),
            Vec::<String>::new()
        );
    }

    #[test]
    fn crates_keeps_its_value_on_a_reuse_so_its_job_runs() {
        let crates = "needs.changes.outputs.crates == 'true'";
        let found = errors(&workflow(CONCURRENCY, crates, "test"));
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains("runs on a reuse too"), "{found:?}");
    }

    #[test]
    fn a_wait_step_without_jobs_fails_and_the_concurrency_is_still_checked() {
        let shared = "concurrency:\n  group: ci-${{ github.ref }}\n";
        let text =
            workflow(shared, CODE_IF, "test").replace("        env:\n          JOBS: test\n", "");
        assert!(!text.contains("JOBS"), "{text}");
        let found = errors(&text);
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(
            found
                .iter()
                .any(|e| e.contains("doesn't name `github.run_id`")),
            "{found:?}"
        );
        assert!(
            found.iter().any(|e| e.contains("sets no `env.JOBS`")),
            "{found:?}"
        );
    }
}
