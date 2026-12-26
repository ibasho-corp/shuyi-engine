---
id: "4055"
title: "A new game's first push carries its Cargo.lock, so its first CI run on main passes"
type: bug
milestone: MVP
tier: 1
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-24
---

# 4055 — A new game's first push carries its Cargo.lock

## Context

1. **The request:** a request from the game Wurmvor Idle
   (https://github.com/ibasho-corp/wurmvor-idle), found on 2026-12-19
   at engine revision `aec2415` while making the game with `shuyi new`
   and `shuyi repos`. The request is this engine ticket.
2. **The job:** a person makes a game and its repositories, and the
   first CI run on `main` is green.
3. *(No friction review: a bug met while setting up a new game.)*
4. **What happened:** `shuyi new` writes no `Cargo.lock`, and `shuyi
   repos` makes the first commit (`Thing::Git` in `make`,
   `crates/cli/src/repos.rs`, about line 1448: `git add --all`, then
   `commit`) and pushes it without one. The template's `ci.yml`
   (`templates/shuyi-default/base/.github/workflows/ci.yml`, the step
   "Cargo.lock is committed") then fails the first run on `main`:
   "commit Cargo.lock: run `cargo generate-lockfile` (or any build) and
   commit it". The workaround was to commit the lockfile in the game's
   first pull request.
5. **The class:** every path that makes a game's first commit (`repos`'
   `Thing::Git` today) must hold what the template's own CI requires of
   a commit.

**Last fixed:** 3050 (done) added the "Cargo.lock is committed" step and
`--locked` to the templates' `ci.yml`, and answered the missing lock in
prose only: `new`'s closing note (`make` in
`crates/cli/src/contract/new.rs`) asks the person to "commit the
Cargo.lock it writes" after `cargo test`. `repos` was written after it
(2591) and commits before any build, so the note never runs first. The
fix lived in a sentence, not a guard (`AGENTS.md` rule 14).

## Nick input

The first release waits for this fix (D-2026-12-24.1): it is in 2005's
`blocked_by`.

## Open questions

- Q1 [technical] How does `Host` run cargo so the fake records it? | default: the host's command runner | settled by agent: Scope, *Settled by the cold read*
- Q2 [technical] How does the guard find the files `ci.yml` requires? | default: its `[ ! -f … ]` steps | settled by agent: Scope, *Settled by the cold read*
- Q3 [fact] Does a `.gitignore` drop `Cargo.lock`? | default: no | settled by agent: Scope, *Settled by the cold read*
- Q4 [product] Does the first release wait for this fix? | default: yes, it joins 2005's `blocked_by` with `milestone: MVP` and `tier: 1` | settled by nick: 2026-12-24: a new game's lock file and the release's own text join 0.1.0

## Scope

**In:**
- `repos`' first-commit step runs `cargo generate-lockfile` in the
  game's folder when it has no `Cargo.lock`, before `git add`, and its
  plan line says so ("with a first commit and its Cargo.lock"). A
  failure (no network, the engine's revision unreachable) fails the
  step with the command's output and the fix, and nothing is pushed.
- The step is skipped as today when the folder is already a repository
  with commits.
- `new`'s closing note is reworded to match: the lock is made by
  `repos`, or by the first build for a game kept local.
- **Guard:** a test in `crates/cli/src/repos/tests.rs`, over the fake
  host, that the first commit's files include `Cargo.lock`; and a test
  in `crates/cli/src/template/tests.rs` that reads each template's
  `ci.yml` and fails if it requires a file that `repos`' first commit
  doesn't make, so a later CI requirement can't repeat this.

- **Settled by the cold read:**
  - `cargo generate-lockfile` runs through the host's command runner, so the fake records it as it records `git`.
  - The template guard reads `ci.yml`'s steps that test for a committed file (`[ ! -f <file> ]`) and compares them with the first commit's files.
  - Neither the template's `.gitignore` nor `repos`' `gitignore.txt` ignores `Cargo.lock` (checked on 2026-12-19).

**Out (do not do):**
- Running a full build in `new` or `repos`.
- Changing the template's CI requirement (the lock stays required).

## Implementation steps

1. Read `make`'s `Thing::Git` arm and the plan's line for it in
   `crates/cli/src/repos.rs`, the fake host, and 3050's step in the
   template's `ci.yml`.
2. Add `cargo generate-lockfile` through the host (so the fake records
   it), with its failure message.
3. Update the plan's line and `new`'s note.
4. Write the two guard tests.

## Acceptance criteria

- [x] Over the fake host, `repos` on a fresh game runs `cargo generate-lockfile` before the first commit, and `Cargo.lock` is in it.
- [x] A failing `cargo generate-lockfile` fails the step with its output, and no push follows.
- [x] A folder that already has commits is not touched (the existing tests pass unchanged).
- [x] The template guard test fails when a template's `ci.yml` requires a file the first commit lacks (checked by a fixture `ci.yml`).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the plan line with and without a lock.
- Integration: `repos` over the fake host, success and failure of the
  lock step; the template guard.

## Completion notes

`repos`' first-commit step runs `cargo generate-lockfile` in the game's
folder when it has no `Cargo.lock`, before `git add`, and the plan's line
then ends "and its Cargo.lock". A failure fails the step with cargo's
output, and nothing is committed or pushed. `new`'s closing note and the
book's *On GitHub* say where the lock comes from. Nick's answer (Q4) is in
`docs/decisions.md`: 4055 and 4704 join 2005's `blocked_by`, and 4704 has
`milestone: MVP` and `tier: 1`.

The template guard runs `repos` over the fake host on each of the engine
template's games, and compares the files its `ci.yml` tests for
(`[ ! -f <file> ]`) with the first commit's, and with `.gitignore`.

Deviations: none.

Guard: `a_new_games_first_commit_holds_what_its_ci_requires` (`crates/cli/src/template/tests.rs`) fails when a template's `ci.yml` requires a file the first commit lacks.
Follow-ups: none
Behaviour: shuyi-cli: `repos` runs `cargo generate-lockfile` before a game's first commit when it has no `Cargo.lock`, so it now needs cargo and what resolving the game's dependencies needs; its `git` line and `new`'s closing note changed their text.
Templates: none, only a test of the template was added; neither the format nor the composer changed.
Skills: none, no schema, template, format or problem code changed, and the pack says nothing of the lock.
Coordinated: told 2005 (`aeb4799ed191dab3c`), 4222 (`a8a4cac3fe8105b9d`) and 4704 (`a047d23532683bf11`) before the first edit
Coordinated: 2005 (#1140 adds 4724 to the same `blocked_by` line; this lands first and #1140 keeps all three ids)
Coordinated: 4704 (this changes only its `milestone` and `tier` lines; 4704 moves its file and edits below the frontmatter)
