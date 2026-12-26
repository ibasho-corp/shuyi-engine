---
id: "3940"
title: "A PR's changes, counted while a merge of `main` waits for its commit, leave out what the merge brings"
type: bug
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-14
---

# 3940 — A PR's changes, counted while a merge of `main` waits for its commit, leave out what the merge brings

## Context

On 2026-12-05, in ticket 3901's worktree, Claude Code's `pr-size` hook
(`cargo xtask pr-size --hook`, `.claude/settings.json`, ticket 2053)
reported 3,127 and then 5,338 counted lines, each right after a merge of
`origin/main`. The PR's own diff, `git diff --shortstat origin/main...HEAD`,
was its usual 69 files (about 1,770 changed lines in all, fewer counted).

**The cause**, found while working 3939. Both merges stopped on a
conflict and were finished with `git commit` (the worktree's reflog says
`commit (merge)` for both, at 1796489735 and 1796490083). The hook runs
*before* that `git commit`. At that moment `HEAD` is still the PR's last
commit, `MERGE_HEAD` is `origin/main`'s, and the working tree already
holds everything the merge brings. `pr_size::changed_files`
(`crates/xtask/src/pr_size.rs`) takes `git merge-base origin/main HEAD`,
the PR's *old* base, and diffs the working tree against it: main's new
commits are counted as the PR's.

Reproduced on 2026-12-11: a scratch worktree at the first merge's first
parent (`37850e7d3`), `git merge --no-commit --no-ff 5950987e3` (the
merge's second parent, stopped on one conflict), then `cargo xtask pr-size
--base 5950987e3` printed exactly "this PR is at 3,127 counted lines".
After the commit, against the same base, the PR is its 69 files.

Seen again on 2026-12-14 in 3792's worktree (PR #949): resolving a merge
of `origin/main` that stopped on four conflicts, the hook said 2,890
counted lines and asked for a `Size:` line; `cargo xtask pr-size` after
the merge's commit said 515.

**The fix.** While a merge waits for its commit, the base a PR is counted
from is the merge base of the base with the merge to be: `git merge-base
<base> HEAD <each MERGE_HEAD>` (with three or more commits, git computes
the base of the first with a merge of the others). With `MERGE_HEAD` equal
to the base, that is the base itself, and the count is the PR's.

**The class.** Every xtask command that diffs the working tree against
`git merge-base <base> HEAD` counts a pending merge as the PR's (a grep of
`"merge-base"` in `crates/xtask/src`, 2026-12-11):

- `pr_size::changed_files` (the hook before `git commit`, `git push`
  and `gh pr create`; `cargo xtask pr-size`);
- `docs_rules::changed_files` with no `head` (`cargo xtask docs-rules`);
- `tickets::base_rev`, read by `tickets::changed_files` and
  `base_title` (the ticket lint's ticket-only check, ticket 3753);
- `gates::run`, which picks the gates the diff needs (`gates --fast`):
  a pending merge's files make it run more gates, not fewer.

Not in the class: `api::base_revision` (it compares committed trees), and
`adr_index::guard_base` and `changelog`'s base (committed history only).
Nothing fixed this before (`tickets/done`, `git log --grep MERGE_HEAD`:
none).

## Nick input

None.

## Scope

**In:**
- One function in xtask, `pr_base(repo_root, base) -> Result<String,
  String>`: `git merge-base <base> HEAD`, plus every commit of
  `MERGE_HEAD` while a merge is pending (read from `git rev-parse
  --git-path MERGE_HEAD`, one commit a line: an octopus merge has
  several). A new module `crates/xtask/src/pr_base.rs`, or beside
  `pr_size::repo_of`.
- `pr_size`, `docs_rules`, `tickets` and `gates` count from it.
- The guard: a test that fails on any other `"merge-base"` call in
  `crates/xtask/src` that takes `HEAD` and isn't in an allowed list
  naming why each is not in the class (the four above go through
  `pr_base`; `api`, `adr_index` and `changelog` stay as they are).

**Out (do not do):**
- An ADR: a fix inside xtask, no new pattern.
- A rebase in progress (`REBASE_HEAD`): `HEAD` moves commit by commit,
  and the count is right at each stop.
- A cherry-pick or a revert in progress: their changes are the PR's.

## Implementation steps

1. `crates/xtask/src/pr_base.rs`, declared in `main.rs`'s `mod` list:
   `pub fn pr_base(repo_root: &Path, base: &str) -> Result<String,
   String>`, returning the trimmed hash, with its own `Command::new("git")`
   (each module has a private `git()`; don't share one in this ticket).
   It runs `git rev-parse --git-path MERGE_HEAD` with `current_dir(repo_root)`
   (in a linked worktree the path is under `.git/worktrees/<name>/`, and it
   may be relative: join it to `repo_root`). A missing file means no merge
   is pending: `git merge-base <base> HEAD`. A file that exists but can't
   be read is an error. Otherwise each non-empty line is a commit:
   `git merge-base <base> HEAD <commit>…`, in that order.
2. Its unit tests on real git, in a scratch folder named with
   `std::process::id()` under `temp_dir()`, as
   `api::tests::the_cleanup_leaves_another_worktrees_base_alone` does
   (its local `git` closure, `-c user.name=… -c user.email=…`; add
   `-c commit.gpgsign=false`). Cases: `main` moved on after the branch
   left it and `git merge --no-commit --no-ff main` is pending with a
   conflict (that command exits non-zero: don't assert it ok), and
   `pr_base` is `main`'s tip; the same merge with no conflict; no merge
   pending, and it equals `git merge-base main HEAD`.
3. The callers:
   - `pr_size::changed_files`: `from` is `pr_base(repo_root, base)`; the
     report's "from <hash>" is unchanged in form.
   - `docs_rules::changed_files`: `pr_base` only when `head` is `None`;
     with `Some(head)` it compares committed trees and keeps
     `git merge-base base head`.
   - `tickets::base_rev`: with no `--base`, `pr_base(root, "origin/main")`,
     else `pr_base(root, "main")`; an explicit `--base` is still returned
     as given. `base_title` reads it as before.
   - `gates::run`: swapping the merge base alone is not enough, as it
     also adds `git diff --name-only HEAD` (the working tree against
     `HEAD`, which holds what a pending merge brings). The changed paths
     become one `git diff --name-only --no-renames <pr_base>` (the
     working tree against the base) plus the untracked files; `dirty`
     stays `git diff HEAD` or untracked files not empty.
4. The guard test, in `pr_base.rs`'s tests: it reads every `.rs` file
   under `crates/xtask/src` except test files (`tests.rs`, `*/tests/…`),
   skips comment lines and the one item after a `#[cfg(test)]` line (a
   `mod tests;` line, or a block up to its matching closing brace; the
   scan goes on after it, as `gates.rs` has a `#[cfg(test)]` constant with
   code below it), and fails on a line that holds `"merge-base"` and, on
   it or the next two lines, `"HEAD"` or `head`, unless the call is on an
   allowed list. The list names calls, not files: each entry is a file and
   the trimmed text of the line holding `"merge-base"`, with a reason:
   `pr_base.rs`'s own call (the one place), `api.rs`'s `base_revision`
   (committed trees), `adr_index.rs`'s and `changelog.rs`'s (committed
   history), and `docs_rules.rs`'s `Some(head)` call (committed trees; write
   it on its own line in step 3). A new call in an allowed file fails like
   any other. A second test plants a bad line in a string and checks the
   scan catches it, in an allowed file too.

## Acceptance criteria

- [x] `cargo xtask pr-size`, run between a stopped merge of the base and
      its commit, counts the PR's own lines (the unit test of step 1).
- [x] `docs-rules`, the ticket lint's changed files and `gates --fast`
      read the same files then as after the commit.
- [x] The guard test fails on a new working-tree `merge-base … HEAD` in
      xtask outside `pr_base`.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`xtask`): `pr_base` with and without a pending merge, on real git.
- Unit (`xtask`): the guard over `crates/xtask/src`.

## Completion notes

- `crates/xtask/src/pr_base.rs`: `pr_base(repo_root, base)` is `git
  merge-base <base> HEAD <each MERGE_HEAD line>` (the path from `git
  rev-parse --git-path MERGE_HEAD`, joined to the root; a missing file is
  no merge, an unreadable one an error). `pr_size` (the index and the
  working tree), `docs_rules::changed_files` with no head,
  `tickets::base_rev` and `gates::run` count from it. `gates::run` now
  takes one `git diff --name-only --no-renames <pr_base>` plus the
  untracked files; `dirty` is still `git diff HEAD` or untracked files.
- Tests on real git in a scratch repository: a merge stopped on a
  conflict, one waiting with none, and no merge; the conflict case also
  checks that `pr_size::files_of` lists only the PR's two files, not the
  one `main` brings.
- Deviations:
  - A fifth member of the class, missed by the ticket's grep:
    `ticket_commands::run_check` reads the base's schemas at
    `merge-base <base> HEAD` against the working tree's, so a pending
    merge's schema changes read as the PR's. It counts from `pr_base` too.
  - `changelog::added_tickets` was a sixth: the ticket placed it in
    committed history, but its `git diff --diff-filter=A <base> --
    tickets/done` reads the working tree, so a pending merge's done
    tickets were checked against this release's version (CodeRabbit on
    #972). It counts from `pr_base_via`, `pr_base` through the command's
    own git runner, and its two entries left the guard's allowed list.
  - `gates::run` also adds the PR's committed paths (`head_base` to
    `HEAD`), as before: a push sends the commits whatever a pending merge
    left in the working tree.
  - `pr_base` runs git through `pr_size::git`, not a copy of its own
    (step 1 said a private one): SonarCloud's duplication gate failed on
    the copy. 3963 makes one runner for all of them.
  - `gates::run`'s files are `gates::changed`, a function of their own,
    so the tests read them, and `docs_rules::changed_files` too, during a
    pending merge and after its commit (the second criterion).
  - `pr_size`'s `Tree::Head` (a commit's count before it, read by the
    hook on `git commit`) counts what the commit `HEAD` holds, so its base
    stays `HEAD`'s own: `pr_base`'s base past a merge would show `main`'s
    new commits as removed by the PR. It is `pr_base::head_base`, beside
    `pr_base` and on the guard's allowed list.
  - The guard and the unit tests are in `pr_base/tests.rs`, as the other
    modules keep their tests, not inline in `pr_base.rs`; the guard skips
    test files, so its planted calls don't trip it.
- 3963 (one git runner) named 3940 as ready: its table row for `gates.rs`
  and its *Related tickets* line now say what 3940 built, and that the
  guard's allowed list moves with any call it moves into `git.rs`.

Guard: `pr_base::tests::no_merge_base_with_head_bypasses_pr_base` scans every non-test source of `crates/xtask/src` and fails on a `"merge-base"` call with `HEAD` or `head` outside its allowed list of calls (file and line, each with why), and on an entry whose call is gone; `the_scan_catches_a_planted_call_in_any_file` checks the scan, and `a_merge_stopped_on_a_conflict_counts_from_the_bases_tip` with its two neighbours check `pr_base` on real git.
Book: none, no chapter of the book names `pr-size`'s base or a merge base (`grep -rn "pr-size\|merge-base" site/content/learn skills`, 2026-12-14: nothing).
Skills: none, no schema, template, format or problem code changes, and no shipped skill names the base.
No break: xtask is not a published crate, and no command's output changes form.
Game: nothing to adopt, the game's `pr-size` is its own tool (`gh search code --repo ibasho-corp/visions-of-shuyi "pr-size"`: its own tickets only).
Nick input: none.
Coordinated: 3980 (#970 adds a gate and a test in gates.rs and a mod and a dispatch arm in main.rs, apart from this PR's hunks; the second to land merges main and keeps both)
Coordinated: 3949 (#955 changes tickets.rs's model checks and their tests, apart from `base_rev`; the second to land merges main and keeps both)
Coordinated: 2525 (adds eval commands to main.rs, apart from this PR's one `mod pr_base;` line; the second to land keeps both)
Coordinated: 3502 (adds a CI-only gate to gates.rs's GATES, apart from this PR's `run` and `changed`; the second to land keeps both)
Coordinated: no overlap with 3974, 3975, 3945 (told of the files at the start).
Follow-ups: none
