//! Tests of a pull request's docs-only push reusing its last run (ticket
//! 3991, ADR-0226), which lives in `scripts/ci-reuse.sh`,
//! `scripts/ci-changes.sh` and `.github/workflows/changes.yml`:
//!
//! - `ci-reuse.sh decide` over a scratch git repository, under a stub `gh`
//!   that answers from fixtures: which earlier run it reuses, and which it
//!   supersedes;
//! - `ci-reuse.sh wait`: which of the reused run's jobs fail this one.
//!
//! The guard over `ci.yml` (its concurrency, and the `reuse` job's list held
//! to the jobs' `if:`) is `cargo xtask check-workflows`' rule 5
//! (`workflows.rs`).
//!
//! The script needs `bash`, `git` and `jq`, and runs on Linux runners: its
//! tests run on Unix, where CI's images have all three (a machine without
//! them skips them and says so, and CI fails instead); Windows skips them.
//!
//! What a reused run's code jobs read is code (ticket 4236, ADR-0243):
//!
//! - every repository path the other crates' sources name, the tests' and
//!   `shuyi`'s build's, is in the classifier's `code` class
//!   ([`the_paths_the_crates_name_are_code`]), but those [`NOT_READ`] names
//!   with why: a reused run's result depends on no docs a push changed;
//! - so is everything `shuyi`'s build reads (`origin::INPUTS`);
//! - xtask's own tests read the whole tree, so CI runs them in `xtask-tests`
//!   on every push, never reused (`check-workflows`' rule 5 holds the jobs,
//!   `workflows/reuse.rs`). The checks of the tree the other crates' tests
//!   did with docs, run here, are the skill pack's open tickets.

use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Command;

const SCRIPT: &str = "scripts/ci-reuse.sh";
const ME: u64 = 100;
const BRANCH: &str = "t1-docs";
const FROM: &str = "o/r";

pub(crate) fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// `bash`: Git's on Windows, not WSL's.
pub(crate) fn bash() -> Command {
    Command::new(crate::gates::program_path("bash"))
}

/// Whether the script can run here (the module's doc says why Windows skips).
fn script_tools() -> bool {
    if cfg!(not(unix)) {
        eprintln!("skipped: {SCRIPT} runs on Linux runners only");
        return false;
    }
    let runs = |mut command: Command| {
        command
            .arg("--version")
            .output()
            .is_ok_and(|out| out.status.success())
    };
    if runs(bash()) && runs(Command::new("jq")) && runs(Command::new("git")) {
        return true;
    }
    assert!(
        std::env::var_os("CI").is_none(),
        "the reuse tests need bash, git and jq on PATH"
    );
    eprintln!("skipped: the reuse tests need bash, git and jq on PATH");
    false
}

static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// A scratch folder of its own, emptied.
pub(crate) fn scratch() -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "xtask-ci-reuse-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

pub(crate) fn git(repo: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(repo)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

/// A pull request's history: `a` changes code, `b` a ticket after it,
/// `b2` a ticket again, `c` code after `b`, `d` the site's engine words
/// after `b` (a path only the `crates` rule reads), and `book` a page of the
/// book after `b` (a page xtask's tests read, ticket 4236).
struct History {
    repo: PathBuf,
    a: String,
    b: String,
    b2: String,
    c: String,
    d: String,
    book: String,
}

impl History {
    fn new(dir: &Path) -> Self {
        let repo = dir.join("repo");
        std::fs::create_dir_all(&repo).unwrap();
        git(&repo, &["init", "-q", "-b", "main"]);
        let commit = |files: &[(&str, &str)]| {
            for (path, text) in files {
                let path = repo.join(path);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(path, text).unwrap();
            }
            git(&repo, &["add", "-A"]);
            git(&repo, &["commit", "-q", "-m", "step"]);
            git(&repo, &["rev-parse", "HEAD"])
        };
        let a = commit(&[
            ("crates/core/src/lib.rs", "fn a() {}\n"),
            ("tickets/open/1-t.md", "one\n"),
            ("site/data/engine-terms.toml", "a = 1\n"),
            ("site/content/learn/book/frame-and-skins.md", "a\n"),
        ]);
        let b = commit(&[("tickets/open/1-t.md", "two\n")]);
        let b2 = commit(&[("tickets/open/1-t.md", "three\n")]);
        git(&repo, &["checkout", "-q", &b]);
        let c = commit(&[("crates/core/src/lib.rs", "fn c() {}\n")]);
        git(&repo, &["checkout", "-q", &b]);
        let d = commit(&[("site/data/engine-terms.toml", "a = 2\n")]);
        git(&repo, &["checkout", "-q", &b]);
        let book = commit(&[("site/content/learn/book/frame-and-skins.md", "b\n")]);
        Self {
            repo,
            a,
            b,
            b2,
            c,
            d,
            book,
        }
    }
}

/// GitHub's answers: the pull request's CI runs, and each run's jobs.
#[derive(Default)]
struct Api {
    runs: Vec<Value>,
    jobs: Vec<(u64, Vec<Value>)>,
    answers: Vec<(String, Value)>,
}

fn job(name: &str, status: &str, conclusion: &str) -> Value {
    json!({"name": name, "status": status, "conclusion": conclusion})
}

/// The jobs of a run that ran its code jobs itself.
fn ran_itself() -> Vec<Value> {
    vec![
        job("changes / detect", "completed", "success"),
        job("reuse", "completed", "skipped"),
        job("test (ubuntu-latest)", "completed", "success"),
    ]
}

/// The jobs of a run that reused another.
fn reused() -> Vec<Value> {
    vec![
        job("changes / detect", "completed", "success"),
        job("reuse", "in_progress", ""),
        job("test (ubuntu-latest)", "completed", "skipped"),
    ]
}

/// The jobs of a run whose classifier failed: every job after it skipped.
fn classifier_failed() -> Vec<Value> {
    vec![
        job("changes / detect", "completed", "failure"),
        job("reuse", "completed", "skipped"),
        job("test (ubuntu-latest)", "completed", "skipped"),
    ]
}

impl Api {
    fn run(
        mut self,
        id: u64,
        head: &str,
        status: &str,
        conclusion: &str,
        jobs: Vec<Value>,
    ) -> Self {
        let conclusion = (!conclusion.is_empty()).then_some(conclusion);
        self.runs.push(json!({
            "id": id, "head_sha": head, "status": status, "conclusion": conclusion,
            "head_repository": {"full_name": FROM},
        }));
        self.jobs.push((id, jobs));
        self
    }

    fn answer(mut self, path: &str, value: Value) -> Self {
        self.answers.push((path.to_owned(), value));
        self
    }

    /// Writes each answer in `dir/api`, named as the stub `gh` names it.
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
                "actions/workflows/ci.yml/runs?branch={BRANCH}&event=pull_request&per_page=100"
            ),
            &json!({"workflow_runs": self.runs}),
        );
        for (id, jobs) in &self.jobs {
            answer(
                &format!("actions/runs/{id}/jobs?per_page=100"),
                &json!({"total_count": jobs.len(), "jobs": jobs}),
            );
        }
        for (path, value) in &self.answers {
            answer(path, value);
        }
    }

    /// Runs `ci-reuse.sh <command>` in `cwd` with `env`; gives its exit
    /// code, standard output and standard error.
    fn script(&self, command: &str, cwd: &Path, env: &[(&str, &str)]) -> (i32, String, String) {
        let dir = scratch();
        self.write(&dir);
        std::fs::create_dir_all(dir.join("bin")).unwrap();
        // Written by a child process, so no fork of this one holds it open
        // when bash runs it (ticket 3931).
        crate::test_exe::write_executable(&dir.join("bin/gh"), STUB_GH.as_bytes(), 0o700);
        let path = std::env::var_os("PATH").unwrap_or_default();
        let path = std::env::join_paths(
            std::iter::once(dir.join("bin")).chain(std::env::split_paths(&path)),
        )
        .unwrap();
        let mut run = bash();
        run.current_dir(cwd)
            .arg(root().join(SCRIPT))
            .arg(command)
            .env("PATH", path)
            .env("STUB_DIR", &dir)
            .env("GH_REPO", FROM)
            .env("POLL_SECONDS", "0")
            .env_remove("GITHUB_OUTPUT")
            .env_remove("GITHUB_STEP_SUMMARY");
        for (key, value) in env {
            run.env(key, value);
        }
        let out = run.output().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        (
            out.status.code().unwrap_or(-1),
            String::from_utf8(out.stdout).unwrap(),
            String::from_utf8(out.stderr).unwrap(),
        )
    }

    /// `decide` at `head`, as run `ME`: its two lines.
    fn decide(&self, history: &History, head: &str) -> String {
        let me = ME.to_string();
        let (code, out, err) = self.script(
            "decide",
            &history.repo,
            &[
                ("RUN_ID", &me),
                ("HEAD_SHA", head),
                ("HEAD_REF", BRANCH),
                ("HEAD_REPO", FROM),
            ],
        );
        assert_eq!(code, 0, "{err}");
        out
    }
}

/// The stub `gh`: answers `gh api repos/o/r/<path>` from `$STUB_DIR/api`.
const STUB_GH: &str = "#!/usr/bin/env bash\n\
printf '%s\\n' \"$*\" >> \"$STUB_DIR/calls\"\n\
if [ \"$1\" = api ]; then\n\
\x20 path=${2#repos/o/r/}\n\
\x20 file=\"$STUB_DIR/api/$(printf '%s' \"$path\" | tr -c 'A-Za-z0-9' '_')\"\n\
\x20 [ -f \"$file\" ] || { echo \"no fixture for $path\" >&2; exit 1; }\n\
\x20 cat \"$file\"\n\
\x20 exit 0\n\
fi\n\
exit 1\n";

fn decision(reuse: &str, supersede: &str) -> String {
    format!("reuse={reuse}\nsupersede={supersede}\n")
}

#[test]
fn a_first_run_reuses_nothing() {
    if !script_tools() {
        return;
    }
    let dir = scratch();
    let history = History::new(&dir);
    assert_eq!(
        Api::default().decide(&history, &history.a),
        decision("", "")
    );
}

#[test]
fn a_docs_push_reuses_the_last_run() {
    if !script_tools() {
        return;
    }
    let dir = scratch();
    let history = History::new(&dir);
    let api = Api::default().run(11, &history.a, "completed", "success", ran_itself());
    assert_eq!(api.decide(&history, &history.b), decision("11", ""));
}

#[test]
fn a_docs_push_lets_the_run_it_reuses_go_on_and_supersedes_the_older() {
    if !script_tools() {
        return;
    }
    let dir = scratch();
    let history = History::new(&dir);
    // Run 13 is going at b; 12, at a, is going too: one is reused, the
    // other cancelled. Another repository's run and a later run are no
    // runs of this pull request's past.
    let mut api = Api::default()
        .run(13, &history.b, "in_progress", "", ran_itself())
        .run(12, &history.a, "in_progress", "", ran_itself())
        .run(101, &history.b, "in_progress", "", ran_itself());
    api.runs.push(json!({
        "id": 9, "head_sha": history.b, "status": "in_progress", "conclusion": null,
        "head_repository": {"full_name": "fork/r"},
    }));
    assert_eq!(api.decide(&history, &history.b2), decision("13", "12"));
}

#[test]
fn a_cancelled_run_and_a_run_that_reused_are_passed_over() {
    if !script_tools() {
        return;
    }
    let dir = scratch();
    let history = History::new(&dir);
    let api = Api::default()
        .run(14, &history.b, "in_progress", "", reused())
        .run(13, &history.b, "completed", "cancelled", ran_itself())
        .run(12, &history.a, "completed", "failure", ran_itself());
    // A failed run is reused too: its code is this one's, so is its result.
    assert_eq!(api.decide(&history, &history.b2), decision("12", "14"));
}

#[test]
fn a_run_whose_classifier_failed_checked_no_code_and_is_passed_over() {
    if !script_tools() {
        return;
    }
    let dir = scratch();
    let history = History::new(&dir);
    // Run 12's code jobs all skipped after its `changes` failed: reusing it
    // would pass with no code checked.
    let api = Api::default()
        .run(12, &history.b, "completed", "failure", classifier_failed())
        .run(11, &history.a, "completed", "success", ran_itself());
    assert_eq!(api.decide(&history, &history.b2), decision("11", ""));
    let api = Api::default().run(12, &history.b, "completed", "failure", classifier_failed());
    assert_eq!(api.decide(&history, &history.b2), decision("", ""));
}

#[test]
fn a_code_change_reuses_nothing_and_supersedes_every_run_going() {
    if !script_tools() {
        return;
    }
    let dir = scratch();
    let history = History::new(&dir);
    let api = Api::default()
        .run(13, &history.b, "queued", "", ran_itself())
        .run(12, &history.a, "in_progress", "", ran_itself())
        .run(11, &history.a, "completed", "success", ran_itself());
    assert_eq!(api.decide(&history, &history.c), decision("", "13 12"));
}

#[test]
fn a_path_only_the_crates_rule_reads_ends_the_walk() {
    if !script_tools() {
        return;
    }
    let dir = scratch();
    let history = History::new(&dir);
    let api = Api::default().run(11, &history.b, "completed", "success", ran_itself());
    assert_eq!(api.decide(&history, &history.d), decision("", ""));
}

#[test]
fn a_page_the_tests_read_ends_the_walk_after_a_failed_run() {
    if !script_tools() {
        return;
    }
    let dir = scratch();
    let history = History::new(&dir);
    // PR #1057: run 11 failed on the book's check in xtask's tests, and a
    // push that fixed only the book reused that failure (ticket 4236). A
    // green run is not reused either: the page could break the check.
    let failed = Api::default().run(11, &history.b, "completed", "failure", ran_itself());
    assert_eq!(failed.decide(&history, &history.book), decision("", ""));
    let passed = Api::default().run(11, &history.b, "completed", "success", ran_itself());
    assert_eq!(passed.decide(&history, &history.book), decision("", ""));
}

#[test]
fn a_head_that_cant_be_fetched_ends_the_walk() {
    if !script_tools() {
        return;
    }
    let dir = scratch();
    let history = History::new(&dir);
    let gone = "0123456789abcdef0123456789abcdef01234567";
    let api = Api::default()
        .run(12, gone, "in_progress", "", ran_itself())
        .run(11, &history.a, "completed", "success", ran_itself());
    assert_eq!(api.decide(&history, &history.b), decision("", "12"));
}

#[test]
fn decide_writes_its_outputs() {
    if !script_tools() {
        return;
    }
    let dir = scratch();
    let history = History::new(&dir);
    let output = dir.join("output");
    let api = Api::default().run(11, &history.a, "completed", "success", ran_itself());
    let me = ME.to_string();
    let output_path = output.to_str().unwrap();
    let (code, _, err) = api.script(
        "decide",
        &history.repo,
        &[
            ("RUN_ID", &me),
            ("HEAD_SHA", &history.b),
            ("HEAD_REF", BRANCH),
            ("HEAD_REPO", FROM),
            ("GITHUB_OUTPUT", output_path),
        ],
    );
    assert_eq!(code, 0, "{err}");
    assert_eq!(std::fs::read_to_string(output).unwrap(), decision("11", ""));
}

const JOBS: &str = "lint test export api-label";

/// A finished run 11, its jobs, and flaky-rerun.yml's runs at its head.
fn finished(conclusion: &str, attempt: u64, jobs: &[Value], flaky: &[Value]) -> Api {
    Api::default()
        .answer(
            "actions/runs/11",
            json!({
                "status": "completed", "conclusion": conclusion, "run_attempt": attempt,
                "head_sha": "abc", "updated_at": "2026-12-15T04:00:00Z",
            }),
        )
        .answer(
            "actions/workflows/flaky-rerun.yml/runs?head_sha=abc&event=workflow_run&per_page=20",
            json!({"workflow_runs": flaky}),
        )
        .answer(
            "actions/runs/11/jobs?per_page=100",
            json!({"total_count": jobs.len(), "jobs": jobs}),
        )
}

fn wait(api: &Api) -> (i32, String) {
    let dir = scratch();
    let (code, _, err) = api.script("wait", &dir, &[("REUSE", "11"), ("JOBS", JOBS)]);
    (code, err)
}

#[test]
fn wait_passes_when_the_code_jobs_passed_whatever_the_docs_jobs_did() {
    if !script_tools() {
        return;
    }
    let api = finished(
        "failure",
        2,
        &[
            job("lint", "completed", "success"),
            job("test (ubuntu-latest)", "completed", "success"),
            job("export / build", "completed", "skipped"),
            job("tickets", "completed", "failure"),
            job("ci-result", "completed", "failure"),
        ],
        &[],
    );
    let (code, err) = wait(&api);
    assert_eq!(code, 0, "{err}");
}

#[test]
fn wait_fails_naming_each_code_job_that_failed_or_was_cancelled() {
    if !script_tools() {
        return;
    }
    // A first attempt that failed, whose flaky re-run decided nothing.
    let api = finished(
        "failure",
        1,
        &[
            job("lint", "completed", "success"),
            job("test (windows-latest)", "completed", "failure"),
            job("export / build", "completed", "cancelled"),
            job("api-label", "completed", "timed_out"),
            job("tickets", "completed", "success"),
        ],
        &[json!({"created_at": "2026-12-15T04:00:05Z", "status": "completed"})],
    );
    let (code, err) = wait(&api);
    assert_eq!(code, 1, "{err}");
    for line in [
        "test (windows-latest): failure",
        "export / build: cancelled",
        "api-label: timed_out",
    ] {
        assert!(err.contains(line), "{line} not in {err}");
    }
    assert!(!err.contains("lint:"), "{err}");
}

// -- what a reused run's code jobs read is code (ticket 4236) --

/// The literals of the other crates that name a docs or site path but no
/// file their code reads in this repository, each with why: `(source,
/// literal, why)`.
const NOT_READ: &[(&str, &str, &str)] = &[
    (
        "crates/cli/src/catalog.rs",
        ".claude/skills",
        "a game's own skills folder, which `shuyi modules` writes in the game",
    ),
    (
        "crates/cli/src/project.rs",
        "tickets",
        "a game's leak check's default prefix of the files it doesn't search, never read",
    ),
    (
        "crates/cli/src/check_leaks/tests.rs",
        "tickets/README.md",
        "a file of a scratch game",
    ),
    (
        "crates/cli/src/contract/add/rules.rs",
        "AGENTS.md",
        "the rules part's file, embedded from templates/, and written into a game",
    ),
    (
        "crates/cli/src/contract/add/rules.rs",
        "CLAUDE.md",
        "the rules part's file, embedded from templates/, and written into a game",
    ),
    (
        "crates/cli/src/template/tests.rs",
        "CLAUDE.md",
        "a made game's file, read in its plan, from a part of templates/",
    ),
    (
        "crates/cli/tests/it/rules.rs",
        "AGENTS.md",
        "a made game's file, read in its scratch folder",
    ),
    (
        "crates/cli/tests/it/rules.rs",
        "CLAUDE.md",
        "a made game's file, read in its scratch folder",
    ),
    (
        "crates/cli/src/contract/new/tests.rs",
        "AGENTS.md",
        "a new game's file, read in its scratch folder",
    ),
    (
        "crates/cli/src/contract/new/tests.rs",
        "tickets",
        "a new game's folder, read in its scratch folder",
    ),
    (
        "crates/cli/src/contract/new/questions/tests.rs",
        "AGENTS.md",
        "a new game's file, read in its scratch folder",
    ),
    (
        "crates/cli/src/contract/new/questions/tests.rs",
        ".claude/skills",
        "a new game's folder, read in its scratch folder",
    ),
    (
        "crates/cli/tests/it/skills.rs",
        ".claude/skills",
        "a scratch game's skills folder",
    ),
    (
        "crates/cli/src/expect/tests.rs",
        "AGENTS.md",
        "a scratch game's file",
    ),
    (
        "crates/cli/src/template/tests.rs",
        "AGENTS.md",
        "the template's plan's file, never the repository's",
    ),
    (
        "crates/cli/src/template/tests.rs",
        ".claude/skills",
        "the template's plan's folder, never the repository's",
    ),
    (
        "crates/cli/tests/it/modules.rs",
        ".claude/skills",
        "a scratch game's folder",
    ),
    (
        "crates/cli/tests/it/registry.rs",
        ".claude/skills",
        "a scratch game's folder",
    ),
    (
        "examples/hello-grid/tests/it/contract.rs",
        "AGENTS.md",
        "a scratch game's file",
    ),
];

/// The repository's tracked paths, `/`-separated.
fn tracked_paths(root: &Path) -> std::collections::BTreeSet<String> {
    let out = git(root, &["ls-files", "-z"]);
    out.split('\0')
        .filter(|p| !p.is_empty())
        .map(str::to_owned)
        .collect()
}

/// `path` with its `.` and `..` folded, or none when it leaves the root.
fn folded(path: &str) -> Option<String> {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            part => parts.push(part),
        }
    }
    Some(parts.join("/"))
}

/// The double-quoted literals of `line` that could be a path: letters,
/// digits, `_`, `-`, `.` and `/`, with a `/` or a `.md` end.
fn path_literals(line: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let mut rest = line;
    while let Some(start) = rest.find('"') {
        let after = &rest[start + 1..];
        let Some(end) = after.find('"') else { break };
        let text = &after[..end];
        if !text.is_empty()
            && text
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "_-./".contains(c))
            && (text.contains('/')
                || Path::new(text)
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("md")))
        {
            found.push(text);
        }
        rest = &after[end + 1..];
    }
    found
}

/// Whether the classifier's script holds `path` to be code: one of its
/// outputs is true for it, as `ci_touches_code` reads them.
fn is_code(script: &str, path: &str) -> bool {
    crate::gates::classify(script, &[path.to_owned()])
        .unwrap()
        .values()
        .any(|on| *on)
}

/// Each `.rs` file under `folder`, but `target` folders.
fn rust_files(folder: &Path, files: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            if path.file_name().is_some_and(|n| n != "target") {
                rust_files(&path, files);
            }
        } else if path.extension().is_some_and(|e| e == "rs") {
            files.push(path);
        }
    }
}

/// Each literal of the crates under `root` (but xtask) and the examples
/// that names a tracked path holding a file not code: `source:line:
/// literal (a file it holds)`, `NOT_READ`'s `(source, literal)` pairs
/// passed over (a literal's ending `/` aside), with the pairs of
/// `NOT_READ` that matched none.
fn docs_the_crates_name(
    root: &Path,
    script: &str,
    not_read: &[(&str, &str, &str)],
) -> (Vec<String>, Vec<String>) {
    let tracked = tracked_paths(root);
    let folders: std::collections::BTreeSet<String> = tracked
        .iter()
        .flat_map(|t| t.match_indices('/').map(move |(at, _)| t[..at].to_owned()))
        .collect();
    let mut files = Vec::new();
    for top in ["crates", "examples"] {
        for entry in std::fs::read_dir(root.join(top)).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() && path.file_name().is_some_and(|n| n != "xtask") {
                rust_files(&path, &mut files);
            }
        }
    }
    files.sort();
    let mut found = Vec::new();
    let mut used = std::collections::BTreeSet::new();
    for file in files {
        let source = file
            .strip_prefix(root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        let package: String = source.split('/').take(2).collect::<Vec<_>>().join("/");
        let folder = source.rsplit_once('/').map_or("", |(f, _)| f).to_owned();
        let text = std::fs::read_to_string(&file).unwrap();
        for (at, line) in text.lines().enumerate() {
            for literal in path_literals(line) {
                // From the root, the package (a test's working folder) or
                // the file's folder (`include_str!`).
                let named = [
                    folded(literal),
                    folded(&format!("{package}/{literal}")),
                    folded(&format!("{folder}/{literal}")),
                ]
                .into_iter()
                .flatten()
                .find_map(|path| {
                    if !tracked.contains(&path) && !folders.contains(&path) {
                        return None;
                    }
                    let prefix = format!("{path}/");
                    let held: Vec<&String> = tracked
                        .iter()
                        .filter(|t| **t == path || t.starts_with(&prefix))
                        .collect();
                    (!held.is_empty()).then_some((path, held))
                });
                let Some((path, held)) = named else { continue };
                let Some(docs) = held.into_iter().find(|t| !is_code(script, t)) else {
                    continue;
                };
                let literal = literal.trim_end_matches('/');
                if not_read
                    .iter()
                    .any(|(s, l, _)| *s == source && *l == literal)
                {
                    used.insert((source.clone(), literal.to_owned()));
                    continue;
                }
                found.push(format!(
                    "{source}:{}: \"{literal}\" names {path}, and {docs} in it is not code",
                    at + 1
                ));
            }
        }
    }
    let stale = not_read
        .iter()
        .filter(|(s, l, _)| !used.contains(&((*s).to_owned(), (*l).to_owned())))
        .map(|(s, l, _)| format!("{s}: \"{l}\""))
        .collect();
    (found, stale)
}

/// Guard (ticket 4236): a docs push reuses no result that read the docs it
/// changed. Each path the other crates name is code, or `NOT_READ` says
/// why their code never reads it here; an entry that matches nothing is
/// stale.
#[test]
fn the_paths_the_crates_name_are_code() {
    let root = root();
    let script = std::fs::read_to_string(root.join(crate::gates::CLASSIFIER)).unwrap();
    let (found, stale) = docs_the_crates_name(&root, &script, NOT_READ);
    assert!(
        found.is_empty(),
        "a crate names a path `{}` classes docs or site, so a docs push would reuse a run \
         whose tests or build read it: class it `code` there, or add it to NOT_READ with \
         why nothing reads it (ticket 4236):\n{}",
        crate::gates::CLASSIFIER,
        found.join("\n")
    );
    assert!(
        stale.is_empty(),
        "NOT_READ entries that match nothing:\n{}",
        stale.join("\n")
    );
}

/// The guard fails on a page the book's tests read when the classifier
/// doesn't class it `code`, as it did before ticket 4236.
#[test]
fn the_guard_fails_a_page_the_classifier_calls_site() {
    let root = root();
    let script = std::fs::read_to_string(root.join(crate::gates::CLASSIFIER)).unwrap();
    let before = script.replace("|site/content/learn/*", "");
    assert_ne!(before, script, "the classifier's line for the book's pages");
    let (found, _) = docs_the_crates_name(&root, &before, NOT_READ);
    assert!(
        found
            .iter()
            .any(|f| f.starts_with("crates/cli/build/embedded.rs:")
                && f.contains("site/content/learn")),
        "{found:?}"
    );
    assert_eq!(
        path_literals(r#"x(".claude/skills", "a b", "AGENTS.md", "no", "../../site/x")"#),
        [".claude/skills", "AGENTS.md", "../../site/x"]
    );
    assert_eq!(folded("crates/cli/../../site"), Some("site".to_owned()));
    assert_eq!(folded("crates/../.."), None);
}

/// What `shuyi`'s build reads is code: a server built from other inputs
/// would answer differently (ticket 4236).
#[cfg(feature = "engine")]
#[test]
fn what_shuyis_build_reads_is_code() {
    let root = root();
    let script = std::fs::read_to_string(root.join(crate::gates::CLASSIFIER)).unwrap();
    let tracked = tracked_paths(&root);
    for input in shuyi_cli::mcp::forward::origin::INPUTS {
        if input.starts_with(':') {
            continue;
        }
        let prefix = format!("{input}/");
        let held: Vec<&String> = tracked
            .iter()
            .filter(|t| *t == input || t.starts_with(&prefix))
            .collect();
        assert!(!held.is_empty(), "{input} holds no tracked file");
        let docs: Vec<&&String> = held.iter().filter(|t| !is_code(&script, t)).collect();
        assert!(docs.is_empty(), "{input}: not code: {docs:?}");
    }
}

/// The skill pack's `waits_for` ids are open tickets: the check the cli's
/// `the_skill_pack_passes_check_skills` made with the tickets, here so that
/// it runs on every push (ticket 4236).
#[cfg(feature = "engine")]
#[test]
fn the_skill_pack_waits_only_for_open_tickets() {
    use shuyi_cli::skills::{self, Against, Pack};
    let root = root();
    let pack = Pack::read(&root.join(skills::PACK)).unwrap();
    let mut against = Against::this_shuyi(Some(&root.join("tickets/open"))).unwrap();
    against.engine_pack = true;
    let problems: Vec<String> = skills::check(&pack, &against)
        .iter()
        .map(|p| format!("skills/{p}"))
        .collect();
    assert!(
        problems.is_empty(),
        "fix each skill (`cargo run -p shuyi-cli -- check-skills skills --tickets \
         tickets/open` lists them):\n{}",
        problems.join("\n")
    );
}
