---
id: "4239"
title: "A reused CI job runs no `cargo xtask` command whose result a docs push can change"
type: bug
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: medium
status: in-progress
blocked_by: []
nick_input: none
completed:
---

# 4239 — A reused CI job runs no `cargo xtask` command whose result a docs push can change

## Context

4236 (ADR-0243) moved xtask's tests out of the jobs a docs-only push
reuses (ADR-0226): they read the repository's docs and tickets, so a
reused result could be stale. The reused jobs still run `cargo xtask`
commands that read docs or tickets:

- `checks` runs `cargo xtask check-layers`, whose platform facts name
  open tickets (`tools/platform-facts.ron`'s sign-offs, read against the
  names in `tickets/open/` and `tickets/done/`), and `cargo xtask
  check-context`, and the commands listed in `ci.yml` under the
  comment *Moved from `tickets`*;
- `sound-give-up` runs `cargo xtask check-docs` and `check-links`, and
  xtask's tests (`check-workflows`' `XTASK_ALLOWED` names it, with why).

A docs push that breaks one of `checks`' commands after a green run is
caught by xtask's tests in `xtask-tests`, which run the same checks on
the tree on every push. `sound-give-up`'s are not: they run on the tree
giving up leaves (`cargo xtask sound-parity give-up --apply`), which no
other job checks. A page of `docs/research/` linking to
`.claude/skills/run-gates/reference/sound-parity.md` passes
`check-links` on the tree, and fails it once giving up removes that file
(the footprint's check leaves `docs/research/` out). And a docs push that
fixes a check after a failed run reuses the old failure, as PR #1057's
did (4236's Context).

A second sighting, on 2026-12-19: PR #1080 fixed `tickets/README.md`,
over its cap in `tools/context-budget.ron`, with a docs-only push at
`d2d10671c`. It reused run 50562546187, whose `test` (xtask's
`the_repository_is_within_its_budget_and_its_table_of_gates_is_written`),
`checks` (*Check a new game's reading budget*, `cargo xtask
check-context`), `coverage` and mutants' baseline had failed on that cap.
4236 moved the xtask test out of `test` and `coverage`; `checks`' step is
this ticket's.

## Nick input

None.

## Open questions

- Q1 [fact] Which `cargo xtask` commands of the reused jobs read a docs,
  tickets or site path? | default: `checks`' `check-layers` and
  `check-context`, and `sound-give-up`'s | settled by doc: a read-only
  survey of each command. Beside those, `check-modules` (its guides check
  lists `tickets/` and the guides' links into `docs/`,
  `crates/xtask/src/guides.rs:392`), `sound-parity budget` (a raise's
  ticket in `tickets/`, `crates/xtask/src/sound_parity/budget.rs:100`) and
  `eval-reference` (the names in `tickets/done/`, for warnings only,
  `crates/xtask/src/eval/reference.rs:282`). The others read only code
  paths; `docs-rs` copies the tracked tree, and rustdoc reads none of its
  docs.
- Q2 [technical] (needs Q1) Move each, or make it read only code? |
  default: whichever is smaller | settled by agent: §Scope. Split
  `check-layers`' platform facts and `check-modules`' guides into
  `check-platform-facts` and `check-guides`, light commands `tickets`
  runs; `checks` runs `check-context --game`, a new game's rows alone;
  `sound-parity budget` moves to `xtask-tests`, as it needs the engine's
  build, which `tickets` has none of.
- Q3 [technical] (needs Q1) Where do `sound-give-up`'s checks of the docs
  run? | default: listed with why | settled by agent: §Scope. `tickets`'
  last step gives up in its checkout and runs `check-docs`, `check-links`,
  `check-platform-facts`, the skill loaders' check and the grep for what
  is left, all of them cheap and reading the light build's binary as
  built. `give-up --apply` itself, and xtask's tests on that tree, stay,
  listed with why.
- Q4 [technical] How does a test hold the list to the commands' readers?
  | default: a test per reader | settled by agent: rule 5 classes every
  `cargo xtask` command a reused job runs, code or docs, and fails one it
  doesn't class, so a command a reused job gains is read before it runs
  there; a test holds each entry to a command xtask runs, and the
  readers split off to `Docs`.

## Scope

**In:**
- List each `cargo xtask` command a job in `reuse`'s `JOBS` runs, and
  the docs, tickets or site paths it reads (4236's completion notes list
  the readers of the tests; the commands share them).
- Move each command that reads such a path to a job that runs on every
  push (`tickets`, `site` or `xtask-tests`), or make it read no such path.
  `sound-give-up`'s checks keep running on the tree giving up leaves: a
  job that runs them on every push applies `give-up --apply` first, or
  they stay where they are, listed with why.
- **Guard:** `check-workflows`' rule 5 fails a reused job that runs a
  `cargo xtask` command a list in `crates/xtask/src/workflows/reuse.rs`
  marks as reading docs, and a test holds that list to the commands'
  readers.

**Out (do not do):**
- xtask's tests: 4236 moved them.
- Classing docs paths as `code`: every docs-only pull request would run
  all of CI (ADR-0243, Alternatives).

## Implementation steps

1. List the commands and what each reads.
2. Move or change each, and its `GATES` row in `crates/xtask/src/gates.rs`.
3. Write the guard, with a failing fixture.
4. Drop `sound-give-up` from `XTASK_ALLOWED` if its xtask tests move.

## Acceptance criteria

- [ ] No job in `reuse`'s `JOBS` runs a command that reads docs, tickets
      or the site's prose, or one that does is listed with why.
- [ ] The guard fails a fixture job that runs such a command.
- [ ] `gates --fast` and xtask's tests pass locally.

## Tests required

- Rule 5 over a fixture workflow, failing and passing.

## Completion notes
