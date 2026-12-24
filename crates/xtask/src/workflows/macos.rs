//! Rule 6 of `check-workflows` (ticket 4202): a pull request starts at most
//! `macos_per_pr` macOS runners (`tools/ci-jobs.ron`). macOS runners are
//! few, and their queue was the tail of the slowest pull requests' runs.
//!
//! It reads `ci.yml` and every workflow it calls (`uses: ./…`), as on a
//! `pull_request`: each job's `if:`, its matrix (`include` and `exclude`
//! too) and its `runs-on:`, and a called workflow's jobs with the inputs
//! the call passes (or their defaults). A runner is a macOS one when its
//! label starts with `macos`.
//!
//! What the classifier (`changes`) or any other job will output, the file
//! can't tell. So each output a job that may start a macOS runner reads,
//! `needs.<job>.outputs.<name>`, takes each of `'true'`, `'false'` and
//! `''` in turn, together, and the rule takes the most runners any choice
//! starts: two jobs whose conditions exclude each other count as one. Any
//! other `if:` it can't evaluate counts as "may run", and a runner or a
//! matrix it can't evaluate, on a job that may run, fails the rule.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde_norway::{Mapping, Value};

use super::expr::{V, eval_condition, eval_yaml};
use super::text_of;

/// The workflow the rule starts from.
pub const CI_YML: &str = ".github/workflows/ci.yml";

/// How deep calls of reusable workflows go (GitHub allows ten levels).
const DEPTH: usize = 10;

/// The values each output a condition reads takes in turn.
const OUTPUT_VALUES: [&str; 3] = ["true", "false", ""];

/// At most this many outputs are tried together (3^8 choices).
const MOST_OUTPUTS: usize = 8;

/// Rule 6 over the repository at `root`: nothing when it has no `ci.yml`
/// or its ledger sets no `macos_per_pr`.
pub fn check(root: &Path) -> Vec<String> {
    let Ok(ledger) = fs::read_to_string(root.join(crate::ci_jobs::LEDGER)) else {
        return Vec::new();
    };
    let limit = match crate::ci_jobs::parse(&ledger) {
        Ok(ledger) => match ledger.macos_per_pr {
            Some(limit) => limit,
            None => return Vec::new(),
        },
        Err(e) => return vec![e],
    };
    let Ok(ci) = fs::read_to_string(root.join(CI_YML)) else {
        return Vec::new();
    };
    let load = |path: &str| fs::read_to_string(root.join(path)).ok();
    check_text(CI_YML, &ci, limit, &load)
}

/// Rule 6 over `text`, the workflow at `display`, `load` reading the
/// workflows it calls by their path from the root.
pub fn check_text(display: &str, text: &str, limit: u32, load: &Load<'_>) -> Vec<String> {
    match most_runners(text, load) {
        Err(why) => vec![format!("{display}: {why}")],
        Ok(Most { runners, outputs }) => {
            if u32::try_from(runners.len()).unwrap_or(u32::MAX) <= limit {
                return Vec::new();
            }
            let when = if outputs.is_empty() {
                String::new()
            } else {
                let parts: Vec<String> = outputs
                    .iter()
                    .map(|(name, value)| format!("{name} == '{value}'"))
                    .collect();
                format!(", when {}", parts.join(" and "))
            };
            vec![format!(
                "{display}: a pull request can start {} macOS runners ({}){when}, above \
                 `macos_per_pr: {limit}` in {} (ticket 4202): put the extra legs or jobs \
                 behind `github.event_name != 'pull_request'`, or behind conditions that \
                 exclude each other",
                runners.len(),
                runners.join(", "),
                crate::ci_jobs::LEDGER
            )]
        }
    }
}

/// Reads a workflow by its path from the root.
pub type Load<'a> = dyn Fn(&str) -> Option<String> + 'a;

/// The most macOS runners a pull request may start, and the outputs'
/// values under which it does.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Most {
    /// Each runner, `job (leg)` or `caller / job (leg)`.
    pub runners: Vec<String>,
    /// The outputs' values chosen, `needs.<job>.outputs.<name>` by name.
    pub outputs: BTreeMap<String, String>,
}

/// The most macOS runners a pull request may start in the workflow `text`.
pub fn most_runners(text: &str, load: &Load<'_>) -> Result<Most, String> {
    let yaml: Value =
        serde_norway::from_str(text).map_err(|e| format!("doesn't parse as YAML: {e}"))?;
    let jobs = yaml
        .get("jobs")
        .and_then(Value::as_mapping)
        .cloned()
        .unwrap_or_default();
    // The jobs that may start one whatever the outputs, and what they read.
    let mut capable = Mapping::new();
    let mut outputs = Vec::new();
    let unknown = BTreeMap::new();
    let scope = Scope::top(&unknown);
    for (id, job) in &jobs {
        if job_runners(&text_of(id).unwrap_or_default(), job, &scope, load, 0)
            .is_ok_and(|runners| runners.is_empty())
        {
            continue;
        }
        capable.insert(id.clone(), job.clone());
        for name in outputs_read(job) {
            if !outputs.contains(&name) {
                outputs.push(name);
            }
        }
    }
    if outputs.len() > MOST_OUTPUTS {
        return Err(format!(
            "the jobs that may start a macOS runner read {} outputs ({}), more than the {MOST_OUTPUTS} \
             the rule tries together",
            outputs.len(),
            outputs.join(", ")
        ));
    }
    let mut most = Most::default();
    let mut first = true;
    for choice in 0..3_usize.pow(u32::try_from(outputs.len()).unwrap_or(0)) {
        let mut values = BTreeMap::new();
        let mut rest = choice;
        for name in &outputs {
            values.insert(name.clone(), OUTPUT_VALUES[rest % 3].to_owned());
            rest /= 3;
        }
        let runners = runners_under(&capable, &values, load)?;
        if first || runners.len() > most.runners.len() {
            first = false;
            most = Most {
                runners,
                outputs: values,
            };
        }
    }
    if most.runners.is_empty() {
        most.outputs.clear();
    }
    Ok(most)
}

/// The macOS runners the workflow `text` starts on a pull request when the
/// outputs hold `values` (`needs.<job>.outputs.<name>` by name; an output
/// not given is unknown).
#[cfg(test)]
pub fn runners_with(
    text: &str,
    values: &BTreeMap<String, String>,
    load: &Load<'_>,
) -> Result<Vec<String>, String> {
    let yaml: Value =
        serde_norway::from_str(text).map_err(|e| format!("doesn't parse as YAML: {e}"))?;
    let jobs = yaml
        .get("jobs")
        .and_then(Value::as_mapping)
        .cloned()
        .unwrap_or_default();
    runners_under(&jobs, values, load)
}

fn runners_under(
    jobs: &Mapping,
    values: &BTreeMap<String, String>,
    load: &Load<'_>,
) -> Result<Vec<String>, String> {
    let scope = Scope::top(values);
    let mut runners = Vec::new();
    for (id, job) in jobs {
        runners.extend(job_runners(
            &text_of(id).unwrap_or_default(),
            job,
            &scope,
            load,
            0,
        )?);
    }
    Ok(runners)
}

/// The `needs.<job>.outputs.<name>` a job's text reads and only compares
/// (`==` or `!=` after each), once each. One read as data, such as a
/// runner's name or a matrix's list, stays unknown.
fn outputs_read(job: &Value) -> Vec<String> {
    let text = serde_norway::to_string(job).unwrap_or_default();
    let is_name = |c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-';
    let mut found = Vec::new();
    let mut as_data = Vec::new();
    for (at, _) in text.match_indices("needs.") {
        if text[..at]
            .chars()
            .next_back()
            .is_some_and(|c| is_name(c) || c == '.')
        {
            continue;
        }
        let rest = &text[at + "needs.".len()..];
        let job: String = rest.chars().take_while(|c| is_name(*c)).collect();
        let Some(after) = rest[job.len()..].strip_prefix(".outputs.") else {
            continue;
        };
        let output: String = after.chars().take_while(|c| is_name(*c)).collect();
        if job.is_empty() || output.is_empty() {
            continue;
        }
        let name = format!("needs.{job}.outputs.{output}");
        let next = after[output.len()..].trim_start();
        if !(next.starts_with("==") || next.starts_with("!=")) {
            as_data.push(name);
        } else if !found.contains(&name) {
            found.push(name);
        }
    }
    found.retain(|name| !as_data.contains(name));
    found
}

/// What a workflow's expressions read on a pull request.
struct Scope<'a> {
    /// The outputs' values, in the workflow `ci.yml` is; `None` in a called
    /// one, whose own jobs' outputs are unknown.
    values: Option<&'a BTreeMap<String, String>>,
    /// The inputs of a called workflow; `None` at the top.
    inputs: Option<BTreeMap<String, V>>,
}

impl<'a> Scope<'a> {
    fn top(values: &'a BTreeMap<String, String>) -> Self {
        Scope {
            values: Some(values),
            inputs: None,
        }
    }

    /// The value at `path`, `matrix` the leg's if any.
    fn lookup(&self, path: &[String], matrix: Option<&BTreeMap<String, V>>) -> V {
        let parts: Vec<&str> = path.iter().map(String::as_str).collect();
        match parts.as_slice() {
            ["github", "event_name"] => V::Str("pull_request".into()),
            ["needs", job, "outputs", output, ..] => {
                let value = self
                    .values
                    .and_then(|values| values.get(&format!("needs.{job}.outputs.{output}")));
                match (value, parts.len()) {
                    (Some(value), 4) => V::Str(value.clone()),
                    _ => V::Unknown,
                }
            }
            ["inputs", name] => self.inputs.as_ref().map_or(V::Unknown, |inputs| {
                inputs.get(*name).cloned().unwrap_or(V::Null)
            }),
            ["matrix", key] => {
                matrix.map_or(V::Unknown, |leg| leg.get(*key).cloned().unwrap_or(V::Null))
            }
            _ => V::Unknown,
        }
    }
}

/// The macOS runners one job starts, named `id (leg)`.
fn job_runners(
    id: &str,
    job: &Value,
    scope: &Scope<'_>,
    load: &Load<'_>,
    depth: usize,
) -> Result<Vec<String>, String> {
    let bare = |path: &[String]| scope.lookup(path, None);
    if let Some(condition) = job.get("if").and_then(text_of)
        && eval_condition(&condition, &bare).truthy() == Some(false)
    {
        return Ok(Vec::new());
    }
    let legs = match job.get("strategy").and_then(|s| s.get("matrix")) {
        None => vec![BTreeMap::new()],
        Some(matrix) => match expand(&eval_yaml(matrix, &bare)) {
            Some(legs) => legs,
            // A matrix it can't tell, on a job whose runner is no macOS one
            // whatever its legs, starts none.
            None if job.get("uses").is_none()
                && job
                    .get("runs-on")
                    .is_some_and(|runs_on| is_macos(&eval_yaml(runs_on, &bare)) == Some(false)) =>
            {
                return Ok(Vec::new());
            }
            None => return Err(format!("can't tell job `{id}`'s matrix on a pull request")),
        },
    };
    let mut runners = Vec::new();
    for leg in &legs {
        let lookup = |path: &[String]| scope.lookup(path, Some(leg));
        let name = leg_name(id, leg);
        if let Some(uses) = job.get("uses").and_then(Value::as_str) {
            let Some(path) = uses.strip_prefix("./") else {
                return Err(format!(
                    "job `{id}` calls `{uses}`, which the rule can't read: only a workflow \
                     of this repository (`./…`) is counted"
                ));
            };
            if depth >= DEPTH {
                return Err(format!("job `{id}` calls workflows more than {DEPTH} deep"));
            }
            let text = load(path)
                .ok_or_else(|| format!("job `{id}` calls `{uses}`, which can't be read"))?;
            let called: Value = serde_norway::from_str(&text)
                .map_err(|e| format!("{path}: doesn't parse as YAML: {e}"))?;
            let mut inputs = defaults(&called);
            if let Some(with) = job.get("with").and_then(Value::as_mapping) {
                for (key, value) in with {
                    if let Some(key) = key.as_str() {
                        inputs.insert(key.to_owned(), eval_yaml(value, &lookup));
                    }
                }
            }
            let inner = Scope {
                values: None,
                inputs: Some(inputs),
            };
            if let Some(jobs) = called.get("jobs").and_then(Value::as_mapping) {
                for (inner_id, inner_job) in jobs {
                    let inner_id = text_of(inner_id).unwrap_or_default();
                    for runner in job_runners(&inner_id, inner_job, &inner, load, depth + 1)
                        .map_err(|why| format!("{path} (from job `{id}`): {why}"))?
                    {
                        runners.push(format!("{name} / {runner}"));
                    }
                }
            }
        } else if let Some(runs_on) = job.get("runs-on") {
            match is_macos(&eval_yaml(runs_on, &lookup)) {
                Some(true) => runners.push(name),
                Some(false) => {}
                None => {
                    return Err(format!(
                        "can't tell which runner job `{name}` starts on a pull request"
                    ));
                }
            }
        }
    }
    Ok(runners)
}

/// A called workflow's inputs' defaults.
fn defaults(called: &Value) -> BTreeMap<String, V> {
    let mut inputs = BTreeMap::new();
    let declared = called
        .get("on")
        .or_else(|| called.get(Value::Bool(true)))
        .and_then(|on| on.get("workflow_call"))
        .and_then(|call| call.get("inputs"))
        .and_then(Value::as_mapping);
    for (name, input) in declared.into_iter().flatten() {
        if let Some(name) = name.as_str() {
            let value = input.get("default").map_or(V::Null, |default| {
                eval_yaml(default, &|_: &[String]| V::Unknown)
            });
            inputs.insert(name.to_owned(), value);
        }
    }
    inputs
}

/// Whether a `runs-on:` value is a macOS runner, if known.
fn is_macos(runs_on: &V) -> Option<bool> {
    match runs_on {
        V::Str(label) => Some(label.trim().to_ascii_lowercase().starts_with("macos")),
        V::Array(labels) => labels
            .iter()
            .try_fold(false, |any, label| Some(any || is_macos(label)?)),
        V::Object(fields) => fields
            .iter()
            .find(|(key, _)| key.as_str() == "labels")
            .map_or(Some(false), |(_, labels)| is_macos(labels)),
        _ => None,
    }
}

/// A leg's name: the job's id, and its matrix values in parentheses.
fn leg_name(id: &str, leg: &BTreeMap<String, V>) -> String {
    if leg.is_empty() {
        return id.to_owned();
    }
    let values: Vec<String> = leg
        .values()
        .filter_map(V::text)
        .filter(|text| !text.is_empty())
        .collect();
    format!("{id} ({})", values.join(", "))
}

/// A matrix's legs, as GitHub expands it: the product of its lists, less
/// each leg an `exclude` entry matches, then each `include` entry added to
/// the legs whose own values it keeps, or as a leg of its own. `None` when
/// a part of it is unknown.
fn expand(matrix: &V) -> Option<Vec<BTreeMap<String, V>>> {
    let V::Object(fields) = matrix else {
        return None;
    };
    let list = |value: &V| match value {
        V::Array(items) => Some(items.clone()),
        V::Unknown => None,
        other => Some(vec![other.clone()]),
    };
    let mut base_keys = Vec::new();
    let mut legs: Vec<BTreeMap<String, V>> = Vec::new();
    for (key, values) in fields {
        if key == "include" || key == "exclude" {
            continue;
        }
        let values = list(values)?;
        if values.contains(&V::Unknown) {
            return None;
        }
        legs = if base_keys.is_empty() {
            values
                .iter()
                .map(|value| BTreeMap::from([(key.clone(), value.clone())]))
                .collect()
        } else {
            legs.iter()
                .flat_map(|leg| {
                    values.iter().map(move |value| {
                        let mut leg = leg.clone();
                        leg.insert(key.clone(), value.clone());
                        leg
                    })
                })
                .collect()
        };
        base_keys.push(key.clone());
    }
    let entries = |key: &str| -> Option<Vec<BTreeMap<String, V>>> {
        let Some(value) = fields.get(key) else {
            return Some(Vec::new());
        };
        list(value)?
            .into_iter()
            .map(|entry| match entry {
                V::Object(entry) if !entry.values().any(|v| *v == V::Unknown) => Some(entry),
                _ => None,
            })
            .collect()
    };
    let matches = |leg: &BTreeMap<String, V>, entry: &BTreeMap<String, V>, keys: &[&String]| {
        keys.iter().all(|key| leg.get(*key) == entry.get(*key))
    };
    for exclude in entries("exclude")? {
        let keys: Vec<&String> = exclude.keys().collect();
        legs.retain(|leg| !matches(leg, &exclude, &keys));
    }
    let base = legs.len();
    for include in entries("include")? {
        let keys: Vec<&String> = include
            .keys()
            .filter(|key| base_keys.contains(key))
            .collect();
        let mut added = false;
        for leg in legs.iter_mut().take(base) {
            if matches(leg, &include, &keys) {
                leg.extend(include.clone());
                added = true;
            }
        }
        if !added {
            legs.push(include);
        }
    }
    Some(legs)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A loader over `files`, by path.
    fn files(files: &[(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> + use<> {
        let files: BTreeMap<&str, &str> = files.iter().copied().collect();
        move |path: &str| files.get(path).map(|text| (*text).to_owned())
    }

    fn errors(ci: &str, load: &Load<'_>) -> Vec<String> {
        check_text("ci.yml", ci, 1, load)
    }

    const NONE: [(&str, &str); 0] = [];

    #[test]
    fn one_macos_job_passes() {
        let ci = "on: pull_request\njobs:\n  a:\n    runs-on: macos-latest\n  b:\n    runs-on: ubuntu-latest\n";
        assert_eq!(errors(ci, &files(&NONE)), Vec::<String>::new());
        let most = most_runners(ci, &files(&NONE)).unwrap();
        assert_eq!(most.runners, ["a"]);
    }

    /// A matrix's macOS leg and a called workflow's macOS job, both on a pull
    /// request: two, one above the limit.
    #[test]
    fn a_matrix_leg_and_a_called_workflows_job_fail() {
        let ci = "\
jobs:
  changes:
    runs-on: ubuntu-latest
  test:
    needs: changes
    if: needs.changes.outputs.code == 'true'
    strategy:
      matrix:
        os: [ubuntu-latest, macos-latest]
    runs-on: ${{ matrix.os }}
  sound:
    uses: ./.github/workflows/sound.yml
";
        let sound = "\
on:
  workflow_call:
    inputs:
      ports:
        type: boolean
        default: true
jobs:
  record:
    runs-on: macos-15
  ports:
    if: inputs.ports
    runs-on: ubuntu-latest
";
        let load = files(&[(".github/workflows/sound.yml", sound)]);
        let found = errors(ci, &load);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].starts_with(
                "ci.yml: a pull request can start 2 macOS runners (test (macos-latest), sound / record), \
                 when needs.changes.outputs.code == 'true', above `macos_per_pr: 1`"
            ),
            "{found:?}"
        );
    }

    #[test]
    fn a_job_behind_a_push_is_not_counted() {
        let ci = "\
jobs:
  a:
    runs-on: macos-latest
  b:
    if: github.event_name == 'push'
    runs-on: macos-latest
  c:
    uses: ./.github/workflows/ports.yml
    with:
      ports: ${{ github.event_name != 'pull_request' }}
  d:
    strategy:
      matrix:
        target: [windows, macos]
        exclude: ${{ github.event_name == 'push' && fromJSON('[]') || fromJSON('[{\"target\":\"macos\"}]') }}
    runs-on: ${{ matrix.target }}-latest
";
        let ports = "\
on:
  workflow_call:
    inputs:
      ports:
        type: boolean
        default: true
jobs:
  mac:
    if: inputs.ports
    strategy:
      matrix:
        runner: [macos-15, macos-15-intel]
    runs-on: ${{ matrix.runner }}
";
        let load = files(&[(".github/workflows/ports.yml", ports)]);
        assert_eq!(errors(ci, &load), Vec::<String>::new());
        assert_eq!(most_runners(ci, &load).unwrap().runners, ["a"]);
    }

    /// Two jobs whose conditions exclude each other count as one, as
    /// ci.yml's test leg and the sound gates do.
    #[test]
    fn jobs_whose_conditions_exclude_each_other_count_once() {
        let ci = "\
jobs:
  test:
    strategy:
      matrix:
        include: ${{ fromJSON((needs.changes.outputs.macos == 'true' && needs.changes.outputs.sound != 'true') && '[{\"os\":\"ubuntu-latest\"},{\"os\":\"macos-latest\"}]' || '[{\"os\":\"ubuntu-latest\"}]') }}
    runs-on: ${{ matrix.os }}
  sound:
    if: needs.changes.outputs.sound == 'true'
    runs-on: macos-15
";
        assert_eq!(errors(ci, &files(&NONE)), Vec::<String>::new());
        let both = ci.replace(" && needs.changes.outputs.sound != 'true'", "");
        let found = errors(&both, &files(&NONE));
        assert!(found[0].contains("can start 2 macOS runners"), "{found:?}");
    }

    #[test]
    fn a_runner_it_cant_tell_on_a_job_that_may_run_fails() {
        let ci = "jobs:\n  a:\n    runs-on: ${{ needs.plan.outputs.runner }}\n";
        let found = errors(ci, &files(&NONE));
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].contains("can't tell which runner job `a`"),
            "{found:?}"
        );
        let push = "jobs:\n  a:\n    if: github.event_name == 'push'\n    runs-on: ${{ needs.plan.outputs.runner }}\n";
        assert_eq!(errors(push, &files(&NONE)), Vec::<String>::new());
    }

    #[test]
    fn an_include_adds_to_the_legs_whose_values_it_keeps() {
        let matrix = eval_yaml(
            &serde_norway::from_str(
                "os: [a, b]\ninclude:\n  - { os: b, extra: x }\n  - { os: c }\n",
            )
            .unwrap(),
            &|_: &[String]| V::Unknown,
        );
        let legs = expand(&matrix).unwrap();
        let names: Vec<String> = legs.iter().map(|leg| leg_name("j", leg)).collect();
        assert_eq!(names, ["j (a)", "j (x, b)", "j (c)"]);
    }

    fn repo_root() -> &'static Path {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .expect("xtask is at <repo>/crates/xtask")
    }

    /// ci.yml as it is: a pull request that changes only xtask starts no
    /// macOS runner, one that changes the app one, and one that changes the
    /// sound one too.
    #[test]
    fn the_repository_ci_starts_one_macos_runner_at_most() {
        let root = repo_root();
        let ci = fs::read_to_string(root.join(CI_YML)).unwrap();
        let load = |path: &str| fs::read_to_string(root.join(path)).ok();
        let script = fs::read_to_string(root.join(crate::gates::CLASSIFIER)).unwrap();
        let runners = |path: &str| {
            let outputs = crate::gates::classify(&script, &[path.to_owned()]).unwrap();
            let values = outputs
                .into_iter()
                .map(|(name, on)| (format!("needs.changes.outputs.{name}"), on.to_string()))
                .chain([("needs.changes.outputs.reuse".to_owned(), String::new())])
                .collect();
            runners_with(&ci, &values, &load).unwrap()
        };
        assert_eq!(runners("crates/xtask/src/main.rs"), Vec::<String>::new());
        assert_eq!(
            runners("crates/app/src/screens.rs"),
            ["test (macos-latest, 1/1)"]
        );
        // The sound gates' macOS job, in place of the test leg.
        let sound = runners("crates/sound-out/src/lib.rs");
        assert_eq!(sound.len(), 1, "{sound:?}");
        assert_ne!(sound, ["test (macos-latest, 1/1)"]);
        assert_eq!(check(root), Vec::<String>::new());
        assert_eq!(
            most_runners(&ci, &load).unwrap().runners.len(),
            1,
            "the most a pull request can start"
        );
    }
}
