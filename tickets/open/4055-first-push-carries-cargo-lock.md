---
id: "4055"
title: "A new game's first push carries its Cargo.lock, so its first CI run on main passes"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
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

**Decision:** does the first release wait for this fix? No ticket that
the first release waits for needs it, so it joins that list only on
Nick's word (D-2026-12-14.3). The work can start without the answer. The
answer changes only the milestone.

- **Yes:** the first release ships it. Everyone who makes a game and its
  repositories with the released tools gets a green first check. The
  release waits for one more small fix.
- **No:** the release may ship without it. Until the fix lands, a new
  game's very first check on GitHub is red, and the person has to add one
  file by hand to turn it green.

**Recommendation:** yes. It is small, and a red mark on a game's first
minute is the first thing a new maker would see.

## Open questions

- Q1 [technical] How does `Host` run cargo so the fake records it? | default: the host's command runner | settled by agent: Scope, *Settled by the cold read*
- Q2 [technical] How does the guard find the files `ci.yml` requires? | default: its `[ ! -f … ]` steps | settled by agent: Scope, *Settled by the cold read*
- Q3 [fact] Does a `.gitignore` drop `Cargo.lock`? | default: no | settled by agent: Scope, *Settled by the cold read*
- Q4 [product] Does the first release wait for this fix? | default: yes, it joins 2005's `blocked_by` with `milestone: MVP` and `tier: 1` | open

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

- [ ] Over the fake host, `repos` on a fresh game runs `cargo generate-lockfile` before the first commit, and `Cargo.lock` is in it.
- [ ] A failing `cargo generate-lockfile` fails the step with its output, and no push follows.
- [ ] A folder that already has commits is not touched (the existing tests pass unchanged).
- [ ] The template guard test fails when a template's `ci.yml` requires a file the first commit lacks (checked by a fixture `ci.yml`).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the plan line with and without a lock.
- Integration: `repos` over the fake host, success and failure of the
  lock step; the template guard.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Guard:` line, and always a `Follow-ups:`
line naming the tickets it leaves or saying `Follow-ups: none`.)*
