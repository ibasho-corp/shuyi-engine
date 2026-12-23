---
id: "4713"
title: "xtask's tests make their git repositories with one fixture, whatever the developer's own git settings"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["4025", "4213"]
nick_input: none
completed:
---

# 4713 — xtask's tests make their git repositories with one fixture, whatever the developer's own git settings

## Context

`rg '"init"' crates -g '*.rs'` finds test code that makes a git repository in
22 files of `crates/xtask` (2026-12-22), four of `crates/cli` and two of
`crates/guard`. Each writes its own `git init`, name, address, settings and
first commit.

**They depend on the machine's git.** A developer with `commit.gpgsign = true`
in their own settings has each `git commit` of a test sign as the test's
made-up person: the test fails, or a passphrase prompt opens. Fourteen of
xtask's files turn signing off. `ids/git_tests.rs`, `refs/tests.rs`,
`adrs/tests.rs`, `api/tests.rs`, `pr_size/tests.rs`, `tickets.rs` and
`tests/post_checkout.rs` don't, nor do `crates/guard/tests/pre_push.rs`,
`crates/cli/tests/it/leaks.rs` and
`crates/cli/src/mcp/forward/origin/tests.rs`. A global `core.hooksPath` is
kept out by only some. This was read in the code: CI and Nick's machine sign
nothing and pass today.

**The set-ups cost processes.** The bare remote of `ids/git_tests.rs`
(`Remote::new`) starts 14 git processes before its test begins and
`clone_as` 5 more; its near copy in `refs/tests.rs` starts 9 and 4. Together
that is about 520 processes for 27 remotes and 39 clones (counted). A process
start is slow on Windows, where xtask's tests took 5.8 minutes at most in the
last four runs. How much of that is set-up wasn't measured.

**Much of it is going.** 3973 deletes the ids allocator's 15 git tests, its
follow-up `refs` and `tickets/reserved.rs`, and 4253 `conflict_report`. So
the count above is today's. What stays is `fix/git_tests.rs`, one test of
`gates.rs` and about 18 repositories of one to three commits.

The fixture stands on 4025's `Scratch` (a folder that removes itself) and
4213's `git` (xtask's one runner, whose guard refuses another `fn git(` in
xtask's tests), so both come first.

## Nick input

None.

## Scope

**In:**
- `crates/xtask/src/test_git.rs`, `#[cfg(test)]`: `Repo` and `Remote`.
- xtask's test repositories move onto it, those that are still there.
- `commit.gpgsign=false` and an empty hooks folder in the three files of
  `shuyi-cli` and `shuyi-guard` named above.

**Out (do not do):**
- The tests that 3973 and 4253 delete: if they are still there, leave their
  set-ups as they are.
- `git_hooks/tests.rs` of `shuyi-cli`: it tests the settings themselves.
- Sharing the fixture across crates.
- The git commands a test is about: they stay real ones.

## Implementation steps

1. List what `rg '"init"' crates/xtask -g '*.rs'` finds now. Note xtask's test
   seconds on both of its CI legs (nextest's times of these modules).
2. `Repo::new(name, files)`: a `Scratch`; one `git init -q -b main
   --template=`; the settings (`user.name`, `user.email`,
   `commit.gpgsign=false`, `core.autocrlf=false`, `gc.auto=0`,
   `core.hooksPath` at an empty folder) written into `.git/config` as text; the
   files written, and one commit. A repository's own settings win over the
   person's, for the code under test too. Paths go in with `/`: a `\` is an
   escape in that file.
3. `commit(message)`, `write(path, text)`, `branch(name)`, and `git(args)`
   through 4213's runner, panicking with git's own error.
4. `Remote::new(name, commits)`: the bare repository and its hooks folder as
   today, its first history from one `git fast-import`. `clone_as` is one
   `git clone` with its settings given as `-c`, and one `git checkout -b`.
   (A branch written as a file under `.git/refs` would save that second
   process, but relies on one of git's two ways to keep refs.)
5. Move the set-ups, one module a commit, their assertions unchanged. Delete
   the second `Remote` if `refs` is still there.
6. The two lines in the other crates' three files.
7. The guard (below), then measure again.

## Acceptance criteria

- [ ] With `GIT_CONFIG_GLOBAL` at a file that sets `commit.gpgsign=true`, an
      unusable `gpg.program` and `core.hooksPath` at a folder whose hooks all
      fail, `cargo test -p xtask -p shuyi-guard -p shuyi-cli` passes. The
      notes say how many tests fail that way before the change.
- [ ] That run is a step of CI's `xtask-tests` Linux job, or that job sets the
      variable for its ordinary run: the guard that a new fixture keeps the
      rule.
- [ ] Guard: a test scans xtask's test sources and fails an `"init"` handed to
      git outside `test_git.rs`, naming the fixture.
- [ ] A clone from `Remote` has a clean `git status`, is on its branch, and
      passes `git fsck` (a test).
- [ ] The notes have the git processes of a `Remote` with one clone before and
      after (19 and at most 4), the test seconds of the moved modules, and the
      lines removed.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally, xtask's with and without `--no-default-features`.

## Tests required

- Unit: `Repo` and `Remote` (the clone's state, a hook of the remote that
  runs, a second commit), and the scan with a planted line.
- The moved tests, unchanged in what they assert.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
