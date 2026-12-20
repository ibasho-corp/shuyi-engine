---
id: "4239"
title: "A reused CI job runs no `cargo xtask` command whose result a docs push can change"
type: bug
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-19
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

- [x] No job in `reuse`'s `JOBS` runs a command that reads docs, tickets
      or the site's prose, or one that does is listed with why.
- [x] The guard fails a fixture job that runs such a command.
- [x] `gates --fast` and xtask's tests pass locally.

## Tests required

- Rule 5 over a fixture workflow, failing and passing.

## Completion notes

Done on 2026-12-19.

- **What the reused jobs' commands read** (step 1, Q1): a read-only survey
  of each `cargo xtask` command a job of `reuse`'s `JOBS` runs. Five read
  a docs, tickets or site path: `checks`' `check-layers` (its platform
  facts list `tickets/`), `check-context` (every capped file) and
  `sound-parity budget` (a raise's ticket); `modules`' `check-modules` (its
  guides list `tickets/` and link into `docs/`); `eval`'s
  `eval-reference` (the done tickets, for warnings only); and
  `sound-give-up`'s `give-up --apply`, `check-docs` and `check-links`. The
  others read only code paths.
- **Moved or changed** (step 2): `check-platform-facts` and `check-guides`
  are light commands split off `check-layers` and `check-modules`, run in
  `tickets`; `checks` runs `check-context --game`, a new game's rows alone
  (the light build refuses `--game`); the sound budget's step moved to
  `xtask-tests` (Linux, depth 2), as it needs the engine's build.
  `GATES`: `tickets' checks` gains the two commands, and `sound budget` is
  `xtask-tests`' and runs on any change locally.
- **`sound-give-up`'s checks** (Q3): `tickets`' last step gives up in its
  checkout, resolves the lock again with `cargo metadata`, and runs
  `check-docs`, `check-links` and `check-platform-facts` with the light
  binary as built, then the skill loaders' check and the grep for what is
  left, moved from `sound-give-up`. Checked on a given-up scratch
  worktree of this branch: all pass, and the platform facts need the
  lock resolved again (30 errors without it). `give-up --apply` and
  xtask's tests on that tree stay, listed with why (`DOCS_ALLOWED`,
  `XTASK_ALLOWED`).
- **Guard** (step 3): rule 5 classes every `cargo xtask` command a reused
  job runs in `COMMANDS` (`crates/xtask/src/workflows/reuse.rs`), by its
  leading words, as `Reads::Code` or `Reads::Docs`. One that reads docs
  fails, but in a job `DOCS_ALLOWED` names with why, and one no entry
  classes fails too. Fixtures fail and pass; a test holds each entry to a
  command xtask runs, and the split readers to their classes.
- The sound footprint covers the new mentions (the budget's step in
  `xtask-tests`, `tickets`' last step, rule 5's two entries) and the
  edited lines it quotes.
- Docs: `docs/platform-backends.md`, the docs map's guides row, the
  work-ticket skill's platform facts line, the run-gates skill's table
  and `reference/tickets.md`, and the commands' usage.

Deviations:

- Step 4: `sound-give-up` stays in `XTASK_ALLOWED`. Its tests on the given-up
  tree check that xtask still builds and passes without the chain, which
  no job running on every push can do without a second full test run.
- `sound-give-up`'s skill-loaders check and grep for what is left are no
  `cargo xtask` command, but they read docs too, so they moved with the
  rest to `tickets`; rule 5 classes only `cargo xtask` commands.
- `eval-reference` stays in `eval`, listed with why: the done tickets
  only make warnings.

Follow-ups: none
Guard: `check-workflows`' rule 5 fails a reused job that runs a `cargo xtask` command `COMMANDS` classes as reading docs, unless `DOCS_ALLOWED` lists it with why, and one `COMMANDS` doesn't class (`a_reused_job_that_runs_a_command_reading_docs_fails`, `a_reused_job_that_runs_an_unclassed_command_fails`)
Book: none, no public API changed
Skills: none, no schema, template, format or problem code changed
Sound parity: none, the gates are unchanged: `give_up.rs` only names the job that now allows `KEPT`'s lines, and the budget's check moved job, not rule
Behaviour: none, CI's jobs and xtask's own commands only
No break.
Coordinated: told 3761, 2843, 3512, 3591, 3289 and 4240 the files (ci.yml, gates.rs, reuse.rs, the run-gates skill)
Coordinated: 4240 (#1082 owns xtask-tests' steps; the sound budget step goes after its coverage upload, Linux only, with `fetch-depth: 2`; whichever lands second resolves the job)
Coordinated: 2843 (#1079 adds `check-readme` to `tickets` and "tickets' checks"; whichever lands second keeps both sets of lines and runs `check-context --write`; `tickets` is never reused, so rule 5 needs no class for it)
