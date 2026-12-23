---
id: "4213"
title: "xtask has one git runner and one list of the files a branch changed"
type: infra
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4213 — xtask has one git runner and one list of the files a branch changed

## Context

Split from 3963 at its **Split:** line (past 900 lines): 3963 gave
xtask its light build (`cargo xtask-process`, ADR-0236) and moved its
callers onto it; this ticket is its steps 7–10, none of which it wrote.
The facts below were checked by 3963's retro at `18d91cffd`, and again
at `0ee43023a` for this split.

**Eight private git runners.** `fn git(dir, args) -> Result<String,
String>` is written in `conflict_report/replay.rs`, `docs_rules.rs`,
`gates.rs`, `merges.rs`, `pr_body.rs`, `pr_size.rs`, `tickets.rs` and
`tickets/peers.rs` (more in tests: `ci_reuse.rs`, `ids/git_tests.rs`).
They differ in trimming and in their error text.
About 19 files outside tests still call `Command::new("git")`
themselves (`grep -rln 'Command::new("git")' crates/xtask/src`). Four of
those calls are one block, `git ls-files -z` with its status check, its
error text and a split on NUL: `no_bpy.rs`, `paths.rs`,
`workspace_builds.rs` and `pacman.rs` (the last two are tests).
`adrs::tracked` and a helper in `tickets/footprint.rs` are the same list
in a few lines.

**Six readers of "the files this branch changed", with different
rules:**

| Reader | Base | Renames | Untracked files |
| --- | --- | --- | --- |
| `api.rs` | `--base` as given, else `git merge-base HEAD main` (the local `main`, `api::base_revision`) | one path | left out |
| `docs_rules.rs` | merge-base of `--base`, else `origin/main`, else `main` | both paths | included |
| `pr_size.rs` | the same | `-M`, counted once | included |
| `tickets.rs` | `--base` as given; else merge-base with `origin/main`, else `main` | both paths | left out |
| `gates.rs` (`run`, `changed`) | 3940's `pr_base` (the working tree against it) | both paths | included |
| `pr_body.rs` (`facts`) | merge-base of `--base`, else `origin/main`, else `main`, with `--head` | `--no-renames`, and it needs each file's kind: it skips deleted files, and reads the ones added in `tickets/done/` | left out |

In CI, where `--base HEAD^1` is the base's tip and `HEAD` the PR's merge,
the base rules agree. Locally they don't: `cargo xtask api` and the
ticket lint read an explicit `--base origin/main` as the tip, so a
branch behind `main` counts `main`'s new commits as its own, and `api`'s
default reads the local `main`, which in a worktree is often days old.

**Two more copies:** the `Dependabot`/`Update` structs that read
`.github/dependabot.yml` are written twice (`pins.rs`, `toolchain.rs`),
and `ci.yml`'s jobs are parsed twice (`ci_jobs.rs`, `ci_job_keys`; and
the test-only `gates::ci_jobs`).

**Related tickets.**
- **From 3940 (done):** `crates/xtask/src/pr_base.rs` has `pr_base`, the
  one base a PR's working tree is counted from while a merge waits for
  its commit, and `head_base` for what the commit `HEAD` holds. The
  changed-files reader counts from them. Its guard,
  `pr_base::tests::no_merge_base_with_head_bypasses_pr_base`, fails on a
  `"merge-base"` call with `HEAD` outside an allowed list of calls by
  file and line: moving a call into `git.rs` moves its entry there.
- **From 3963 (done):** xtask builds light (`--no-default-features`, no
  `shuyi-cli`), so xtask's runner is xtask's own, not `shuyi_cli::tools`
  (3546's), and every module this ticket touches builds in both builds:
  run its tests with and without `--no-default-features`.
  `crates/xtask/src/refs.rs` (moved from `shuyi-cli` by 3963) runs git
  with an identity in its environment: an allowed-list entry.
- 3448 moves the ticket lint into a light `shuyi-process` crate, with
  git behind a trait. 3546 routes `crates/cli`'s runners through
  `shuyi_cli::tools` and keeps the changed-files readers apart "on
  purpose": the table above is why one reader is wanted, with each
  caller taking the columns it needs.

**`adr_index::guard_base` reads a stale base during a merge.** By hand on
a branch it returns `git merge-base HEAD origin/main`
(`adr_index.rs:209-219`), but its users compare that base with the working
tree: `untouched` (`:115`), `adrs::untouched_blocks`,
`decisions::untouched`, `roadmap_guard::untouched`, `context::changes`
(`context.rs:202`) and `book::budget_problems` (`book.rs:207`). So during a
`git merge origin/main` stopped on a conflict, the index bot's rows read as
the pull request's edits, and the message says to put them back. Only a
hand run of `check-docs` or `check-context` during a merge reaches it.

Amended 2026-12-22 (audit): `pr_body.rs` is the eighth runner and the
sixth reader, so `Changed` says each file's kind, one `tracked` lists the
repository's files, and `guard_base` joined the scope.

## Nick input

None.

## Scope

**In:**
- **One git runner**, `crates/xtask/src/git.rs`: `git(dir, args) ->
  Result<String, String>` (stdout untrimmed; the error
  `` `git <args>` failed: <stderr> ``), and `git_on(runner, dir, args)`
  over `api::Runner` for the callers whose tests fake git (`peers.rs`,
  `api.rs`). The eight copies go (`replay.rs`'s as the clause with 4253
  says); a caller that trims trims at the call.
  The `Command::new("git")` calls go through it too, except a call that
  needs what it can't give (an exit code that isn't failure, as
  `replay.rs`'s `git_status`; stdin; an environment, as `refs.rs`'s),
  which stays on an allowed list with its reason.
- **One list of the files a branch changed**, in `git.rs`:
  `changed(repo, base, head: Option<&str>) -> Result<Vec<Changed>,
  String>`, `Changed { path, old_path: Option<String>, kind: Kind, added:
  usize, removed: usize }` (`Kind`: added, changed, renamed, deleted), from
  `git diff --raw --numstat -z -M <from> [head]` (numstat alone gives no
  kind), plus the untracked files when `head` is `None` (their lines
  counted as `pr_size::untracked_lines` does). `<from>` is 3940's `pr_base` for the
  working tree and `git merge-base <base> <head>` for a committed head.
  The base when none is given is one function's, `default_base`:
  `origin/main`, else `main`. An explicit `--base` is a merge-base too,
  always: on CI's merge commit `merge-base HEAD^1 HEAD` is `HEAD^1`, so
  CI reads the same files. `pr_size`, `docs_rules`, `tickets`, `api`
  (its book and skills rules), `gates::run` and `pr_body::facts` read it,
  each taking what it needs (pr-size the counts; the rest both paths of a
  rename). For `facts`, a ticket moved from `open/` to `done/` is a rename,
  and counts as added in `done/`, as it does today.
- **One list of the repository's files**: `adrs::tracked` moves to
  `git.rs`, with a flag for the untracked files (`no_bpy.rs` reads them)
  and a pathspec, and the four blocks and `tickets/footprint.rs`'s helper
  call it.
- **One `Dependabot` reader** (`pins.rs`'s, `pub(crate)`) used by
  `toolchain.rs`, and **one reader of `ci.yml`'s jobs**
  (`ci_jobs::ci_job_keys`, or a sibling returning each job's value) used
  by `gates.rs`'s test helper.
- **`guard_base` counts from `pr_base`** in its by-hand branch
  (`pr_base::pr_base`, pending merges included). Its CI branch (`HEAD^1`)
  stays. Its row in `pr_base/tests.rs`'s `ALLOWED`, whose reason
  "committed history only" is wrong, goes. Its choice of `origin/main`,
  else `main`, and `pr_body.rs:743`'s are two more copies of
  `default_base`.
- **Either order with 4253:** if 4253 is done, `conflict_report/replay.rs`
  is gone with its `git` and `git_status`; if not, leave `conflict_report/`
  alone and put it on the guard's allowed list, as 4253 deletes the folder.
- **Either order with 4298:** if 4298 is done, `cargo xtask contract` takes
  its base from `pr_base`: move that call and its allowed entry with the
  others; if not, nothing to do (4298 uses `default_base`).
- **Either order with 3448:** if 3448 is done, the lint and its git
  trait live in `shuyi-process`, which the light build depends on: put
  the one git runner and `changed` there beside them, and xtask calls
  them; if not, they go in `crates/xtask/src/git.rs`, and 3448 moves
  them with the lint.
- **Either order with 3546:** 3546 routes only `crates/cli`'s copies
  through `shuyi_cli::tools`, in either order, and gives xtask its own
  `gh.rs` over `api::Runner`; make xtask's `git.rs` here either way.
- **Behaviour:** `cargo xtask api` and the ticket lint read an explicit
  `--base` as a merge-base, and `api`'s default base is `origin/main`'s
  merge-base, not the local `main`'s. Run locally, the ticket lint and
  `api` now see untracked files. No game runs these.

**Out (do not do):**
- xtask's light build and its callers: 3963 (done).
- Moving the lint into a crate of its own: 3448. `pr-size` and the gates
  runner: 3449.
- `crates/cli`'s own git, gh and process runners: 3546.
- The `gh` runners (3546 lists them).
- Changing what any command checks or prints, beyond the *Behaviour*
  above.

**Estimated size:** about 1,150 lines (code 580, tests 470, docs 100).

**Split:** past 900 lines, split off the `Command::new("git")` calls
beyond the eight copies, `tracked`, the `Dependabot` reader and the
`ci.yml` reader (steps 2 and 4) into a new ticket; keep `git.rs`, the
eight copies, `changed` and the guard here.

## Implementation steps

1. `crates/xtask/src/git.rs` with `git` and `git_on`. Replace the eight
   copies, keeping each caller's error wording where a test reads it.
2. Then `tracked` and the other `Command::new("git")` calls, each through
   `git` or on the allowed list with its reason.
3. `changed` in `git.rs`, counting from 3940's `pr_base`; move the six
   readers onto it and delete their own, and `docs_rules::base_of`,
   `pr_size::base_of`, `pr_body::base_of`, `tickets::base_rev`, the default
   written out in `gates::run` and `api::base_revision`'s onto one
   `default_base`. Move `pr_base`'s guard's allowed entries with the calls.
4. One `Dependabot` reader; `gates.rs`'s test helper on `ci_jobs`'
   reader.
5. The guard test in `git.rs`'s tests: it scans `crates/xtask/src`
   (tests included) and fails a `fn git(` or a `Command::new("git")`
   outside `git.rs` and the allowed list, each entry a file, the line's
   trimmed text and a reason; a planted line in a string shows the scan
   catches it.
6. `guard_base` onto `pr_base`, with its test.

## Acceptance criteria

- [ ] The guard finds one free function `git(dir, args) -> Result<String,
      String>` in `crates/xtask/src`, in `git.rs`, and fails a planted copy.
      Each other `fn git(` (the method in `fix.rs`, `refs.rs`'s,
      `tutorial_steps.rs`'s, the tests' helpers) is gone or on the allowed
      list with its reason.
- [ ] On a scratch repository whose `main` changes a generated block,
      `guard_with` is clean while the merge is pending and after its commit,
      and a row edited by hand fails in both.
- [ ] `pr-size`, `docs-rules`, the ticket lint, `api`'s book and skills
      rules and `gates --fast` read the same files on one branch, through
      `changed` (a test on a scratch repository: a rename, an untracked
      file, and a branch behind `main` given `--base main`).
- [ ] `pr-body` still finds the ticket a branch completes when git sees its
      move to `tickets/done/` as a rename, and skips a deleted file (a test
      on that repository).
- [ ] `grep -rn 'struct Dependabot' crates/xtask/src` finds one.
- [ ] The completion notes have a `Behaviour:` line for the base rules.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and xtask's clippy and tests pass locally, with and without `--no-default-features`.

## Tests required

- Unit: `git` and `git_on` (a failing command's error text); `changed`
  on a scratch repository (both paths of a rename with their counts, each
  kind, untracked files only for the working tree, an explicit base behind
  `HEAD`'s merge-base); `tracked` with and without untracked files.
- The guard test over `crates/xtask/src` and its planted line.
- The existing tests of `pr_size`, `pr_body`, `docs_rules`, `tickets`, `api`,
  `gates`, `ids`, `refs`, `pins` and `toolchain` are the regression
  suite, in both builds.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
