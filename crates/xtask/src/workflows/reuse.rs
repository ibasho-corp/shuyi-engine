//! Rule 5 of `check-workflows` (ticket 3991, ADR-0226): a workflow whose
//! `reuse` job takes code jobs' results from an earlier run
//! (`scripts/ci-reuse.sh wait`) keeps two things so.
//!
//! - **Its pull requests' runs share no concurrency group**: the group
//!   names `github.run_id`. A shared group would cancel the run a
//!   docs-only push reuses, before `changes` has looked.
//! - **The `reuse` job's `JOBS` lists exactly the jobs that skip on a
//!   reuse**, among those the result job (the one that needs `reuse`)
//!   needs. A job skips on a reuse when its `if:` holds one of
//!   [`SKIPS_ON_REUSE`]. A job that skips and isn't listed would pass with
//!   its result in the reused run never read; one listed that doesn't skip
//!   runs twice over; a name listed that is no job of the result's is stale.

use serde_norway::{Mapping, Value};

use super::{needs_of, text_of};

/// The `if:` terms that skip a job on a reuse: `changes` sets each flag to
/// `'false'` and `reuse` to the reused run's id.
pub const SKIPS_ON_REUSE: [&str; 6] = [
    "needs.changes.outputs.code == 'true'",
    "needs.changes.outputs.crates == 'true'",
    "needs.changes.outputs.sound == 'true'",
    "needs.changes.outputs.assets == 'true'",
    "needs.changes.outputs.trails_server == 'true'",
    "needs.changes.outputs.reuse == ''",
];

/// The jobs a result job needs that are neither checked nor listed: the
/// classifier, and the `reuse` job itself.
const NOT_LISTED: [&str; 2] = ["changes", "reuse"];

/// Rule 5 over a workflow (`yaml`), `display` its path.
pub fn check(display: &str, yaml: &Value, jobs: &Mapping) -> Vec<String> {
    let Some(listed) = reuse_jobs(jobs) else {
        return Vec::new();
    };
    let mut errors = Vec::new();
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
             `ci-${{{{ github.event_name == 'pull_request' && github.run_id || github.ref }}}}`",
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
        if skips && !is_listed {
            errors.push(format!(
                "{display}: job `{need}` skips on a reuse, but the `reuse` job's JOBS doesn't \
                 list `{name}`: a reuse would pass without reading its result in the reused run"
            ));
        } else if !skips && is_listed {
            errors.push(format!(
                "{display}: the `reuse` job's JOBS lists `{name}`, but job `{need}` runs on a \
                 reuse too (its `if:` holds none of {}): take it off the list, or skip it on a reuse",
                SKIPS_ON_REUSE.map(|term| format!("`{term}`")).join(", ")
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

/// The `JOBS` of the `reuse` job's step that runs `ci-reuse.sh wait`; none
/// when the workflow has no such step.
fn reuse_jobs(jobs: &Mapping) -> Option<Vec<String>> {
    let steps = jobs.get("reuse")?.get("steps")?.as_sequence()?;
    let step = steps.iter().find(|step| {
        step.get("run")
            .and_then(Value::as_str)
            .is_some_and(|run| run.contains("ci-reuse.sh wait"))
    })?;
    let list = step.get("env")?.get("JOBS").and_then(text_of)?;
    Some(list.split_whitespace().map(str::to_owned).collect())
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

/// Whether a job's `if:` holds one of [`SKIPS_ON_REUSE`], spaces aside.
fn skips_on_reuse(job: &Value) -> bool {
    let condition = job.get("if").and_then(text_of).unwrap_or_default();
    let condition = condition.split_whitespace().collect::<Vec<_>>().join(" ");
    SKIPS_ON_REUSE.iter().any(|term| condition.contains(term))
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
        let listed = super::reuse_jobs(jobs).expect("ci.yml's `reuse` job and its JOBS");
        assert!(listed.len() > 20, "{listed:?}");
        assert_eq!(
            super::check(".github/workflows/ci.yml", &yaml, jobs),
            Vec::<String>::new()
        );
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
}
