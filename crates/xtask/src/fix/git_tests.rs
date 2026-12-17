//! `fix` against a bare repository in a temporary folder as `origin`, with
//! two clones as two sessions' worktrees: no network, and no `gh` (ticket
//! 3755).

use std::path::Path;

use super::*;
use crate::api::System;
use crate::ids::git_tests::{Remote, commit_file, git};

const KEY: &str = "sound-footprint-3fa9c1d20b7e";

/// The real `git`, and no `gh`: a scratch repository has no PRs.
struct NoGh;

impl Runner for NoGh {
    fn run(&self, dir: &Path, program: &str, args: &[&str]) -> Result<Ran, String> {
        self.run_with_env(dir, program, args, &[])
    }

    fn run_with_env(
        &self,
        dir: &Path,
        program: &str,
        args: &[&str],
        env: &[(&str, &str)],
    ) -> Result<Ran, String> {
        if program == "gh" {
            return Err("no `gh` in this test".into());
        }
        System.run_with_env(dir, program, args, env)
    }
}

fn session<'a>(root: &'a Path, now: &'a dyn Fn() -> u64) -> Repo<'a> {
    Repo {
        root,
        run: &NoGh,
        now,
        me: ids::checkout_owner(root),
    }
}

#[test]
fn one_worktree_claims_and_the_others_wait_ends_at_the_landing() {
    let remote = Remote::new("fix");
    let a = remote.clone_as("3755-a");
    let b = remote.clone_as("3755-b");
    let now = || 1_000_000;
    let (first, second) = (session(&a, &now), session(&b, &now));
    let key = vec![KEY.to_string()];

    let mine = claim(&first, &key, "the footprint's two edits");
    assert_eq!(mine.errors, Vec::<String>::new());
    assert_eq!(mine.out[0], format!("mine {KEY}"));
    assert_eq!(remote.refs(), [format!("{PREFIX}{KEY}")]);

    let taken = claim(&second, &key, "me too");
    assert!(taken.taken, "{taken:?}");
    assert!(
        taken.out[0].contains("fixing: t3755-a; wait with"),
        "{:?}",
        taken.out
    );
    assert!(release(&second, KEY, Some("abc")).errors[0].contains("is t3755-a's now"));

    // The first session lands its fix on `main` while the second waits.
    let mut sleeps = 0;
    let mut landed = String::new();
    let waited = wait(&second, &key, &mut |_| {
        sleeps += 1;
        if sleeps == 1 {
            commit_file(&a, "docs/fix.md");
            git(&a, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
            landed = git(&a, &["rev-parse", "HEAD"]).trim().to_string();
            let released = release(&first, KEY, Some(&landed));
            assert_eq!(released.errors, Vec::<String>::new());
        }
        assert!(sleeps < 3, "wait did not return");
    });
    assert_eq!(waited.errors, Vec::<String>::new());
    assert_eq!(sleeps, 1);
    assert_eq!(
        waited.out,
        [format!("{KEY}: fixed in {landed}: `git merge origin/main`")]
    );
    assert!(who(&second, &key).out[0].contains(&format!("fixed in {landed}")));
}
