//! The CI jobs' ledger, `tools/ci-jobs.ron` (ticket 3593, ADR-0188): each
//! job of `.github/workflows/ci.yml`, the median time it holds a runner, and,
//! for a short one, why it stands alone.
//!
//! The account runs a fixed number of jobs at once, and most of CI's jobs
//! start together, right after `changes`. A job whose work takes seconds
//! still takes a runner, and pays the runner's setup, at that moment. So a
//! job under [`SHORT`] seconds is a step of a host job with the same
//! `needs` (`lint` for a check that builds nothing, `checks` for one that
//! builds the workspace), unless its row says why it can't be: another
//! runner, another token, a reusable workflow's contract, a result job.
//!
//! - `ci-jobs --check` fails a job with no row, a row with no job, and a
//!   short job without a reason. A new job has no measured time yet: its
//!   row holds the time expected of it, and `--measure` replaces it.
//!   It also fails a `concurrency` of `ci.yml`, or of a workflow it calls,
//!   that could cancel or replace a run that isn't a pull request's
//!   (ticket 3905, [`concurrency_errors`]): every push to `main` gets a
//!   verdict of its own.
//! - `ci-jobs --measure [--runs N] [--branch B]` reads the last N completed
//!   CI runs on pull requests (of branch B), through `gh`, and writes each
//!   job's median back, keeping the reasons.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::Path;
use std::process::Command;

use serde::Deserialize;
use serde_norway::Value;

/// The ledger, from the repository's root.
pub const LEDGER: &str = "tools/ci-jobs.ron";

/// The workflow it covers, from the repository's root.
const CI_YML: &str = ".github/workflows/ci.yml";

/// Under this many seconds, a job is short: a step of a host job, or alone
/// for a reason.
pub const SHORT: u32 = 90;

/// How many runs `--measure` reads by default.
const DEFAULT_RUNS: usize = 20;

/// The ledger's header, kept above what `--measure` writes.
const HEADER: &str = "\
// The CI jobs' ledger (ticket 3593, ADR-0188): each job of
// .github/workflows/ci.yml and the seconds it holds a runner (the median, over
// the runs measured, of its longest leg in each). `cargo xtask ci-jobs`
// (crates/xtask/src/ci_jobs.rs) reads it.
//
// - A job under 90 seconds is a step of a host job with the same `needs`:
//   `lint` for a check that builds nothing, `checks` for one that builds the
//   workspace. One that can't be gives its reason in `alone`: another runner,
//   another token, a reusable workflow's contract, a result job.
// - A new job's row holds the time expected of it until it has run;
//   `cargo xtask ci-jobs --measure` writes the measured times, keeping the
//   reasons, and `--check` (the `tickets` job) holds ci.yml to this file.
// - `macos_per_pr`: the most macOS runners a pull request's run may start
//   (ticket 4202), which `cargo xtask check-workflows` holds ci.yml to.
";

/// `tools/ci-jobs.ron`.
#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Ledger {
    /// The day the times were measured, `YYYY-MM-DD`.
    pub measured: String,
    /// How many runs they were measured over.
    pub runs: u32,
    /// The most macOS runners a pull request's run may start (ticket 4202):
    /// `cargo xtask check-workflows`' rule 6 holds `ci.yml` to it.
    #[serde(default)]
    pub macos_per_pr: Option<u32>,
    /// Each job of `ci.yml`, by its key.
    pub jobs: BTreeMap<String, Row>,
}

/// One job's row.
#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Row {
    /// The seconds it holds a runner.
    pub seconds: u32,
    /// Why it stands alone, though short.
    #[serde(default)]
    pub alone: Option<String>,
}

/// Parses the ledger's text.
pub fn parse(text: &str) -> Result<Ledger, String> {
    ron::from_str(text).map_err(|e| format!("{LEDGER}: {e}"))
}

/// The ledger's text, as `--measure` writes it.
pub fn render(ledger: &Ledger) -> String {
    let mut out = String::from(HEADER);
    out.push_str("(\n");
    let _ = writeln!(out, "    measured: {:?},", ledger.measured);
    let _ = writeln!(out, "    runs: {},", ledger.runs);
    if let Some(most) = ledger.macos_per_pr {
        let _ = writeln!(out, "    macos_per_pr: Some({most}),");
    }
    out.push_str("    jobs: {\n");
    for (job, row) in &ledger.jobs {
        match &row.alone {
            Some(why) => {
                let _ = writeln!(
                    out,
                    "        {job:?}: (seconds: {}, alone: Some({why:?})),",
                    row.seconds
                );
            }
            None => {
                let _ = writeln!(out, "        {job:?}: (seconds: {}),", row.seconds);
            }
        }
    }
    out.push_str("    },\n)\n");
    out
}

/// The keys of `ci.yml`'s `jobs`.
pub fn ci_job_keys(ci_yml: &str) -> Result<Vec<String>, String> {
    let yaml: Value = serde_norway::from_str(ci_yml).map_err(|e| format!("{CI_YML}: {e}"))?;
    let jobs = yaml["jobs"]
        .as_mapping()
        .ok_or_else(|| format!("{CI_YML}: no `jobs` mapping"))?;
    jobs.keys()
        .map(|key| {
            key.as_str()
                .map(str::to_owned)
                .ok_or_else(|| format!("{CI_YML}: a job's key isn't text"))
        })
        .collect()
}

/// What `ci.yml`'s jobs and the ledger disagree on: a job with no row, a row
/// with no job, a short job without a reason.
pub fn check(ci_yml: &str, ledger: &Ledger) -> Vec<String> {
    let keys = match ci_job_keys(ci_yml) {
        Ok(keys) => keys,
        Err(error) => return vec![error],
    };
    let mut errors = Vec::new();
    for key in &keys {
        match ledger.jobs.get(key) {
            None => errors.push(format!(
                "{CI_YML}'s job `{key}` has no row in {LEDGER}: add `\"{key}\": (seconds: <the \
                 seconds expected of it>)`. A job expected under {SHORT} seconds is a step of \
                 `lint` (it builds nothing) or `checks` (it builds the workspace) instead \
                 (ADR-0188); `cargo xtask ci-jobs --measure` writes its time once it has run"
            )),
            Some(row) if row.seconds < SHORT && row.alone.is_none() => errors.push(format!(
                "{CI_YML}'s job `{key}` holds a runner {} seconds, under {SHORT}: make it a step \
                 of `lint` (it builds nothing) or `checks` (it builds the workspace), or say in \
                 its row of {LEDGER} why it stands alone (`alone: Some(\"...\")`, ADR-0188)",
                row.seconds
            )),
            Some(_) => {}
        }
    }
    for job in ledger.jobs.keys() {
        if !keys.contains(job) {
            errors.push(format!("{LEDGER}'s row `{job}` names no job of {CI_YML}"));
        }
    }
    errors
}

/// The `cancel-in-progress` a CI workflow may hold besides `false`: it
/// cancels only a pull request's run.
const CANCEL_ON_PR: &str = "github.event_name == 'pull_request'";

/// The keys a pull request's runs may share a group by: each is a value no
/// run id takes (`refs/pull/<n>/merge`), or the run's own id. A branch name
/// (`github.head_ref`) or a number (`github.event.number`) could equal a
/// run id, and is refused.
const PR_KEYS: [&str; 2] = ["github.ref", "github.run_id"];

/// What one `concurrency` of a CI workflow gets wrong (ticket 3905): in
/// `workflow`, at the top (`job` is `None`) or in a job, `concurrency` is
/// the value under that key.
///
/// The group must hold `github.run_id` for every event but a pull request:
/// a group holds one running and one pending run, and a newer pending run
/// replaces the older one even with `cancel-in-progress: false`, so a
/// shared group drops a push to `main` either way. Each `${{ }}` of the
/// group is `github.run_id`, `github.workflow` (one value in a run), or
/// `github.event_name == 'pull_request' && <a pull request's key> ||
/// github.run_id`; and one of them names `github.run_id`. A pull request's
/// key is one of [`PR_KEYS`]: `github.ref` is `refs/pull/<n>/merge` there,
/// which no run id (a number) can equal, so a pull request's group never
/// holds another event's run, and its cancel never reaches one.
/// `cancel-in-progress` is `false` (or absent) or exactly
/// `${{ github.event_name == 'pull_request' }}`, with no text around it.
fn one_concurrency_errors(workflow: &str, job: Option<&str>, concurrency: &Value) -> Vec<String> {
    let place = job.map_or_else(
        || format!("{workflow}'s `concurrency`"),
        |job| format!("{workflow}'s job `{job}`'s `concurrency`"),
    );
    let (group, cancel) = match concurrency {
        Value::String(group) => (Some(group.as_str()), None),
        Value::Mapping(map) => (
            map.get("group").and_then(Value::as_str),
            map.get("cancel-in-progress"),
        ),
        _ => (None, None),
    };
    let mut errors = Vec::new();
    let why = "a push to `main` must never cancel or replace another push's run (ticket 3905)";
    match group {
        Some(group) if group_is_per_run(group) => {}
        Some(group) => errors.push(format!(
            "{place}: its group `{group}` is shared by the runs of an event that isn't a pull \
             request, and a newer run cancels or replaces the older one even with \
             `cancel-in-progress: false`: key it on `github.run_id`, as \
             `<prefix>-${{{{ github.event_name == 'pull_request' && github.ref || \
             github.run_id }}}}` or `<prefix>-${{{{ github.run_id }}}}`; {why}"
        )),
        None => errors.push(format!("{place}: no `group` to read; {why}")),
    }
    let cancel_ok = match cancel {
        None | Some(Value::Bool(false)) => true,
        Some(Value::String(text)) => {
            let whole = text.trim();
            whole == "false"
                || (whole.starts_with("${{")
                    && whole.ends_with("}}")
                    && expressions(whole).is_some_and(|e| e == [CANCEL_ON_PR]))
        }
        Some(_) => false,
    };
    if !cancel_ok {
        errors.push(format!(
            "{place}: `cancel-in-progress` is `false` or `${{{{ {CANCEL_ON_PR} }}}}`, never one \
             that cancels a run of another event; {why}"
        ));
    }
    errors
}

/// The `${{ }}` expressions of `text`, whitespace collapsed, or `None` when
/// one isn't closed.
fn expressions(text: &str) -> Option<Vec<String>> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("${{") {
        let after = &rest[start + 3..];
        let end = after.find("}}")?;
        found.push(
            after[..end]
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" "),
        );
        rest = &after[end + 2..];
    }
    Some(found)
}

/// Whether a concurrency group is one run's own for every event but a pull
/// request ([`one_concurrency_errors`] says the forms).
fn group_is_per_run(group: &str) -> bool {
    let Some(parts) = expressions(group) else {
        return false;
    };
    let pr_or_run = format!("{CANCEL_ON_PR} && ");
    let per_run = |e: &str| {
        e == "github.run_id"
            || e.strip_prefix(&pr_or_run)
                .and_then(|rest| rest.strip_suffix(" || github.run_id"))
                .is_some_and(|key| PR_KEYS.contains(&key))
    };
    parts.iter().any(|e| per_run(e)) && parts.iter().all(|e| per_run(e) || e == "github.workflow")
}

/// What `workflow`'s `concurrency` blocks get wrong, the top-level one and
/// each job's (ticket 3905). A workflow or job with none passes.
pub fn concurrency_errors(workflow: &str, text: &str) -> Vec<String> {
    let yaml: Value = match serde_norway::from_str(text) {
        Ok(yaml) => yaml,
        Err(e) => return vec![format!("{workflow}: {e}")],
    };
    let mut errors = Vec::new();
    if let Some(concurrency) = yaml.get("concurrency") {
        errors.extend(one_concurrency_errors(workflow, None, concurrency));
    }
    for (key, job) in yaml["jobs"].as_mapping().into_iter().flatten() {
        if let Some(concurrency) = job.get("concurrency") {
            let key = key.as_str().unwrap_or("?");
            errors.extend(one_concurrency_errors(workflow, Some(key), concurrency));
        }
    }
    errors
}

/// The workflows of this repository a workflow's jobs call
/// (`uses: ./.github/workflows/<file>`), as paths from the root.
fn called_workflows(text: &str) -> Vec<String> {
    let Ok(yaml) = serde_norway::from_str::<Value>(text) else {
        return Vec::new();
    };
    yaml["jobs"]
        .as_mapping()
        .into_iter()
        .flatten()
        .filter_map(|(_, job)| job.get("uses")?.as_str())
        .filter_map(|uses| uses.strip_prefix("./"))
        .filter(|path| path.starts_with(".github/workflows/"))
        .map(str::to_owned)
        .collect()
}

/// [`concurrency_errors`] over `ci.yml` and every workflow it calls, and
/// the ones those call.
fn ci_concurrency_errors(root: &Path, ci_yml: &str) -> Vec<String> {
    let mut errors = concurrency_errors(CI_YML, ci_yml);
    let mut seen = vec![CI_YML.to_owned()];
    let mut queue = called_workflows(ci_yml);
    while let Some(path) = queue.pop() {
        if seen.contains(&path) {
            continue;
        }
        match std::fs::read_to_string(root.join(&path)) {
            Ok(text) => {
                errors.extend(concurrency_errors(&path, &text));
                queue.extend(called_workflows(&text));
            }
            Err(e) => errors.push(format!("{path}, called by CI: {e}")),
        }
        seen.push(path);
    }
    errors
}

/// The `ci.yml` key a job's name in the jobs API belongs to: the caller's
/// name of a reusable workflow's job (`fuzz / fuzz (pack)`), without a
/// matrix leg's values (`tutorial (1/2)`).
pub fn key_of(name: &str) -> &str {
    let caller = name.split_once(" / ").map_or(name, |(caller, _)| caller);
    caller
        .split_once(" (")
        .map_or(caller, |(key, _)| key)
        .trim()
}

/// Each key's seconds from runs of `(job name, seconds)`: the median, over
/// the runs a key ran in, of its longest leg in each.
pub fn medians(runs: &[Vec<(String, u32)>]) -> BTreeMap<String, u32> {
    let mut per_key: BTreeMap<String, Vec<u32>> = BTreeMap::new();
    for run in runs {
        let mut longest: BTreeMap<&str, u32> = BTreeMap::new();
        for (name, seconds) in run {
            let entry = longest.entry(key_of(name)).or_default();
            *entry = (*entry).max(*seconds);
        }
        for (key, seconds) in longest {
            per_key.entry(key.to_owned()).or_default().push(seconds);
        }
    }
    per_key
        .into_iter()
        .map(|(key, mut times)| {
            times.sort_unstable();
            let mid = times.len() / 2;
            let median = if times.len() % 2 == 0 {
                (times[mid - 1] + times[mid]).div_ceil(2)
            } else {
                times[mid]
            };
            (key, median)
        })
        .collect()
}

/// The ledger with the measured times put in: a job of `ci.yml` measured
/// takes its median, one not measured keeps its row, a row of no job goes,
/// and every reason stays.
pub fn merge(
    old: &Ledger,
    keys: &[String],
    measured: &BTreeMap<String, u32>,
    day: &str,
    runs: u32,
) -> Ledger {
    let jobs = keys
        .iter()
        .filter_map(|key| {
            let alone = old.jobs.get(key).and_then(|row| row.alone.clone());
            let seconds = measured
                .get(key)
                .copied()
                .or_else(|| old.jobs.get(key).map(|row| row.seconds))?;
            Some((key.clone(), Row { seconds, alone }))
        })
        .collect();
    Ledger {
        measured: day.to_owned(),
        runs,
        macos_per_pr: old.macos_per_pr,
        jobs,
    }
}

/// What `ci-jobs` was asked to do.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    /// `--check`.
    Check,
    /// `--measure`: the last `runs` runs, of `branch` if given.
    Measure { runs: usize, branch: Option<String> },
}

/// The command's arguments, after `ci-jobs`.
pub(crate) fn parse_args(args: &[String]) -> Result<Mode, String> {
    match args.first().map(String::as_str) {
        Some("--check") if args.len() == 1 => Ok(Mode::Check),
        Some("--measure") => {
            let mut runs = DEFAULT_RUNS;
            let mut branch = None;
            let mut rest = args[1..].iter();
            while let Some(flag) = rest.next() {
                match (flag.as_str(), rest.next()) {
                    ("--runs", Some(n)) => {
                        runs = n
                            .parse()
                            .ok()
                            .filter(|&n| n > 0)
                            .ok_or_else(|| format!("--runs: `{n}` isn't a count of runs"))?;
                    }
                    ("--branch", Some(b)) => branch = Some(b.clone()),
                    _ => {
                        return Err(format!(
                            "--measure reads --runs N and --branch B, not `{flag}`"
                        ));
                    }
                }
            }
            Ok(Mode::Measure { runs, branch })
        }
        _ => Err("needs --check or --measure".into()),
    }
}

/// `gh` as `--measure` calls it: its arguments in, its standard output out.
type Gh<'a> = dyn Fn(&[&str]) -> Result<String, String> + 'a;

/// `cargo xtask ci-jobs (--check | --measure [--runs N] [--branch B])`.
pub fn run(root: &Path, args: &[String]) -> Result<(), Vec<String>> {
    let said = run_with(root, args, &|args: &[&str]| gh(root, args))?;
    if let Some(said) = said {
        let _ = writeln!(std::io::stdout().lock(), "{said}");
    }
    Ok(())
}

/// [`run`] with `gh` given, and what it has to say instead of printing it.
fn run_with(root: &Path, args: &[String], gh: &Gh) -> Result<Option<String>, Vec<String>> {
    let mode = parse_args(args).map_err(|e| vec![e])?;
    let read = |path: &str| {
        std::fs::read_to_string(root.join(path)).map_err(|e| vec![format!("{path}: {e}")])
    };
    let ci_yml = read(CI_YML)?;
    let ledger = parse(&read(LEDGER)?).map_err(|e| vec![e])?;
    let (ledger, said) = match mode {
        Mode::Check => (ledger, None),
        Mode::Measure { runs, branch } => {
            let measured = measure(gh, runs, branch.as_deref()).map_err(|e| vec![e])?;
            let keys = ci_job_keys(&ci_yml).map_err(|e| vec![e])?;
            let count = u32::try_from(measured.runs).unwrap_or(u32::MAX);
            let new = merge(&ledger, &keys, &measured.seconds, &measured.day, count);
            std::fs::write(root.join(LEDGER), render(&new))
                .map_err(|e| vec![format!("{LEDGER}: {e}")])?;
            let said = format!("{LEDGER}: {} jobs over {count} runs", new.jobs.len());
            (new, Some(said))
        }
    };
    let mut errors = check(&ci_yml, &ledger);
    errors.extend(ci_concurrency_errors(root, &ci_yml));
    if errors.is_empty() {
        Ok(said)
    } else {
        Err(errors)
    }
}

/// Runs `gh` in `root`, giving its standard output.
fn gh(root: &Path, args: &[&str]) -> Result<String, String> {
    let output = Command::new("gh")
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|e| format!("`gh` is not available ({e})"))?;
    if !output.status.success() {
        return Err(format!(
            "`gh {}` failed ({})",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// How many times `--measure` asks `gh` before giving up: the API answers
/// a 502 now and then, and one shouldn't lose a read of twenty runs.
const TRIES: usize = 3;

/// `gh(args)`, asked again on a failure, up to [`TRIES`] times in all.
fn retried(gh: &Gh, args: &[&str]) -> Result<String, String> {
    let mut last = Err(String::new());
    for _ in 0..TRIES {
        last = gh(args);
        if last.is_ok() {
            break;
        }
    }
    last
}

/// What `--measure` read.
#[derive(Debug, PartialEq, Eq)]
struct Measured {
    /// How many runs.
    runs: usize,
    /// The day of the newest, `YYYY-MM-DD`.
    day: String,
    /// Each key's seconds ([`medians`]).
    seconds: BTreeMap<String, u32>,
}

/// The query of CI's completed runs on pull requests (of `branch`).
fn runs_query(branch: Option<&str>) -> String {
    let mut query =
        "repos/{owner}/{repo}/actions/workflows/ci.yml/runs?event=pull_request&status=completed&per_page=100"
            .to_owned();
    if let Some(branch) = branch {
        let _ = write!(query, "&branch={branch}");
    }
    query
}

/// The last `count` completed CI runs on pull requests that passed or
/// failed (of `branch`), and each one's jobs that ran with their seconds.
fn measure(gh: &Gh, count: usize, branch: Option<&str>) -> Result<Measured, String> {
    let query = runs_query(branch);
    let ids = retried(
        gh,
        &[
            "api",
            &query,
            "--jq",
            ".workflow_runs[] | select(.conclusion == \"success\" or .conclusion == \"failure\") | \"\\(.id) \\(.created_at)\"",
        ],
    )?;
    let ids: Vec<(&str, &str)> = ids
        .lines()
        .filter_map(|line| line.split_once(' '))
        .take(count)
        .collect();
    let Some((_, newest)) = ids.first() else {
        return Err("no completed CI run on a pull request to measure".into());
    };
    let day = newest.get(..10).unwrap_or(newest).to_owned();
    let mut runs = Vec::new();
    for (id, _) in &ids {
        let jobs = retried(
            gh,
            &[
                "api",
                "--paginate",
                &format!("repos/{{owner}}/{{repo}}/actions/runs/{id}/jobs?per_page=100"),
                "--jq",
                ".jobs[] | select(.conclusion != \"skipped\" and .started_at != null and .completed_at != null) | \"\\(.name)\\t\\((.completed_at | fromdateiso8601) - (.started_at | fromdateiso8601))\"",
            ],
        )?;
        runs.push(parse_jobs(&jobs));
    }
    Ok(Measured {
        runs: ids.len(),
        day,
        seconds: medians(&runs),
    })
}

/// `name<TAB>seconds` lines into pairs; a line that isn't one is skipped.
fn parse_jobs(text: &str) -> Vec<(String, u32)> {
    text.lines()
        .filter_map(|line| {
            let (name, seconds) = line.rsplit_once('\t')?;
            Some((name.to_owned(), seconds.trim().parse().ok()?))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ledger(rows: &[(&str, u32, Option<&str>)]) -> Ledger {
        Ledger {
            measured: "2026-12-01".into(),
            runs: 3,
            macos_per_pr: None,
            jobs: rows
                .iter()
                .map(|(job, seconds, alone)| {
                    (
                        (*job).to_owned(),
                        Row {
                            seconds: *seconds,
                            alone: alone.map(str::to_owned),
                        },
                    )
                })
                .collect(),
        }
    }

    const CI: &str = "jobs:\n  changes:\n    uses: ./x.yml\n  lint:\n    runs-on: ubuntu-latest\n  test:\n    runs-on: ubuntu-latest\n";

    #[test]
    fn a_ledger_that_covers_every_job_passes() {
        let ok = ledger(&[
            ("changes", 7, Some("the classifier")),
            ("lint", 110, None),
            ("test", 600, None),
        ]);
        assert_eq!(check(CI, &ok), Vec::<String>::new());
    }

    #[test]
    fn a_job_with_no_row_fails() {
        let missing = ledger(&[("changes", 7, Some("the classifier")), ("lint", 110, None)]);
        let errors = check(CI, &missing);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("job `test` has no row"), "{}", errors[0]);
    }

    #[test]
    fn a_row_with_no_job_fails() {
        let extra = ledger(&[
            ("changes", 7, Some("the classifier")),
            ("lint", 110, None),
            ("test", 600, None),
            ("fmt", 18, Some("x")),
        ]);
        let errors = check(CI, &extra);
        assert_eq!(
            errors,
            [format!("{LEDGER}'s row `fmt` names no job of {CI_YML}")]
        );
    }

    #[test]
    fn a_short_job_without_a_reason_fails_and_names_the_hosts() {
        let short = ledger(&[
            ("changes", 7, None),
            ("lint", 110, None),
            ("test", 600, None),
        ]);
        let errors = check(CI, &short);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(
            errors[0].contains("`changes` holds a runner 7 seconds"),
            "{}",
            errors[0]
        );
        assert!(errors[0].contains("`lint`") && errors[0].contains("`checks`"));
    }

    #[test]
    fn the_threshold_is_exclusive() {
        let at = ledger(&[
            ("changes", 7, Some("the classifier")),
            ("lint", SHORT, None),
            ("test", SHORT - 1, None),
        ]);
        let errors = check(CI, &at);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("`test`"), "{}", errors[0]);
    }

    #[test]
    fn a_name_maps_to_its_key() {
        assert_eq!(key_of("tutorial (1/2)"), "tutorial");
        assert_eq!(key_of("fuzz / fuzz (pack)"), "fuzz");
        assert_eq!(key_of("export (windows) / export (windows)"), "export");
        assert_eq!(key_of("export-web / export (web)"), "export-web");
        assert_eq!(key_of("changes / detect"), "changes");
        assert_eq!(key_of("ci-result"), "ci-result");
    }

    #[test]
    fn a_key_takes_the_median_of_its_longest_leg() {
        let runs = vec![
            vec![
                ("tutorial (1/2)".into(), 300),
                ("tutorial (2/2)".into(), 500),
            ],
            vec![
                ("tutorial (1/2)".into(), 400),
                ("tutorial (2/2)".into(), 350),
            ],
            vec![("tutorial (1/2)".into(), 600), ("lint".into(), 100)],
        ];
        let got = medians(&runs);
        assert_eq!(got["tutorial"], 500);
        assert_eq!(got["lint"], 100);
        let even = medians(&[vec![("x".into(), 10)], vec![("x".into(), 21)]]);
        assert_eq!(even["x"], 16);
    }

    #[test]
    fn a_measure_keeps_the_reasons_and_drops_gone_jobs() {
        let old = ledger(&[
            ("changes", 7, Some("the classifier")),
            ("fmt", 18, None),
            ("test", 600, None),
        ]);
        let keys = ["changes".to_owned(), "lint".to_owned(), "test".to_owned()];
        let measured = BTreeMap::from([("changes".to_owned(), 8), ("lint".to_owned(), 105)]);
        let new = merge(&old, &keys, &measured, "2026-12-02", 5);
        assert_eq!(
            new,
            Ledger {
                measured: "2026-12-02".into(),
                runs: 5,
                ..ledger(&[
                    ("changes", 8, Some("the classifier")),
                    ("lint", 105, None),
                    ("test", 600, None),
                ])
            }
        );
    }

    #[test]
    fn the_rendered_ledger_reads_back() {
        let one = ledger(&[
            ("changes", 7, Some("the \"classifier\"")),
            ("test", 600, None),
        ]);
        assert_eq!(parse(&render(&one)).unwrap(), one);
    }

    #[test]
    fn job_lines_parse() {
        assert_eq!(
            parse_jobs("fuzz / fuzz (pack)\t331\nbad line\nlint\t\n"),
            [("fuzz / fuzz (pack)".to_owned(), 331)]
        );
    }

    fn args(words: &[&str]) -> Vec<String> {
        words.iter().map(|w| (*w).to_owned()).collect()
    }

    #[test]
    fn the_arguments_parse() {
        assert_eq!(parse_args(&args(&["--check"])), Ok(Mode::Check));
        assert_eq!(
            parse_args(&args(&["--measure"])),
            Ok(Mode::Measure {
                runs: DEFAULT_RUNS,
                branch: None
            })
        );
        assert_eq!(
            parse_args(&args(&["--measure", "--runs", "5", "--branch", "t1-x"])),
            Ok(Mode::Measure {
                runs: 5,
                branch: Some("t1-x".into())
            })
        );
        for bad in [
            &["--measure", "--runs", "many"][..],
            &["--measure", "--runs", "0"],
            &["--measure", "--runs"],
            &["--measure", "--shiny", "1"],
            &["--check", "--runs", "1"],
            &[],
        ] {
            assert!(parse_args(&args(bad)).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn the_runs_query_names_the_branch() {
        assert!(runs_query(None).ends_with("per_page=100"));
        assert!(runs_query(Some("t1-x")).ends_with("per_page=100&branch=t1-x"));
    }

    /// A `gh` that answers the runs query with two runs and each run's jobs.
    fn fake_gh(args: &[&str]) -> Result<String, String> {
        match args {
            ["api", query, "--jq", _] if query.contains("/runs?") => {
                Ok("2 2026-12-02T10:00:00Z\n1 2026-12-01T10:00:00Z\n".into())
            }
            ["api", "--paginate", path, "--jq", _] if path.contains("/runs/2/") => {
                Ok("lint\t100\ntest (ubuntu-latest)\t600\ntest (macos-latest)\t800\n".into())
            }
            ["api", "--paginate", path, "--jq", _] if path.contains("/runs/1/") => {
                Ok("lint\t120\ntest (ubuntu-latest)\t700\n".into())
            }
            _ => Err(format!("unexpected {args:?}")),
        }
    }

    #[test]
    fn a_measure_reads_the_runs_and_their_jobs() {
        let got = measure(&fake_gh, 20, None).unwrap();
        assert_eq!(
            got,
            Measured {
                runs: 2,
                day: "2026-12-02".into(),
                seconds: BTreeMap::from([("lint".into(), 110), ("test".into(), 750)]),
            }
        );
        let one = measure(&fake_gh, 1, None).unwrap();
        assert_eq!((one.runs, one.seconds["test"]), (1, 800));
        let none = |_: &[&str]| Ok(String::new());
        assert!(measure(&none, 20, None).is_err());
        let broken = |_: &[&str]| Err("gh: no".to_owned());
        assert_eq!(measure(&broken, 20, None), Err("gh: no".into()));
    }

    #[test]
    fn a_failed_gh_call_is_asked_again_up_to_three_times() {
        let calls = std::cell::Cell::new(0);
        let flaky = |_: &[&str]| {
            calls.set(calls.get() + 1);
            if calls.get() < TRIES {
                Err("502".to_owned())
            } else {
                Ok("ok".to_owned())
            }
        };
        assert_eq!(retried(&flaky, &[]), Ok("ok".into()));
        assert_eq!(calls.get(), TRIES);
        calls.set(0);
        let down = |_: &[&str]| {
            calls.set(calls.get() + 1);
            Err::<String, _>("502".to_owned())
        };
        assert_eq!(retried(&down, &[]), Err("502".into()));
        assert_eq!(calls.get(), TRIES);
    }

    /// A repository root of its own, with `ci.yml` and the ledger written.
    fn root(name: &str, ledger: &str) -> std::path::PathBuf {
        let root =
            std::env::temp_dir().join(format!("xtask-ci-jobs-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join(".github/workflows")).unwrap();
        std::fs::create_dir_all(root.join("tools")).unwrap();
        std::fs::write(
            root.join(CI_YML),
            "jobs:\n  lint:\n    runs-on: ubuntu-latest\n  test:\n    runs-on: ubuntu-latest\n",
        )
        .unwrap();
        std::fs::write(root.join(LEDGER), ledger).unwrap();
        root
    }

    #[test]
    fn the_command_checks_and_measures_a_repository() {
        let good = render(&ledger(&[("lint", 95, None), ("test", 600, None)]));
        let dir = root("check", &good);
        assert_eq!(run_with(&dir, &args(&["--check"]), &fake_gh), Ok(None));
        assert!(run_with(&dir, &args(&["--nope"]), &fake_gh).is_err());

        // An old row goes, the times are measured, and a reason stays.
        let old = render(&ledger(&[
            ("lint", 95, Some("kept")),
            ("test", 600, None),
            ("fmt", 18, Some("gone")),
        ]));
        std::fs::write(dir.join(LEDGER), old).unwrap();
        assert!(run_with(&dir, &args(&["--check"]), &fake_gh).is_err());
        let said = run_with(&dir, &args(&["--measure"]), &fake_gh).unwrap();
        assert_eq!(
            said.as_deref(),
            Some("tools/ci-jobs.ron: 2 jobs over 2 runs")
        );
        let written = parse(&std::fs::read_to_string(dir.join(LEDGER)).unwrap()).unwrap();
        assert_eq!(
            written,
            Ledger {
                measured: "2026-12-02".into(),
                runs: 2,
                ..ledger(&[("lint", 110, Some("kept")), ("test", 750, None)])
            }
        );

        // A short job without a reason fails the measure's own check.
        std::fs::write(dir.join(LEDGER), good).unwrap();
        let short = |args: &[&str]| -> Result<String, String> {
            if args[1].contains("/runs?") {
                Ok("3 2026-12-03T00:00:00Z\n".into())
            } else {
                Ok("lint\t20\ntest\t600\n".into())
            }
        };
        let errors = run_with(&dir, &args(&["--measure"]), &short).unwrap_err();
        assert!(
            errors[0].contains("`lint` holds a runner 20 seconds"),
            "{errors:?}"
        );

        // No ledger at all.
        std::fs::remove_file(dir.join(LEDGER)).unwrap();
        assert!(run_with(&dir, &args(&["--check"]), &fake_gh).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The real `ci.yml` and the real ledger agree (ADR-0188).
    #[test]
    fn ci_yml_keeps_to_the_ledger() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let ci = std::fs::read_to_string(root.join(CI_YML)).unwrap();
        let ledger = parse(&std::fs::read_to_string(root.join(LEDGER)).unwrap()).unwrap();
        let errors = check(&ci, &ledger);
        assert!(errors.is_empty(), "{errors:#?}");
    }

    /// `ci.yml` and the workflows it calls cancel or replace no run of a
    /// push to `main` (ticket 3905).
    #[test]
    fn ci_and_the_workflows_it_calls_never_cancel_a_push() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let ci = std::fs::read_to_string(root.join(CI_YML)).unwrap();
        let called = called_workflows(&ci);
        for name in ["codeql", "fuzz", "mutants", "changes"] {
            let path = format!(".github/workflows/{name}.yml");
            assert!(called.contains(&path), "{called:?}");
        }
        let errors = ci_concurrency_errors(&root, &ci);
        assert!(errors.is_empty(), "{errors:#?}");
    }

    /// A workflow whose top-level `concurrency` has `group` and `cancel`.
    fn top(group: &str, cancel: &str) -> String {
        format!(
            "on: push\nconcurrency:\n  group: {group}\n  cancel-in-progress: {cancel}\n\
             jobs:\n  a:\n    runs-on: x\n"
        )
    }

    const PER_PR: &str =
        "ci-${{ github.event_name == 'pull_request' && github.ref || github.run_id }}";
    const CANCEL_PR: &str = "${{ github.event_name == 'pull_request' }}";

    #[test]
    fn a_group_on_the_ref_fails_cancelling_or_not() {
        for cancel in ["true", "false"] {
            let errors = concurrency_errors("ci.yml", &top("ci-${{ github.ref }}", cancel));
            assert!(!errors.is_empty(), "{cancel}");
            assert!(
                errors[0].starts_with("ci.yml's `concurrency`"),
                "{errors:?}"
            );
            assert!(errors[0].contains("3905"), "{errors:?}");
        }
    }

    #[test]
    fn a_group_on_the_sha_or_a_constant_fails() {
        for group in [
            "ci-${{ github.sha }}",
            "ci",
            "ci-${{ github.event_name == 'pull_request' && github.run_id || github.ref }}",
            "ci-${{ github.run_id }}-${{ github.ref }}",
            "ci-${{ github.event_name == 'pull_request' && github.head_ref || github.run_id }}",
            "ci-${{ github.event_name == 'pull_request' && github.event.number || github.run_id }}",
        ] {
            assert!(
                !concurrency_errors("ci.yml", &top(group, "false")).is_empty(),
                "{group}"
            );
        }
    }

    #[test]
    fn the_per_run_groups_pass() {
        assert_eq!(
            concurrency_errors("ci.yml", &top(PER_PR, CANCEL_PR)),
            Vec::<String>::new()
        );
        for group in [
            "ci-${{ github.run_id }}",
            "fuzz-${{ github.workflow }}-${{ github.run_id }}",
        ] {
            assert_eq!(
                concurrency_errors("ci.yml", &top(group, "false")),
                Vec::<String>::new(),
                "{group}"
            );
        }
        let none = "on: push\njobs:\n  a:\n    runs-on: x\n";
        assert_eq!(concurrency_errors("ci.yml", none), Vec::<String>::new());
        let no_cancel = "on: push\nconcurrency:\n  group: ci-${{ github.run_id }}\njobs: {}\n";
        assert_eq!(
            concurrency_errors("ci.yml", no_cancel),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_cancel_of_another_event_fails() {
        for cancel in [
            "true",
            "${{ github.event_name != 'push' }}",
            "${{ true }}",
            "true${{ github.event_name == 'pull_request' }}",
            "${{ github.event_name == 'pull_request' }}true",
            "x ${{ github.event_name == 'pull_request' }}",
        ] {
            let errors = concurrency_errors("ci.yml", &top(PER_PR, cancel));
            assert_eq!(errors.len(), 1, "{cancel}: {errors:?}");
            assert!(errors[0].contains("cancel-in-progress"), "{errors:?}");
        }
    }

    #[test]
    fn a_jobs_concurrency_fails_naming_the_job_in_both_forms() {
        let mapping = "on: push\njobs:\n  build:\n    runs-on: x\n    concurrency:\n      \
                       group: ci-${{ github.ref }}\n      cancel-in-progress: true\n";
        let errors = concurrency_errors("ci.yml", mapping);
        assert!(
            errors.iter().all(|e| e.starts_with("ci.yml's job `build`")),
            "{errors:?}"
        );
        assert_eq!(errors.len(), 2, "{errors:?}");
        let string =
            "on: push\njobs:\n  build:\n    runs-on: x\n    concurrency: ci-${{ github.ref }}\n";
        let errors = concurrency_errors("ci.yml", string);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].starts_with("ci.yml's job `build`"), "{errors:?}");
    }

    #[test]
    fn a_called_workflow_that_cancels_on_the_ref_fails() {
        let root =
            std::env::temp_dir().join(format!("xtask-ci-jobs-called-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join(".github/workflows")).unwrap();
        let ci = format!(
            "{}  scan:\n    uses: ./.github/workflows/scan.yml\n  \
             other:\n    uses: actions/x/.github/workflows/y.yml@v1\n",
            top(PER_PR, CANCEL_PR)
        );
        std::fs::write(
            root.join(".github/workflows/scan.yml"),
            "on: workflow_call\njobs:\n  b:\n    uses: ./.github/workflows/deep.yml\n",
        )
        .unwrap();
        std::fs::write(
            root.join(".github/workflows/deep.yml"),
            top("deep-${{ github.ref }}", "true"),
        )
        .unwrap();
        let errors = ci_concurrency_errors(&root, &ci);
        assert_eq!(errors.len(), 2, "{errors:?}");
        assert!(
            errors
                .iter()
                .all(|e| e.starts_with(".github/workflows/deep.yml's `concurrency`")),
            "{errors:?}"
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}
