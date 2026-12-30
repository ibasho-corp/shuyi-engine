use std::cell::RefCell;

use serde_json::json;

use super::*;
use crate::api::Ran;

const TIP: &str = "ba5e";
const HEAD: &str = "4ead";
const EARLY: &str = "2026-12-28T11:00:00Z";

/// A check run of `name` that ended `conclusion`, the `id`th.
fn run_of(id: u64, name: &str, conclusion: &str) -> Value {
    json!({"name": name, "status": "COMPLETED", "conclusion": conclusion,
           "databaseId": id, "startedAt": EARLY, "checkSuite": {"workflowRun": null}})
}

fn running(id: u64, name: &str) -> Value {
    json!({"name": name, "status": "QUEUED", "conclusion": null,
           "databaseId": id, "startedAt": null, "checkSuite": {"workflowRun": null}})
}

fn status(name: &str, state: &str) -> Value {
    json!({"context": name, "state": state, "createdAt": EARLY})
}

/// `git` and `gh` answering for one pull request, ready as it is.
struct Fake {
    state: &'static str,
    pull: Value,
    checks: Vec<Value>,
    /// Checks a page, and what `totalCount` says past what is listed.
    page: usize,
    extra: usize,
    threads: Vec<bool>,
    fork: bool,
    /// What `git merge-tree` prints, with its exit code.
    merges: (i32, &'static str),
    fails: Option<&'static str>,
    calls: RefCell<Vec<String>>,
}

impl Fake {
    fn new() -> Self {
        Self {
            state: "OPEN",
            pull: json!({
                "number": 9, "state": "OPEN", "isDraft": false,
                "mergeable": "MERGEABLE", "baseRefName": "main", "headRefOid": HEAD,
                "baseRef": {"target": {"committedDate": "2026-12-28T10:00:00Z"}},
                "potentialMergeCommit": {"parents": {"nodes": [{"oid": TIP}, {"oid": HEAD}]}},
            }),
            checks: vec![
                run_of(1, "ci-result", "SUCCESS"),
                run_of(2, "test", "SUCCESS"),
            ],
            page: 100,
            extra: 0,
            threads: vec![true],
            fork: false,
            merges: (0, "7ree\n"),
            fails: None,
            calls: RefCell::default(),
        }
    }

    fn state(mut self, state: &'static str) -> Self {
        self.state = state;
        self.pull["state"] = json!(state);
        self
    }

    fn set(mut self, key: &str, value: Value) -> Self {
        self.pull[key] = value;
        self
    }

    fn check(mut self, check: Value) -> Self {
        self.checks.push(check);
        self
    }

    fn says(&self) -> String {
        run(Path::new("."), "t1", self).map_or_else(|e| format!("error: {e}"), |v| v.text())
    }
}

fn after<'a>(args: &[&'a str], key: &str) -> Option<&'a str> {
    args.iter().find_map(|a| a.strip_prefix(key))
}

impl Runner for Fake {
    fn run(&self, _: &Path, program: &str, args: &[&str]) -> Result<Ran, String> {
        self.calls.borrow_mut().push(args.join(" "));
        let ran = |code: i32, stdout: String| {
            Ok(Ran {
                ok: code == 0,
                code: Some(code),
                stdout,
                stderr: "it broke".to_owned(),
            })
        };
        if self.fails == Some(program) {
            return ran(1, String::new());
        }
        let data = |repository: Value| json!({"data": {"repository": repository}}).to_string();
        match (program, args) {
            ("git", ["remote", ..]) => ran(0, "https://github.com/o/r.git\n".to_owned()),
            ("git", ["ls-remote", ..]) => ran(0, format!("{TIP}\trefs/heads/main\n")),
            ("git", ["cat-file", ..]) => ran(0, String::new()),
            ("git", ["merge-tree", ..]) => ran(self.merges.0, self.merges.1.to_owned()),
            ("gh", _) => {
                let query = after(args, "query=").unwrap_or_default();
                if query.contains("headRefName") {
                    let owner = if self.fork { "fork/r" } else { "o/r" };
                    let nodes = json!([{"number": 9, "state": self.state,
                        "headRepository": {"nameWithOwner": owner}}]);
                    ran(0, data(json!({"pullRequests": {"nodes": nodes}})))
                } else if query.contains("reviewThreads") {
                    let nodes: Vec<Value> = self
                        .threads
                        .iter()
                        .map(|r| json!({"isResolved": r}))
                        .collect();
                    let page = json!({"totalCount": nodes.len(), "nodes": nodes,
                        "pageInfo": {"hasNextPage": false, "endCursor": null}});
                    ran(0, data(json!({"pullRequest": {"reviewThreads": page}})))
                } else if query.contains("statusCheckRollup") {
                    let from: usize = after(args, "after=")
                        .and_then(|a| a.parse().ok())
                        .unwrap_or(0);
                    let to = (from + self.page).min(self.checks.len());
                    let page = json!({"totalCount": self.checks.len() + self.extra,
                        "nodes": self.checks[from..to],
                        "pageInfo": {"hasNextPage": to < self.checks.len(),
                                     "endCursor": to.to_string()}});
                    let rollup = json!({"statusCheckRollup": {"contexts": page}});
                    ran(0, data(json!({"object": rollup})))
                } else {
                    ran(0, data(json!({"pullRequest": self.pull})))
                }
            }
            _ => ran(1, String::new()),
        }
    }
}

#[test]
fn with_nothing_open_it_is_ready_and_nothing_is_merged_here() {
    let fake = Fake::new();
    assert_eq!(fake.says(), "ready");
    let calls = fake.calls.borrow();
    assert!(!calls.iter().any(|c| c.contains("merge-tree")), "{calls:?}");
}

#[test]
fn no_pull_request_or_one_not_open_needs_a_fix() {
    let mut fork = Fake::new();
    fork.fork = true;
    assert_eq!(fork.says(), "not-ready no pull request");
    assert_eq!(
        Fake::new().state("CLOSED").says(),
        "not-ready it was closed unmerged"
    );
    assert_eq!(
        Fake::new().state("MERGED").says(),
        "not-ready it is merged already"
    );
    assert_eq!(
        Fake::new().set("isDraft", json!(true)).says(),
        "not-ready it is a draft"
    );
}

#[test]
fn a_failed_cancelled_or_timed_out_check_is_named() {
    for conclusion in ["FAILURE", "CANCELLED", "TIMED_OUT"] {
        let fake = Fake::new().check(run_of(3, "lint", conclusion));
        assert_eq!(fake.says(), "not-ready failed: lint");
    }
    let fake = Fake::new()
        .check(status("deploy", "FAILURE"))
        .check(running(4, "slow"));
    assert_eq!(fake.says(), "not-ready failed: deploy");
}

#[test]
fn a_conflict_is_gits() {
    let stale = || {
        Fake::new()
            .set("mergeable", json!("UNKNOWN"))
            .set("potentialMergeCommit", Value::Null)
    };
    let mut fake = stale();
    fake.merges = (1, "7ree\na.rs\n");
    assert_eq!(fake.says(), "not-ready conflicts with main");
    // Git couldn't try: GitHub's `CONFLICTING` stands.
    let mut fake = stale().set("mergeable", json!("CONFLICTING"));
    fake.merges = (128, "");
    assert_eq!(fake.says(), "not-ready conflicts with main");
}

#[test]
fn an_open_review_thread_needs_an_answer() {
    let mut fake = Fake::new();
    fake.threads = vec![false];
    assert_eq!(fake.says(), "not-ready 1 review thread open");
    fake.threads = vec![false, true, false];
    assert_eq!(fake.says(), "not-ready 2 review threads open");
}

#[test]
fn a_check_running_or_no_ci_result_is_pending() {
    let fake = Fake::new().check(running(3, "slow"));
    assert_eq!(fake.says(), "pending running: slow");
    let none = "pending ci-result hasn't reported on the head commit";
    let mut fake = Fake::new();
    fake.checks = vec![run_of(2, "test", "SUCCESS")];
    assert_eq!(fake.says(), none);
    fake.checks = vec![run_of(1, "ci-result", "SKIPPED")];
    assert_eq!(fake.says(), none);
    fake.checks = vec![running(1, "ci-result")];
    assert_eq!(fake.says(), "pending running: ci-result");
    fake.checks = vec![run_of(1, "ci-result", "FAILURE")];
    assert_eq!(fake.says(), "not-ready failed: ci-result");
}

/// GitHub's answer counts only for the base's tip and this head.
#[test]
fn only_githubs_merge_answer_being_behind_settles() {
    let settling = "pending GitHub hasn't worked out yet whether it merges\nsettling";
    let older = json!({"parents": {"nodes": [{"oid": "01d"}, {"oid": HEAD}]}});
    let fake = Fake::new().set("potentialMergeCommit", older);
    assert_eq!(fake.says(), settling);
    let fake = Fake::new().set("mergeable", json!("UNKNOWN"));
    assert_eq!(fake.says(), settling);
}

#[test]
fn a_main_that_moved_is_a_note_after_a_clean_merge() {
    let moved = json!({"target": {"committedDate": "2026-12-28T12:00:00Z"}});
    assert_eq!(
        Fake::new().set("baseRef", moved).says(),
        "ready no conflict; main moved since its checks ran, and they did not run again"
    );
}

#[test]
fn a_check_counts_as_it_last_ran() {
    // Failed, then passed on its re-run; and the other way round.
    let fake = Fake::new()
        .check(run_of(5, "lint", "SUCCESS"))
        .check(run_of(3, "lint", "FAILURE"));
    assert_eq!(fake.says(), "ready");
    // A re-run queued after a pass has no start yet, and is the newest.
    let fake = Fake::new().check(running(8, "test"));
    assert_eq!(fake.says(), "pending running: test");
}

#[test]
fn coderabbits_check_changes_no_answer() {
    for state in ["PENDING", "FAILURE", "ERROR"] {
        assert_eq!(
            Fake::new().check(status("CodeRabbit", state)).says(),
            "ready"
        );
    }
    let fake = Fake::new().check(run_of(3, "CodeRabbit", "FAILURE"));
    assert_eq!(fake.says(), "ready");
}

#[test]
fn every_page_is_read_and_a_list_cut_short_is_never_ready() {
    let mut fake = Fake::new().check(run_of(3, "late", "FAILURE"));
    fake.page = 1;
    assert_eq!(fake.says(), "not-ready failed: late");
    let mut fake = Fake::new();
    fake.extra = 1;
    assert_eq!(
        fake.says(),
        "pending not every check and review thread was read"
    );
    let mut fake = Fake::new();
    fake.page = 1;
    for id in 0..u64::try_from(PAGES).unwrap_or_default() {
        fake = fake.check(run_of(10 + id, &format!("leg{id}"), "SUCCESS"));
    }
    assert_eq!(
        fake.says(),
        "pending not every check and review thread was read"
    );
}

#[test]
fn a_git_or_gh_that_fails_is_an_error() {
    for program in ["git", "gh"] {
        let mut fake = Fake::new();
        fake.fails = Some(program);
        let said = fake.says();
        assert!(
            said.starts_with("error:") && said.contains("it broke"),
            "{said}"
        );
    }
}
