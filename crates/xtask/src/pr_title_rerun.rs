//! Tests of the retitle's re-run (ticket 3927, ADR-0208), which lives in
//! `scripts/pr-title-rerun.sh` and `.github/workflows/pr-title.yml`:
//!
//! - the script's decisions, run with `bash` under a stub `gh` that answers
//!   from fixtures, with `DRY_RUN=1` and without;
//! - `scripts/pr-title.sh --notice`, the record each title-reading step of
//!   `ci.yml` leaves;
//! - the guards over the workflows: every read of the title in `ci.yml` is
//!   recorded, and `pr-title.yml`'s `completed` job never starts on a CI
//!   completion `flaky-rerun.yml`'s `rerun` job acts on.
//!
//! The script needs `bash` and `jq`, and runs on Linux runners: its tests
//! run on Unix, where CI's images have both (a machine without them skips
//! them and says so, and CI fails instead); Windows skips them.

use serde_json::{Value, json};
use serde_norway::Value as Yaml;
use std::path::{Path, PathBuf};
use std::process::Command;

const CI_YML: &str = ".github/workflows/ci.yml";
const PR_TITLE_YML: &str = ".github/workflows/pr-title.yml";
const FLAKY_RERUN_YML: &str = ".github/workflows/flaky-rerun.yml";
const RERUN_SH: &str = "scripts/pr-title-rerun.sh";
const PR_TITLE_SH: &str = "scripts/pr-title.sh";

/// What `pr-title.yml`'s `completed` job adds to `flaky-rerun.yml`'s
/// `rerun` job's `if:` before negating it.
const COMPLETED_IF_PREFIX: &str =
    "github.event_name == 'workflow_run' && github.event.workflow_run.event == 'pull_request'";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn yaml(path: &str) -> Yaml {
    let text = std::fs::read_to_string(root().join(path)).unwrap();
    serde_norway::from_str(&text).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// Each step of a workflow, as `(job, step name, run)`.
fn runs(workflow: &Yaml) -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    let Some(jobs) = workflow.get("jobs").and_then(Yaml::as_mapping) else {
        return out;
    };
    for (key, job) in jobs {
        let job_name = key.as_str().unwrap_or_default().to_owned();
        let steps = job.get("steps").and_then(Yaml::as_sequence);
        for step in steps.into_iter().flatten() {
            let Some(run) = step.get("run").and_then(Yaml::as_str) else {
                continue;
            };
            let name = step.get("name").and_then(Yaml::as_str).unwrap_or(run);
            out.push((job_name.clone(), name.to_owned(), run.to_owned()));
        }
    }
    out
}

/// The steps that read the title with `scripts/pr-title.sh` and don't
/// record it after (`--notice`), as `job: step`; and how many reads there
/// are in all.
fn unrecorded_reads(workflow: &Yaml) -> (Vec<String>, usize) {
    let mut missing = Vec::new();
    let mut reads = 0;
    for (job, step, run) in runs(workflow) {
        let lines: Vec<&str> = run.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            if !line.contains(PR_TITLE_SH) || line.contains("--notice") {
                continue;
            }
            reads += 1;
            let recorded = lines[i + 1..]
                .iter()
                .any(|later| later.contains(PR_TITLE_SH) && later.contains("--notice"));
            if !recorded {
                missing.push(format!("{job}: {step}"));
            }
        }
    }
    (missing, reads)
}

fn job_if(workflow: &Yaml, job: &str) -> String {
    workflow["jobs"][job]["if"]
        .as_str()
        .unwrap_or_else(|| panic!("no `if:` on job {job}"))
        .trim()
        .to_owned()
}

#[test]
fn every_title_read_of_ci_is_recorded() {
    let (missing, reads) = unrecorded_reads(&yaml(CI_YML));
    assert!(
        missing.is_empty(),
        "{CI_YML}: steps that read the title without `--notice`: {missing:?}"
    );
    // The api job's read and the tickets job's three (ticket 3927).
    assert_eq!(
        reads, 4,
        "{CI_YML}: the title's reads moved; check each is recorded"
    );
}

#[test]
fn the_guard_finds_a_read_left_unrecorded() {
    let workflow: Yaml = serde_norway::from_str(
        "jobs:\n  tickets:\n    steps:\n      - name: Lint\n        run: |\n          \
         title=$(bash scripts/pr-title.sh)\n          cargo xtask ticket-lint --pr-title \"$title\"\n      \
         - name: Size\n        run: |\n          title=$(bash scripts/pr-title.sh)\n          \
         bash scripts/pr-title.sh --notice \"$title\"\n",
    )
    .unwrap();
    assert_eq!(
        unrecorded_reads(&workflow),
        (vec!["tickets: Lint".to_owned()], 2)
    );
}

#[test]
fn the_completion_job_never_starts_beside_the_flaky_rerun() {
    let flaky = job_if(&yaml(FLAKY_RERUN_YML), "rerun");
    let pr_title = yaml(PR_TITLE_YML);
    assert_eq!(
        job_if(&pr_title, "completed"),
        format!("{COMPLETED_IF_PREFIX} && !({flaky})"),
        "{PR_TITLE_YML}'s `completed` job must run exactly when {FLAKY_RERUN_YML}'s `rerun` doesn't"
    );
    // The flaky re-run decides in its place, last, whatever came before.
    let flaky_yml = yaml(FLAKY_RERUN_YML);
    let steps = flaky_yml["jobs"]["rerun"]["steps"].as_sequence().unwrap();
    let last = steps.last().unwrap();
    assert!(last["run"].as_str().unwrap().contains(RERUN_SH), "{last:?}");
    assert_eq!(last["if"].as_str(), Some("${{ !cancelled() }}"));
}

#[test]
fn no_job_of_pr_title_waits_for_ci() {
    let workflow = yaml(PR_TITLE_YML);
    for (job, value) in workflow["jobs"].as_mapping().unwrap() {
        let minutes = value["timeout-minutes"].as_u64();
        assert!(
            minutes.is_some_and(|m| m <= 10),
            "{job:?}: timeout-minutes {minutes:?}"
        );
    }
    for (job, step, run) in runs(&workflow) {
        assert!(
            !run.contains("gh run watch"),
            "{job}: {step} watches the run"
        );
        assert!(
            run.contains(RERUN_SH),
            "{job}: {step} doesn't run {RERUN_SH}"
        );
    }
}

/// `bash`: Git's on Windows, not WSL's.
fn bash() -> Command {
    Command::new(crate::gates::program_path("bash"))
}

/// Whether the decision's script can run here: on Unix, with `bash` and
/// `jq` on PATH, which CI's Linux and macOS images have, so there a missing
/// one fails. It runs on Linux runners only, so Windows (whose `jq` may end
/// its lines with CR) skips it.
fn script_tools() -> bool {
    if cfg!(not(unix)) {
        eprintln!("skipped: scripts/pr-title-rerun.sh runs on Linux runners only");
        return false;
    }
    let runs = |mut command: Command| {
        command
            .arg("--version")
            .output()
            .is_ok_and(|out| out.status.success())
    };
    if runs(bash()) && runs(Command::new("jq")) {
        return true;
    }
    assert!(
        std::env::var_os("CI").is_none(),
        "the retitle's re-run tests need bash and jq on PATH"
    );
    eprintln!("skipped: the retitle's re-run tests need bash and jq on PATH");
    false
}

#[test]
fn notice_escapes_what_workflow_commands_read() {
    // Bash alone: Git's on Windows.
    let out = bash()
        .arg(root().join(PR_TITLE_SH))
        .args(["--notice", "[3927] 100% \"done\"\r\nsecond line"])
        .output()
        .unwrap();
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "::notice title=pr-title::[3927] 100%25 \"done\"%0D%0Asecond line\n"
    );
}

const OLD: &str = "[advisory] serde_json";
const NEW: &str = "[advisory #861] serde_json";
const RUN: u64 = 42;
const PR: u64 = 7;
const SHA: &str = "abc123";
const RETITLED: &str = "2026-12-11T05:08:17Z";

/// A CI run as GitHub's API shows it: the run, its jobs over every attempt,
/// each job's `pr-title` annotations, and the pull request's retitles.
struct Fixture {
    run: Value,
    /// The head's CI runs, newest first, as the runs' list gives them.
    runs: Vec<Value>,
    title: &'static str,
    jobs: Vec<Value>,
    notes: Vec<(u64, &'static str)>,
    head: &'static str,
}

impl Fixture {
    fn completed(conclusion: &str) -> Self {
        Self {
            run: json!({
                "status": "completed", "conclusion": conclusion, "event": "pull_request",
                "head_sha": SHA, "run_attempt": 1, "pull_requests": [{"number": PR}],
            }),
            title: NEW,
            jobs: Vec::new(),
            notes: Vec::new(),
            head: SHA,
            // Another pull request's run at the same commit comes first.
            runs: vec![
                json!({"id": 41, "pull_requests": [{"number": 8}]}),
                json!({"id": RUN, "pull_requests": [{"number": PR}]}),
            ],
        }
    }

    fn job(mut self, id: u64, name: &str, started: &str, conclusion: &str) -> Self {
        self.jobs.push(json!({
            "id": id, "name": name, "started_at": started, "conclusion": conclusion,
            "run_attempt": 1,
            "check_run_url": format!("https://api.github.com/repos/o/r/check-runs/{id}"),
            "steps": [],
        }));
        self
    }

    /// Job `of` as a later attempt that didn't re-run it shows it: a new id,
    /// the same times and result, and none of its annotations.
    fn copy(mut self, id: u64, of: u64, attempt: u64) -> Self {
        let mut job = self
            .jobs
            .iter()
            .find(|job| job["id"] == of)
            .unwrap()
            .clone();
        job["id"] = json!(id);
        job["run_attempt"] = json!(attempt);
        job["check_run_url"] = json!(format!("https://api.github.com/repos/o/r/check-runs/{id}"));
        self.jobs.push(job);
        self
    }

    /// A `pr-title` annotation on job `id`, holding the title it read.
    fn read(mut self, id: u64, title: &'static str) -> Self {
        self.notes.push((id, title));
        self
    }

    /// Writes GitHub's answers in `dir/api`, one file a path, named as the
    /// stub `gh` names them.
    fn write(&self, dir: &Path) {
        std::fs::create_dir_all(dir.join("api")).unwrap();
        let answer = |path: &str, value: &Value| {
            let name: String = path
                .chars()
                .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
                .collect();
            std::fs::write(dir.join("api").join(name), value.to_string()).unwrap();
        };
        answer(
            &format!(
                "actions/workflows/ci.yml/runs?head_sha={SHA}&event=pull_request&per_page=100"
            ),
            &json!({"workflow_runs": self.runs}),
        );
        answer(&format!("actions/runs/{RUN}"), &self.run);
        answer(
            &format!("pulls/{PR}"),
            &json!({"title": self.title, "state": "open", "head": {"sha": self.head}}),
        );
        answer(
            &format!("actions/runs/{RUN}/jobs?filter=all&per_page=100"),
            &json!({"total_count": self.jobs.len(), "jobs": self.jobs}),
        );
        let checks: Vec<Value> = self
            .jobs
            .iter()
            .map(|job| {
                let id = job["id"].as_u64().unwrap();
                let count = self.notes.iter().filter(|(of, _)| *of == id).count();
                json!({"id": id, "output": {"annotations_count": count}})
            })
            .collect();
        answer(
            &format!("commits/{SHA}/check-runs?filter=all&per_page=100"),
            &json!({"check_runs": checks}),
        );
        for job in &self.jobs {
            let id = job["id"].as_u64().unwrap();
            let notes: Vec<Value> = self
                .notes
                .iter()
                .filter(|(of, _)| *of == id)
                .map(|(_, title)| json!({"annotation_level": "notice", "title": "pr-title", "message": title}))
                .chain([json!({"annotation_level": "warning", "title": "", "message": "other"})])
                .collect();
            answer(
                &format!("check-runs/{id}/annotations?per_page=100"),
                &json!(notes),
            );
        }
        answer(
            &format!("issues/{PR}/timeline?per_page=100"),
            &json!([
                {"event": "renamed", "created_at": "2026-12-11T04:00:00Z"},
                {"event": "commented", "created_at": "2026-12-11T06:00:00Z"},
                {"event": "renamed", "created_at": RETITLED},
            ]),
        );
    }

    /// Writes the fixtures and the stub `gh`, runs the script, and gives its
    /// standard output, its standard error and the stub's calls.
    fn decide(&self, env: &[(&str, &str)]) -> (String, String, String) {
        let dir = std::env::temp_dir().join(format!(
            "xtask-pr-title-rerun-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        self.write(&dir);
        std::fs::create_dir_all(dir.join("bin")).unwrap();
        std::fs::write(dir.join("bin/gh"), STUB_GH).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let gh = dir.join("bin/gh");
            std::fs::set_permissions(&gh, std::fs::Permissions::from_mode(0o700)).unwrap();
        }
        let path = std::env::var_os("PATH").unwrap_or_default();
        let path = std::env::join_paths(
            std::iter::once(dir.join("bin")).chain(std::env::split_paths(&path)),
        )
        .unwrap();
        let mut command = bash();
        command
            .arg(root().join(RERUN_SH))
            .env("PATH", path)
            .env("STUB_DIR", &dir)
            .env("GH_REPO", "o/r")
            .env_remove("RUN_ID")
            .env_remove("HEAD_SHA")
            .env_remove("PR_NUMBER")
            .env_remove("DRY_RUN");
        for (key, value) in env {
            command.env(key, value);
        }
        let out = command.output().unwrap();
        let stderr = String::from_utf8(out.stderr).unwrap();
        assert!(out.status.success(), "{stderr}");
        let calls = std::fs::read_to_string(dir.join("calls")).unwrap_or_default();
        let _ = std::fs::remove_dir_all(&dir);
        (String::from_utf8(out.stdout).unwrap(), stderr, calls)
    }

    fn dry(&self) -> (String, String) {
        let (out, err, calls) = self.decide(&[("RUN_ID", "42"), ("DRY_RUN", "1")]);
        assert!(!calls.contains("run rerun"), "a dry run re-ran: {calls}");
        (out, err)
    }
}

/// The stub `gh`: logs each call, answers `gh api repos/o/r/<path>` from
/// `$STUB_DIR/api`, and takes `gh run rerun`.
const STUB_GH: &str = "#!/usr/bin/env bash\n\
printf '%s\\n' \"$*\" >> \"$STUB_DIR/calls\"\n\
if [ \"$1\" = api ]; then\n\
\x20 path=${2#repos/o/r/}\n\
\x20 file=\"$STUB_DIR/api/$(printf '%s' \"$path\" | tr -c 'A-Za-z0-9' '_')\"\n\
\x20 [ -f \"$file\" ] || { echo \"no fixture for $path\" >&2; exit 1; }\n\
\x20 cat \"$file\"\n\
\x20 exit 0\n\
fi\n\
[ \"$1\" = run ] && [ \"$2\" = rerun ]\n";

static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

#[test]
fn a_run_still_going_waits() {
    if !script_tools() {
        return;
    }
    let mut fixture = Fixture::completed("");
    fixture.run["status"] = json!("in_progress");
    assert_eq!(fixture.dry().0, "wait\n");
}

#[test]
fn a_push_run_is_no_pull_requests() {
    if !script_tools() {
        return;
    }
    let mut fixture =
        Fixture::completed("success").job(1, "tickets", "2026-12-11T05:03:22Z", "success");
    fixture.run["event"] = json!("push");
    fixture.run["pull_requests"] = json!([]);
    assert_eq!(fixture.dry().0, "none\n");
}

#[test]
fn jobs_that_read_the_title_now_need_nothing() {
    if !script_tools() {
        return;
    }
    let fixture = Fixture::completed("success")
        .job(1, "tickets", "2026-12-11T05:10:00Z", "success")
        .job(2, "api", "2026-12-11T05:10:00Z", "success")
        .job(3, "clippy", "2026-12-11T05:00:00Z", "success")
        .read(1, NEW)
        .read(2, NEW);
    assert_eq!(fixture.dry().0, "none\n");
}

#[test]
fn a_green_run_whose_tickets_read_the_old_title_reruns_that_job() {
    if !script_tools() {
        return;
    }
    let fixture = Fixture::completed("success")
        .job(1, "tickets", "2026-12-11T05:03:22Z", "success")
        .job(2, "api", "2026-12-11T05:03:22Z", "success")
        .job(3, "clippy", "2026-12-11T05:00:00Z", "success")
        .read(1, OLD)
        .read(1, OLD)
        .read(2, NEW);
    let (out, err) = fixture.dry();
    assert_eq!(out, "job:1\n");
    assert!(err.contains(&format!("tickets read \"{OLD}\"")), "{err}");
    // Acted on, without DRY_RUN.
    let (out, _, calls) = fixture.decide(&[("RUN_ID", "42")]);
    assert_eq!(out, "job:1\n");
    assert!(calls.contains("run rerun 42 --job 1 --repo o/r"), "{calls}");
}

#[test]
fn a_stale_job_that_failed_reruns_the_failed_jobs() {
    if !script_tools() {
        return;
    }
    // `api` passed on the old title, `tickets` failed on it: `--failed`
    // takes `tickets`; `api` is taken by the next completion's decision.
    let fixture = Fixture::completed("failure")
        .job(1, "tickets", "2026-12-11T05:03:22Z", "failure")
        .job(2, "api", "2026-12-11T05:03:22Z", "success")
        .read(1, OLD)
        .read(2, OLD);
    assert_eq!(fixture.dry().0, "failed\n");
    let (out, _, calls) = fixture.decide(&[("RUN_ID", "42")]);
    assert_eq!(out, "failed\n");
    assert!(
        calls.contains("run rerun 42 --failed --repo o/r"),
        "{calls}"
    );
}

#[test]
fn a_job_that_started_after_the_retitle_but_read_the_old_title_reruns() {
    if !script_tools() {
        return;
    }
    // pr-title.sh fell back to the event's title, as GitHub didn't answer.
    let fixture = Fixture::completed("success")
        .job(1, "tickets", "2026-12-11T05:03:22Z", "failure")
        .job(5, "tickets", "2026-12-11T05:20:00Z", "success")
        .read(1, OLD)
        .read(5, OLD);
    assert_eq!(fixture.dry().0, "job:5\n");
}

#[test]
fn a_job_run_twice_since_the_retitle_is_not_run_a_third_time() {
    if !script_tools() {
        return;
    }
    let fixture = Fixture::completed("success")
        .job(1, "tickets", "2026-12-11T05:03:22Z", "failure")
        .job(5, "tickets", "2026-12-11T05:20:00Z", "success")
        .job(9, "tickets", "2026-12-11T05:40:00Z", "success")
        .read(1, OLD)
        .read(5, OLD)
        .read(9, OLD);
    let (out, err) = fixture.dry();
    assert_eq!(out, "none\n");
    assert!(
        err.contains(&format!("::warning::CI's job tickets ran twice since #{PR}'s latest retitle and still read \"{OLD}\"")),
        "{err}"
    );
}

#[test]
fn a_run_for_an_older_head_needs_nothing() {
    if !script_tools() {
        return;
    }
    let mut fixture = Fixture::completed("success")
        .job(1, "tickets", "2026-12-11T05:03:22Z", "success")
        .read(1, OLD);
    fixture.head = "def456";
    assert_eq!(fixture.dry().0, "none\n");
}

#[test]
fn a_retitle_decides_from_the_heads_latest_run() {
    if !script_tools() {
        return;
    }
    let mut fixture = Fixture::completed("success");
    fixture.run["status"] = json!("in_progress");
    let (out, _, calls) =
        fixture.decide(&[("HEAD_SHA", SHA), ("PR_NUMBER", "7"), ("DRY_RUN", "1")]);
    assert_eq!(out, "wait\n");
    // Its own pull request's run, not the other's at the same commit.
    assert!(calls.contains(&format!("actions/runs/{RUN}\n")), "{calls}");
    assert!(!calls.contains("actions/runs/41"), "{calls}");
    assert!(
        calls.contains("actions/workflows/ci.yml/runs?head_sha=abc123"),
        "{calls}"
    );
}

#[test]
fn a_stale_job_copied_into_a_later_attempt_reruns_its_copy() {
    if !script_tools() {
        return;
    }
    // Attempt 2 re-ran `clippy` alone: `tickets` is copied into it, and the
    // copy, not the original, is the job a re-run takes.
    let fixture = Fixture::completed("success")
        .job(1, "tickets", "2026-12-11T05:03:22Z", "success")
        .job(2, "clippy", "2026-12-11T05:03:22Z", "failure")
        .job(3, "clippy", "2026-12-11T05:30:00Z", "success")
        .copy(4, 1, 2)
        .read(1, OLD);
    assert_eq!(
        fixture.dry().0,
        "job:4
"
    );
}

#[test]
fn a_copy_is_not_another_execution() {
    if !script_tools() {
        return;
    }
    // `tickets` ran once since the retitle; attempts 3 and 4 only copied it.
    let fixture = Fixture::completed("success")
        .job(1, "tickets", "2026-12-11T05:03:22Z", "failure")
        .job(5, "tickets", "2026-12-11T05:20:00Z", "success")
        .copy(6, 5, 3)
        .copy(7, 5, 4)
        .read(1, OLD)
        .read(5, OLD);
    assert_eq!(
        fixture.dry().0,
        "job:7
"
    );
}

#[test]
fn a_run_with_no_records_is_said_unknown() {
    if !script_tools() {
        return;
    }
    // A head from before the records: nothing says which title was read.
    let fixture = Fixture::completed("success")
        .job(1, "tickets", "2026-12-11T05:03:22Z", "success")
        .job(2, "api", "2026-12-11T05:03:22Z", "success");
    let (out, err) = fixture.dry();
    assert_eq!(
        out,
        "none
"
    );
    assert!(
        err.contains("::warning::CI run 42 recorded no title"),
        "{err}"
    );
}

#[test]
fn a_superseded_run_of_the_same_head_reruns_nothing() {
    if !script_tools() {
        return;
    }
    // A later run of the same head (a re-run by hand, a re-opened PR) owns
    // the checks now: the older run's late completion leaves them alone.
    let mut fixture = Fixture::completed("failure")
        .job(1, "tickets", "2026-12-11T05:03:22Z", "failure")
        .read(1, OLD);
    fixture
        .runs
        .insert(0, json!({"id": 43, "pull_requests": [{"number": PR}]}));
    let (out, err) = fixture.dry();
    assert_eq!(
        out,
        "none
"
    );
    assert!(err.contains("43 is"), "{err}");
}
