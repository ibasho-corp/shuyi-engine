//! `refs` against a bare repository in a temporary folder as the remote,
//! with two clones: no network.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::*;

/// A temporary folder holding a bare `remote.git` and clones of it,
/// removed when dropped.
pub(crate) struct Remote {
    dir: PathBuf,
}

impl Remote {
    /// A bare remote whose `main` has one commit.
    pub(crate) fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "shuyi-refs-{name}-{}-{:x}",
            std::process::id(),
            nonce()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        run(
            &dir,
            &["init", "--bare", "--initial-branch=main", "remote.git"],
        );
        let remote = Self { dir };
        // The fixture's own hooks, whatever a global `core.hooksPath` says.
        let hooks = remote.hooks();
        fs::create_dir_all(&hooks).unwrap();
        run(
            &remote.bare(),
            &["config", "core.hooksPath", hooks.to_str().unwrap()],
        );
        let seed = remote.clone_as("seed");
        fs::write(seed.join("README.md"), "seed\n").unwrap();
        run(&seed, &["add", "README.md"]);
        run(&seed, &["commit", "-m", "seed"]);
        run(&seed, &["push", "origin", "HEAD:refs/heads/main"]);
        remote
    }

    /// A clone of the remote, in `name`.
    pub(crate) fn clone_as(&self, name: &str) -> PathBuf {
        run(&self.dir, &["clone", "-q", "remote.git", name]);
        let clone = self.dir.join(name);
        run(&clone, &["config", "user.name", "test"]);
        run(&clone, &["config", "user.email", "test@example.invalid"]);
        let none = self.dir.join("no-hooks");
        fs::create_dir_all(&none).unwrap();
        run(
            &clone,
            &["config", "core.hooksPath", none.to_str().unwrap()],
        );
        clone
    }

    /// The bare repository.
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
}

impl Drop for Remote {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

/// Runs `git args` in `dir`, panicking when it fails.
pub(crate) fn run(dir: &Path, args: &[&str]) -> String {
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

const PREFIX: &str = "refs/shuyi/ids/";
const NAME: &str = "refs/shuyi/ids/ticket/3552";

#[test]
fn a_ref_is_created_once_and_the_second_run_loses() {
    let remote = Remote::new("race");
    let a = remote.clone_as("a");
    let b = remote.clone_as("b");
    let won = create(&a, NAME, "o/r:ta").expect("the first run wins");
    assert_eq!(create(&b, NAME, "o/r:tb"), Err(NotCreated::Lost));
    // The same clone, at the same HEAD, loses too: its commit is new.
    assert_eq!(create(&a, NAME, "o/r:ta"), Err(NotCreated::Lost));
    let listed = reserved(&b, PREFIX).unwrap();
    assert_eq!(
        listed,
        vec![Ref {
            name: NAME.to_string(),
            commit: won.commit.clone()
        }]
    );
    assert_eq!(owners(&b, &listed).unwrap(), vec![Some("o/r:ta".into())]);
}

#[test]
fn the_commit_holds_the_empty_tree_and_no_parent() {
    let remote = Remote::new("tree");
    let a = remote.clone_as("a");
    let won = create(&a, NAME, "o/r:ta").unwrap();
    let text = run(&a, &["cat-file", "commit", &won.commit]);
    let empty = run(&a, &["mktree"]);
    assert!(
        text.starts_with(&format!("tree {}", empty.trim())),
        "{text}"
    );
    assert!(!text.contains("\nparent "), "{text}");
    assert!(text.contains(&format!("Reserve {NAME}")), "{text}");
    assert_eq!(owner_in(&text), Some("o/r:ta"));
}

#[test]
fn a_ref_is_deleted_only_on_its_own_commit() {
    let remote = Remote::new("delete");
    let a = remote.clone_as("a");
    let b = remote.clone_as("b");
    let won = create(&a, NAME, "o/r:ta").unwrap();
    let other = create(&b, "refs/shuyi/ids/adr/0170", "o/r:tb").unwrap();
    assert!(delete(&b, NAME, &other.commit).is_err());
    assert_eq!(reserved(&b, PREFIX).unwrap().len(), 2);
    delete(&a, NAME, &won.commit).unwrap();
    let left = reserved(&b, PREFIX).unwrap();
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].name, "refs/shuyi/ids/adr/0170");
    // Gone: a second delete fails, and the name is free again.
    assert!(delete(&a, NAME, &won.commit).is_err());
    assert!(create(&b, NAME, "o/r:tb").is_ok());
}

#[test]
fn only_refs_under_the_prefix_are_listed() {
    let remote = Remote::new("prefix");
    let a = remote.clone_as("a");
    create(&a, "refs/shuyi/claims/3552", "o/r:ta").unwrap();
    create(&a, "refs/shuyi/ids/adr/0170", "o/r:ta").unwrap();
    let listed = reserved(&a, "refs/shuyi/ids/adr/").unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(reserved(&a, "refs/shuyi/ids/ticket/").unwrap(), Vec::new());
}

#[test]
fn a_remote_that_rejects_the_ref_refuses_it() {
    let remote = Remote::new("refused");
    remote.pre_receive("#!/bin/sh\necho 'no refs here' >&2\nexit 1\n");
    let a = remote.clone_as("a");
    match create(&a, NAME, "o/r:ta") {
        Err(NotCreated::Refused(why)) => assert_ne!(why, ""),
        other => panic!("expected a refusal, got {other:?}"),
    }
}

/// Two pushes that both saw the ref absent: the remote rejects the second
/// one's update, and the ref points at the first one's commit. That is a
/// lost race, not a refusal.
#[test]
fn a_remote_rejection_while_another_push_created_the_ref_is_lost() {
    let remote = Remote::new("rejected-race");
    remote.pre_receive(
        // Outside the push's quarantine, where a hook may not move a ref.
        "#!/bin/sh\nunset GIT_QUARANTINE_PATH\nwhile read old new ref; do git update-ref \"$ref\" refs/heads/main; done\nexit 1\n",
    );
    let a = remote.clone_as("a");
    assert_eq!(create(&a, NAME, "o/r:ta"), Err(NotCreated::Lost));
}

#[test]
fn an_unreachable_remote_refuses_and_fails_to_list() {
    let remote = Remote::new("offline");
    let a = remote.clone_as("a");
    run(
        &a,
        &["remote", "set-url", "origin", "nowhere/at/all/remote.git"],
    );
    assert!(matches!(
        create(&a, NAME, "o/r:ta"),
        Err(NotCreated::Refused(_))
    ));
    assert!(reserved(&a, PREFIX).is_err());
}

#[test]
fn the_porcelain_is_read() {
    let line = |flag: &str, summary: &str| format!("{flag}\tabc:{NAME}\t{summary}\nDone\n");
    assert_eq!(
        porcelain(&line("*", "[new reference]"), NAME),
        Some(Pushed::Done)
    );
    assert_eq!(
        porcelain(&line("=", "[up to date]"), NAME),
        Some(Pushed::UpToDate)
    );
    assert_eq!(
        porcelain(&line("!", "[rejected] (stale info)"), NAME),
        Some(Pushed::Stale)
    );
    assert_eq!(
        porcelain(&line("!", "[remote rejected] (denied)"), NAME),
        Some(Pushed::Rejected("[remote rejected] (denied)".into()))
    );
    assert_eq!(porcelain(&line("*", "x"), "refs/shuyi/ids/adr/1"), None);
    assert_eq!(porcelain("", NAME), None);
}

#[test]
fn the_owner_line_is_read() {
    assert_eq!(owner_in(&message(NAME, "o/r:b", nonce())), Some("o/r:b"));
    assert_eq!(owner_in("Reserve x\n\nNonce: 1\n"), None);
    assert_eq!(owner_in("Owner: \n"), None);
}

#[test]
fn the_reason_skips_gits_closing_line() {
    let text = "pre-push: a fast gate failed
error: failed to push some refs to 'x'
";
    assert_eq!(reason(text), Some("pre-push: a fast gate failed"));
    assert_eq!(
        reason(
            "remote: no
fatal: Authentication failed for 'x'
"
        ),
        Some("fatal: Authentication failed for 'x'")
    );
    assert_eq!(
        reason(
            "error: failed to push some refs to 'x'
"
        ),
        None
    );
}

#[test]
fn a_pre_push_hook_does_not_run_for_a_ref() {
    let remote = Remote::new("hook");
    let a = remote.clone_as("a");
    let hooks = a.join(".git").join("refuse");
    fs::create_dir_all(&hooks).unwrap();
    let hook = hooks.join("pre-push");
    crate::test_exe::write_executable(&hook, b"#!/bin/sh\nexit 1\n", 0o755);
    run(&a, &["config", "core.hooksPath", hooks.to_str().unwrap()]);
    let won = create(&a, NAME, "o/r:ta").expect("no hook runs");
    delete(&a, NAME, &won.commit).expect("no hook runs");
}
