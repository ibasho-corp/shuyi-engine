//! `next-id` against a bare repository in a temporary folder as `origin`,
//! with two clones and a fixed list in place of `gh pr list`: no network
//! (ticket 3564).

use std::cell::Cell;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::*;

/// A temporary folder holding a bare `remote.git`, whose `main` has
/// tickets 3501 and 3502 and ADR-0010, and clones of it; removed when
/// dropped.
pub(crate) struct Remote {
    dir: PathBuf,
}

static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

impl Remote {
    pub(crate) fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "xtask-ids-{name}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        git(
            &dir,
            &[
                "init",
                "-q",
                "--bare",
                "--initial-branch=main",
                "remote.git",
            ],
        );
        let remote = Self { dir };
        // The fixture's own hooks, whatever a global `core.hooksPath` says.
        let hooks = remote.hooks();
        fs::create_dir_all(&hooks).unwrap();
        git(
            &remote.bare(),
            &["config", "core.hooksPath", hooks.to_str().unwrap()],
        );
        let seed = remote.clone_as("seed");
        for path in [
            "tickets/open/3501-a.md",
            "tickets/done/3502-b.md",
            "docs/adr/0010-c.md",
        ] {
            commit_file(&seed, path);
        }
        git(&seed, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
        remote
    }

    /// A clone of the remote, in `name`, on a branch `t<name>`.
    pub(crate) fn clone_as(&self, name: &str) -> PathBuf {
        git(&self.dir, &["clone", "-q", "remote.git", name]);
        let clone = self.dir.join(name);
        git(&clone, &["config", "user.name", "test"]);
        git(&clone, &["config", "user.email", "test@example.invalid"]);
        let none = self.dir.join("no-hooks");
        fs::create_dir_all(&none).unwrap();
        git(
            &clone,
            &["config", "core.hooksPath", none.to_str().unwrap()],
        );
        git(&clone, &["checkout", "-q", "-b", &format!("t{name}")]);
        clone
    }

    pub(crate) fn bare(&self) -> PathBuf {
        self.dir.join("remote.git")
    }
    /// The bare repository's hooks, as its `core.hooksPath` names them.
    pub(crate) fn hooks(&self) -> PathBuf {
        self.dir.join("remote-hooks")
    }

    /// Installs `script` as the bare repository's `pre-receive` hook.
    pub(crate) fn pre_receive(&self, script: &str) {
        let hook = self.hooks().join("pre-receive");
        crate::test_exe::write_executable(&hook, script.as_bytes(), 0o755);
    }

    /// The names of the reserved refs on the remote.
    pub(crate) fn refs(&self) -> Vec<String> {
        git(
            &self.bare(),
            &["for-each-ref", "--format=%(refname)", "refs/shuyi/"],
        )
        .lines()
        .map(str::to_string)
        .collect()
    }
}

impl Drop for Remote {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

pub(crate) fn git(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// Commits a file at `path` in `clone`.
pub(crate) fn commit_file(clone: &Path, path: &str) {
    let file = clone.join(path);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, "# x\n").unwrap();
    git(clone, &["add", path]);
    git(clone, &["commit", "-q", "-m", path]);
}

/// Merges a file at `path` into the remote's `main`, from `clone`.
fn merge_to_main(clone: &Path, path: &str) {
    git(clone, &["fetch", "-q", "origin", "main"]);
    git(clone, &["checkout", "-q", "--detach", "origin/main"]);
    commit_file(clone, path);
    git(clone, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
}

/// The open PRs when there are none.
fn no_prs() -> impl Fn() -> Result<Vec<OpenPr>, String> {
    || Ok(Vec::new())
}

fn owner(name: &str) -> String {
    format!("o/r:t{name}")
}

fn next(
    root: &Path,
    prs: &dyn Fn() -> Result<Vec<OpenPr>, String>,
    kind: &Kind,
    count: u32,
    dry_run: bool,
) -> Outcome {
    let repo = Repo {
        root,
        open_prs: prs,
    };
    run(&repo, kind, count, dry_run, Ok(owner("me")))
}

fn ticket() -> Kind {
    Kind::Ticket("35".into())
}

#[test]
fn two_runs_get_two_numbers_and_both_refs_exist() {
    let remote = Remote::new("two");
    let a = remote.clone_as("a");
    let b = remote.clone_as("b");
    let first = next(&a, &no_prs(), &ticket(), 1, false);
    let second = next(&b, &no_prs(), &ticket(), 1, false);
    assert_eq!(first.numbers, ["3503"], "{first:?}");
    assert_eq!(second.numbers, ["3504"], "{second:?}");
    assert_eq!((first.errors.len(), second.errors.len()), (0, 0));
    assert_eq!(
        remote.refs(),
        ["refs/shuyi/ids/ticket/3503", "refs/shuyi/ids/ticket/3504"]
    );
    let adr_a = next(&a, &no_prs(), &Kind::Adr, 1, false);
    let adr_b = next(&b, &no_prs(), &Kind::Adr, 1, false);
    assert_eq!(
        (adr_a.numbers, adr_b.numbers),
        (vec!["0011".to_string()], vec!["0012".to_string()])
    );
}

#[test]
fn a_count_takes_increasing_numbers_and_a_second_run_others() {
    let remote = Remote::new("count");
    let a = remote.clone_as("a");
    let b = remote.clone_as("b");
    let first = next(&a, &no_prs(), &ticket(), 3, false);
    assert_eq!(first.numbers, ["3503", "3504", "3505"], "{first:?}");
    let second = next(&b, &no_prs(), &ticket(), 3, false);
    assert_eq!(second.numbers, ["3506", "3507", "3508"], "{second:?}");
    assert_eq!(remote.refs().len(), 6);
}

#[test]
fn a_dry_run_skips_reserved_numbers_and_creates_no_ref() {
    let remote = Remote::new("dry");
    let a = remote.clone_as("a");
    let b = remote.clone_as("b");
    // With no ref, what `next-id` printed before it reserved.
    assert_eq!(next(&b, &no_prs(), &ticket(), 1, true).numbers, ["3503"]);
    next(&a, &no_prs(), &ticket(), 1, false);
    let dry = next(&b, &no_prs(), &ticket(), 2, true);
    assert_eq!(dry.numbers, ["3504", "3505"], "{dry:?}");
    assert_eq!(remote.refs(), ["refs/shuyi/ids/ticket/3503"]);
}

#[test]
fn a_lost_race_takes_the_next_number_and_a_sixth_fails() {
    let remote = Remote::new("lost");
    let a = remote.clone_as("a");
    let b = remote.clone_as("b");
    // Another run creates the refs after this one read them: on the first
    // list of the PRs, which comes after the refs' list.
    let calls = Cell::new(0);
    let racer = |count: u32| {
        let calls = &calls;
        let a = a.clone();
        move || {
            calls.set(calls.get() + 1);
            if calls.get() == 1 {
                for n in 0..count {
                    let name = IdKind::Ticket.ref_name(3503 + n);
                    refs::create(&a, &name, &owner("a")).unwrap();
                }
            }
            Ok(Vec::new())
        }
    };
    let once = racer(1);
    let won = next(&b, &once, &ticket(), 1, false);
    assert_eq!(won.numbers, ["3504"], "{won:?}");
    for name in remote.refs() {
        git(&remote.bare(), &["update-ref", "-d", &name]);
    }
    calls.set(0);
    let six = racer(6);
    let failed = next(&b, &six, &ticket(), 1, false);
    assert_eq!(failed.numbers, Vec::<String>::new());
    assert_eq!(failed.errors.len(), 1, "{failed:?}");
    assert!(failed.errors[0].contains("lost 6 numbers"), "{failed:?}");
    assert!(
        failed.errors[0].contains("refs/shuyi/ids/ticket/3508"),
        "{failed:?}"
    );
}

#[test]
fn a_refused_push_prints_the_number_unreserved() {
    let remote = Remote::new("refused");
    remote.pre_receive("#!/bin/sh\nexit 1\n");
    let a = remote.clone_as("a");
    let calls = Cell::new(0);
    let counted = || {
        calls.set(calls.get() + 1);
        Ok(Vec::new())
    };
    let out = next(&a, &counted, &ticket(), 2, false);
    assert_eq!(out.numbers, ["3503", "3504"], "{out:?}");
    assert_eq!(out.errors, Vec::<String>::new());
    assert!(
        out.warnings.iter().any(|w| w.starts_with("not reserved: ")),
        "{out:?}"
    );
    // No retry: the PRs were listed once, by the first read.
    assert_eq!(calls.get(), 1);
    assert_eq!(remote.refs(), Vec::<String>::new());
}

#[test]
fn a_number_main_took_after_the_read_is_let_go() {
    let remote = Remote::new("merged");
    let a = remote.clone_as("a");
    let b = remote.clone_as("b");
    // 3503 merges between this run's read and its push: the re-check's
    // list of the PRs is where it lands (a merge whose ref was pruned).
    let calls = Cell::new(0);
    let merging = || {
        calls.set(calls.get() + 1);
        if calls.get() == 2 {
            merge_to_main(&a, "tickets/open/3503-x.md");
        }
        Ok(Vec::new())
    };
    let out = next(&b, &merging, &ticket(), 1, false);
    assert_eq!(out.numbers, ["3504"], "{out:?}");
    assert_eq!(remote.refs(), ["refs/shuyi/ids/ticket/3504"]);
}

#[test]
fn a_number_an_open_pr_took_is_let_go_unless_the_pr_is_the_owners() {
    let remote = Remote::new("pr");
    let b = remote.clone_as("b");
    let calls = Cell::new(0);
    let other = || {
        calls.set(calls.get() + 1);
        Ok(if calls.get() == 2 {
            vec![OpenPr {
                number: 9,
                title: String::new(),
                head: owner("other"),
                paths: vec!["tickets/open/3503-y.md".into()],
                unlisted: 0,
            }]
        } else {
            Vec::new()
        })
    };
    let out = next(&b, &other, &ticket(), 1, false);
    assert_eq!(out.numbers, ["3504"], "{out:?}");
    assert_eq!(remote.refs(), ["refs/shuyi/ids/ticket/3504"]);
}

#[test]
fn a_ref_whose_number_is_on_main_is_pruned() {
    let remote = Remote::new("prune");
    let a = remote.clone_as("a");
    let b = remote.clone_as("b");
    refs::create(&a, &IdKind::Ticket.ref_name(3503), &owner("a")).unwrap();
    refs::create(&a, &IdKind::Adr.ref_name(11), &owner("a")).unwrap();
    merge_to_main(&a, "tickets/open/3503-x.md");
    merge_to_main(&a, "docs/adr/0011-y.md");
    let out = next(&b, &no_prs(), &ticket(), 1, false);
    assert_eq!(out.numbers, ["3504"], "{out:?}");
    // Its kind's ref only: the ADR's waits for an ADR's run.
    assert_eq!(
        remote.refs(),
        ["refs/shuyi/ids/adr/0011", "refs/shuyi/ids/ticket/3504"]
    );
}

fn reserve_as(
    root: &Path,
    prs: &dyn Fn() -> Result<Vec<OpenPr>, String>,
    id: IdKind,
    number: u32,
    who: &str,
) -> Result<(String, Vec<String>), String> {
    let repo = Repo {
        root,
        open_prs: prs,
    };
    reserve(&repo, id, number, who)
}

#[test]
fn reserve_takes_a_free_number_or_names_its_holder() {
    let remote = Remote::new("reserve");
    let a = remote.clone_as("a");
    let b = remote.clone_as("b");
    let free = reserve_as(&a, &no_prs(), IdKind::Ticket, 3520, &owner("a"));
    assert!(free.is_ok(), "{free:?}");
    assert_eq!(remote.refs(), ["refs/shuyi/ids/ticket/3520"]);
    // Again from its owner: already reserved, fine.
    assert!(reserve_as(&a, &no_prs(), IdKind::Ticket, 3520, &owner("a")).is_ok());
    let taken = reserve_as(&b, &no_prs(), IdKind::Ticket, 3520, &owner("b")).unwrap_err();
    assert!(taken.contains(&owner("a")), "{taken}");
    let on_main = reserve_as(&b, &no_prs(), IdKind::Ticket, 3501, &owner("b")).unwrap_err();
    assert!(on_main.contains("origin/main"), "{on_main}");
    let in_pr = || {
        Ok(vec![OpenPr {
            number: 7,
            title: String::new(),
            head: owner("other"),
            paths: vec!["docs/adr/0011-z.md".into()],
            unlisted: 0,
        }])
    };
    let held = reserve_as(&b, &in_pr, IdKind::Adr, 11, &owner("b")).unwrap_err();
    assert!(held.contains("#7"), "{held}");
}

#[test]
fn reserve_keeps_a_number_only_the_owners_pr_uses() {
    let remote = Remote::new("own");
    let b = remote.clone_as("b");
    let own = || {
        Ok(vec![OpenPr {
            number: 5,
            title: String::new(),
            head: owner("b"),
            paths: vec!["tickets/open/3530-mine.md".into()],
            unlisted: 0,
        }])
    };
    let kept = reserve_as(&b, &own, IdKind::Ticket, 3530, &owner("b"));
    assert!(kept.is_ok(), "{kept:?}");
    assert_eq!(remote.refs(), ["refs/shuyi/ids/ticket/3530"]);
    // For a fork's PR, as a maintainer does: the owner given is written.
    let fork = "fork/r:t3531-theirs";
    let theirs = || {
        Ok(vec![OpenPr {
            number: 6,
            title: String::new(),
            head: fork.to_string(),
            paths: vec!["tickets/open/3531-theirs.md".into()],
            unlisted: 0,
        }])
    };
    let kept = reserve_as(&b, &theirs, IdKind::Ticket, 3531, fork);
    assert!(kept.is_ok(), "{kept:?}");
    let listed = refs::reserved(&b, "refs/shuyi/ids/ticket/3531").unwrap();
    assert_eq!(refs::owners(&b, &listed).unwrap(), [Some(fork.to_string())]);
}

#[test]
fn a_recheck_that_cant_read_main_is_not_clear() {
    let remote = Remote::new("unchecked");
    let b = remote.clone_as("b");
    git(&b, &["remote", "set-url", "origin", "nowhere/remote.git"]);
    let repo = Repo {
        root: &b,
        open_prs: &no_prs(),
    };
    match recheck(&repo, IdKind::Ticket, 3503, &owner("b")) {
        Recheck::Unchecked(why) => assert!(why.contains("origin/main"), "{why}"),
        other => panic!("expected unchecked, got {other:?}"),
    }
    // A ref it can't let go says how to delete it.
    let left = let_go(&b, "refs/shuyi/ids/ticket/3503", "c0ffee").unwrap();
    assert!(
        left.contains("--force-with-lease=refs/shuyi/ids/ticket/3503:c0ffee"),
        "{left}"
    );
}

#[test]
fn a_recheck_past_a_pr_gh_cut_short_is_not_clear() {
    let remote = Remote::new("cut");
    let b = remote.clone_as("b");
    let cut = || {
        Ok(vec![OpenPr {
            number: 8,
            title: String::new(),
            head: owner("other"),
            paths: vec!["crates/x.rs".into()],
            unlisted: 30,
        }])
    };
    let repo = Repo {
        root: &b,
        open_prs: &cut,
    };
    match recheck(&repo, IdKind::Ticket, 3503, &owner("b")) {
        Recheck::Unchecked(why) => assert!(why.contains("#8"), "{why}"),
        other => panic!("expected unchecked, got {other:?}"),
    }
}

#[test]
fn an_own_reservation_whose_number_reached_main_is_refused() {
    let remote = Remote::new("own-main");
    let a = remote.clone_as("a");
    let b = remote.clone_as("b");
    refs::create(&b, &IdKind::Ticket.ref_name(3540), &owner("b")).unwrap();
    // Another PR, never reserved, merged 3540 after this run's reads: the
    // re-check's list of the PRs is where it lands.
    let calls = Cell::new(0);
    let merging = || {
        calls.set(calls.get() + 1);
        if calls.get() == 2 {
            merge_to_main(&a, "tickets/open/3540-theirs.md");
        }
        Ok(Vec::new())
    };
    let refused = reserve_as(&b, &merging, IdKind::Ticket, 3540, &owner("b")).unwrap_err();
    assert!(refused.contains("origin/main"), "{refused}");
}

#[test]
fn a_name_with_non_ascii_bytes_is_read_from_main() {
    let remote = Remote::new("utf8");
    let a = remote.clone_as("a");
    merge_to_main(&a, "docs/adr/0011-caf\u{e9}.md");
    let paths = main_paths(&a).unwrap();
    assert!(IdKind::Adr.numbers(&paths).contains_key(&11), "{paths:?}");
}

#[test]
fn next_id_prints_one_id_a_line_and_nothing_else() {
    // Seeded 37xx tickets, no open PR: neither this checkout's
    // reservations, its PRs nor a full block 37 change the answer
    // (ticket 3770, `docs/ticket-commands.md`).
    let remote = Remote::new("print");
    let a = remote.clone_as("a");
    for path in ["tickets/done/3701-a.md", "tickets/open/3702-b.md"] {
        merge_to_main(&a, path);
    }
    git(&a, &["checkout", "-q", "-b", "ta2"]);
    let out = next(&a, &no_prs(), &Kind::Ticket("37".into()), 3, false);
    let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
    assert!(print(&out, &mut stdout, &mut stderr));
    assert_eq!(String::from_utf8(stdout).unwrap(), "3703\n3704\n3705\n");
    let stderr = String::from_utf8(stderr).unwrap();
    assert!(
        stderr.lines().all(|line| line.starts_with("warning: ")),
        "{stderr}"
    );
}

#[test]
fn print_puts_warnings_on_stderr_and_says_when_stdout_fails() {
    /// A stdout whose reader went away.
    struct Closed;
    impl std::io::Write for Closed {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::ErrorKind::BrokenPipe.into())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let out = Outcome {
        numbers: vec!["3703".to_owned()],
        warnings: vec!["gh is not installed".to_owned()],
        errors: Vec::new(),
    };
    let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
    assert!(print(&out, &mut stdout, &mut stderr));
    assert_eq!(stdout, b"3703\n");
    assert_eq!(stderr, b"warning: gh is not installed\n");

    let mut stderr = Vec::new();
    assert!(!print(&out, &mut Closed, &mut stderr));
    let stderr = String::from_utf8(stderr).unwrap();
    assert!(
        stderr.ends_with("error: the numbers could not be printed: 3703\n"),
        "{stderr}"
    );
}
