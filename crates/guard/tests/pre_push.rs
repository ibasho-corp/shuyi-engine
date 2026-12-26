//! The pre-push hook's refusal of a forced update (ticket 3741):
//! `scripts/git-hooks/forced-updates` over a new branch, a fast-forward, a
//! forced update and a deletion.

mod common;

use std::path::Path;
use std::process::Command;

const NONE: &str = "0000000000000000000000000000000000000000";

fn git(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap_or_else(|e| panic!("git doesn't run: {e}"));
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
}

/// `forced-updates` fed `lines` in `repo`: its exit code and stderr.
fn check(repo: &Path, lines: &str) -> (i32, String) {
    let output = common::run(
        Command::new(common::sh())
            .arg(common::root().join("scripts/git-hooks/forced-updates"))
            .current_dir(repo),
        lines,
    );
    (
        output.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

#[test]
fn only_a_forced_update_and_deleting_main_are_refused() {
    let repo = common::scratch("pre-push");
    git(&repo, &["init", "-q", "--initial-branch=main"]);
    let commit = |message: &str| {
        git(&repo, &["commit", "-q", "--allow-empty", "-m", message]);
        git(&repo, &["rev-parse", "HEAD"])
    };
    let a = commit("a");
    let b = commit("b");
    git(&repo, &["checkout", "-q", "-b", "side", &a]);
    let c = commit("c");

    let line = |local: &str, remote: &str| format!("refs/heads/x {local} refs/heads/x {remote}\n");
    // A new branch, and a fast-forward.
    assert_eq!(check(&repo, &line(&b, NONE)).0, 0);
    assert_eq!(check(&repo, &line(&b, &a)).0, 0);
    // A forced update: the remote's commit isn't in what is pushed.
    let (code, stderr) = check(&repo, &line(&c, &b));
    assert_eq!(code, 1, "{stderr}");
    assert!(stderr.contains("is not in what this pushes"), "{stderr}");
    // A remote commit this clone never fetched is no ancestor either.
    let unknown = "1234567890123456789012345678901234567890";
    assert_eq!(check(&repo, &line(&b, unknown)).0, 1);
    // Deleting main is refused; deleting another branch passes.
    let (code, stderr) = check(&repo, &format!("(delete) {NONE} refs/heads/main {a}\n"));
    assert_eq!(code, 1);
    assert!(stderr.contains("deletes main"), "{stderr}");
    assert_eq!(
        check(&repo, &format!("(delete) {NONE} refs/heads/x {a}\n")).0,
        0
    );
    // One forced ref among several refuses the push.
    let both = format!("{}{}", line(&b, &a), line(&c, &b));
    assert_eq!(check(&repo, &both).0, 1);
    let _ = std::fs::remove_dir_all(repo);
}
