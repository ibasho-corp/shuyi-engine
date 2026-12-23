---
id: "3508"
title: CI has a timeout on every job, and a weekly budget check of its runs
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3508 — CI has a timeout on every job, and a weekly budget check of its runs

## Context

Nothing caps a CI job that hangs, and nothing measures CI's own cost. A
blind-spot audit of the engine (2026-11-22) found it.

- **Few timeouts.** Of `ci.yml`'s 32 jobs on a runner, 4 have a
  `timeout-minutes` (`checks`, `mcp-client`, `crew`, `reuse`; read on
  2026-12-22). `release.yml`, `binaries.yml`, `export.yml`,
  `pages.yml`, `compile-times.yml` and others have none. GitHub's default
  is 360 minutes, so a hung Xvfb capture or browser holds a runner for
  six hours. The longest job measured by the audit of 2026-12-22 took
  32.4 minutes. A timeout caps a hung job; it makes no run faster.
- **The runs.** That audit measured, from the jobs API around 2026-12-21:

  | Runs | Median wall | Median runner-minutes |
  | ---- | ----------- | --------------------- |
  | a push to `main` (36) | 34.1 minutes | 372 |
  | a code pull request (27, the sound jobs included) | 31.3 minutes | 403 |
  | a docs-only pull request (5) | 8.9 minutes | 24 |

  The slowest successful push run took 102.7 minutes, before quad-snd's
  removal (3079, done).
- **The queue.** 118 of `ci.yml`'s jobs ran at once on 2026-12-21, so the
  20 concurrent jobs this ticket first named are no limit now. The
  median of a run's longest wait for a runner was 0.4 minutes, but 10 to
  24 minutes in bursts of merges.

The repository is public, so standard runners' minutes cost nothing. What
bites is the wall time an agent waits for its pull request's run, and the
queue in a burst. Every new target, template, example and tutorial step
adds a build, so both grow with the backlog.

What moved out: saving caches from the default branch only is 3923
(done, ADR-0207), and the cache's ceiling, its prune and shared keys are
3965.

The patterns to follow: `cargo xtask check-workflows`
(`crates/xtask/src/workflows.rs`, ten rules) reads every workflow;
`tools/ci-jobs.ron` (ADR-0188) is the jobs' ledger, with each job's
measured seconds; `tools/compile-budget.ron` (ADR-0049) is a budget CI
holds a measurement to. ADR-0130 rules which caching steps a job with the
private files may have; this ticket keeps that guard.

Amended 2026-12-22 (audit): the timeouts land first and alone; the
composite setup step and the budget split off; the ceilings come from
runs measured on the day, pull requests' too, and the rules match today's
`check-workflows`.

## Nick input

None.

## Scope

**In:**
- `cargo xtask check-workflows`' rule 11: every job on a runner has a
  timeout. It covers `launch.yml`'s jobs (3336), which set their own.
- A `timeout-minutes` on every job of the root's workflows and of the
  template's (`templates/shuyi-default/**/.github/workflows/`), set from
  measured times.
- **The composite Rust setup** (*Split* below): one local action for the
  steps that begin most jobs.
- **The budget** (*Split* below): `cargo xtask ci-budget` measures a week
  of CI's runs, `main`'s and the pull requests', and holds them to
  `tools/ci-budget.ron`; `.github/workflows/ci-budget.yml` runs it weekly.
- An ADR for each policy; the docs map's row for the ledger; the
  `run-gates` skill's line for the rule.
- What changes for a game: a new game's workflows get timeouts (the
  template). No public API changes; the game's own workflows are its own.

**Out (do not do):**
- Skipping the jobs a change to xtask alone can't reach: 4201.
- The cache's ceiling, the prune of superseded cache generations, and
  merging two jobs' caches under one shared key: 3965.
- Changing what any job checks, or its runner.
- Opening a GitHub issue from the budget run: a failing budget is a red
  scheduled run, and the session that sees it writes a ticket
  (`write-ticket`). 3968's daily check lists a scheduled workflow whose
  last run failed.

**Either order with 3965:** if 3965 is done, `crates/xtask/src/ci_budget.rs`,
`tools/ci-budget.ron` (with `cache_bytes` and `generation_bytes`) and
`ci-budget.yml` (its `prune` and `cache` jobs) exist: add the runs'
ceilings to that ledger, the runs' measure to that command, and the
weekly `budget` job to that workflow; and when the composite replaces the
rust-cache steps, carry each `shared-key` 3965 set, and which job saves
it, into its inputs. If not, create the three files with the runs' parts
only (their header comments say 3965 adds the cache's), and nothing else
to do.

**From 3593 (done):** `tools/ci-jobs.ron` holds each job's measured
seconds: step 2's table can start from it. Read runs for `ci-budget`
through `crates/xtask/src/ci_jobs.rs`' `--measure` code where it can.

**Either order with 3553:** if 3553 is done, `mutants.yml` has no weekly
jobs and there is nothing to time there; if not, give `weekly-baseline`,
`weekly` and `weekly-adapters` a `timeout-minutes: 120` so
`check-workflows` passes, and 3553 deletes them.

**Estimated size:** about 1,150 lines (code 550, tests 400, docs 200):
the timeouts 300, the composite 300, the budget 550.

**Split:** past 400 lines, so first, before any code: split off two new
tickets and take them out of this one, its title and its criteria: *The
composite* below with step 4, and *The budget* below with steps 5 to 7.
This ticket then lands steps 1 to 3 and its part of 8. Move the clause
with 3965 to both, and make 3965's and 3553's clauses name the new
tickets.

**The composite** (the redundancy sweep of 2026-11-28).
`Swatinem/rust-cache` stands in 51 steps of the root's workflows, 28 of
them in `ci.yml`, each with the same `save-if`, beside
`scripts/install-rust.sh` and 37 `scripts/setup-linux.sh` steps (counted
on 2026-12-22). `.github/actions/rust-setup/action.yml` runs the three
after the checkout. Its inputs: `key`, `shared-key` (if 3553 has not
removed them, mutants' `pr` and `weekly` share `mutants`, and `adapters`
and `weekly-adapters` share `mutants-adapters`), `workspaces` and whether
to run the Linux setup; the `save-if` is written once. It also takes a
`save` input, true by default: a job that shares a key but isn't its saver
passes false, which gives the rust-cache step `save-if: false` (one job
saves each shared key, 3965's rule in `check-workflows`). It saves lines
and edits, no time.
- `check-workflows` must learn to read it first, or every converted job
  fails: rule 8 (`workflows/install.rs`) sees an install only in a job's
  own `run:`, and rules 1 and 3 read a `rust-cache` step only in a
  workflow, while an action's file gets the download check alone.
- Some jobs keep their own steps: `msrv` reads its cache key between the
  install and the cache, `checks` installs a nightly between them, and
  `templates` sets Linux up first in a bare container. `export.yml` and
  `playtest.yml` keep theirs too: they run in games, which have no such
  local action. List what stays in the notes.

**The budget.** It measures what an agent waits for, not only `main`:
4201's saving, for one, shows only on pull requests.

## Implementation steps

1. **Rule 11.** In `crates/xtask/src/workflows.rs`, beside its ten rules
   and over their parse: a job with `runs-on` and no `timeout-minutes`
   fails, naming the file and the job. The value is an integer from 1 to
   120, or `${{ inputs.<name> }}` where the input has a number default
   from 1 to 120 (`playtest.yml`). A job that calls a workflow (`uses:`)
   is skipped: GitHub allows no timeout there, and the called workflow's
   jobs carry it. Two jobs are exceptions, named in a new
   `long_timeouts` map of `tools/ci-jobs.ron` with the reason:
   - `ci.yml`'s `reuse`, 180: it waits for another run to end;
   - `agent-eval.yml`'s `run`, `${{ matrix.timeout }}`: `eval-plan`
     works it out at run time, up to GitHub's 360
     (`crates/xtask/src/eval/plan.rs`, `JOB_LIMIT_MINUTES`), so no static
     check can read it.

   An exception for a job that no longer needs one fails too.
2. **Measure the timeouts.** For each job, take its longest duration
   over the last 20 successful push runs of its workflow on `main` (`gh
   api repos/ibasho-corp/shuyi-engine/actions/runs/<id>/jobs`), or over the
   runs there are. Its timeout is twice that, rounded up to 5 minutes,
   at least 10. Put the table (job, longest, timeout) in the completion
   notes. A template job, which only runs in a game, gets the time of the
   `templates` job's matching step in the engine's CI, by the same rule.
   A job with a timeout keeps it. `compile-times.yml`'s job has none
   today (3415's Out leaves it here): if 3415 is done, its completion
   notes give the job's time with the new lib and rules measures, and
   that time goes in the table; if not, measure it as the others.
3. **Set them** on every job rule 11 names, in the root's workflows and
   the template's, until `check-workflows` passes. `export.yml` stays
   byte-identical to the template's.
4. **(The composite.)** Teach `check-workflows` to read a local action's
   steps: rules 1 and 3 over its `rust-cache` step and the job's `with:`,
   and rule 8 counts a step that uses it as an install, once the action
   itself installs before anything runs cargo. Add the action, convert
   the jobs, and compare the cache keys before and after: a changed key
   makes every job's first run cold.
5. **(The budget: the ledger.)** `tools/ci-budget.ron`, read by
   `crates/xtask/src/ci_budget.rs` with `serde` and `ron` (as `flaky.rs`
   reads `flaky.ron`), its header comment saying what reads it and how to
   change a ceiling (a ticket that raises one says why). For `main`'s
   successful push runs of `ci.yml` in the week: the slowest wall time
   (`run_started_at` to `updated_at`), the median summed job minutes, and
   the most jobs that weren't skipped in one run. For pull requests, by
   group: the median wall time. Each ceiling is the measured week's
   number plus 10 %, taken the day this lands, from runs after 3079's
   merge. No number here is a ceiling. A run whose `reuse` job ran is left
   out of every measure: it took another run's results (ADR-0226, and 4260
   on `main`), and on `main` it would pull the median down (72 of 188
   pushes there were docs-only, the kind 4260 reuses, in the audit of
   2026-12-22).
6. **(The budget: the command.)** `cargo xtask ci-budget [--repo
   <owner/name>]` lists the week's finished runs of `ci.yml` and their
   jobs through `gh api`. Pull requests' runs are grouped by their files,
   as `ci_classify` (`scripts/ci-changes.sh`) classes them: docs-only,
   `crates/xtask` only, code, and code with sound. `main`'s runs of the
   index bot's commits are a group of their own. It writes a Markdown
   table to standard output and to `$GITHUB_STEP_SUMMARY` when that is
   set: for each group the count, the median and 90th-percentile wall
   time, the median runner-minutes and the longest wait for a runner;
   each measure against its ceiling; and the five longest jobs. It fails
   past any ceiling, naming it. A group with no run passes and says so.
   The API calls sit behind one small function, so the logic takes JSON
   fixtures.
7. **(The budget: the workflow.)** `.github/workflows/ci-budget.yml`,
   `permissions: {}` at the top: job `budget`, weekly (`cron: "41 4 * *
   1"`, the `if:` reading `github.event.schedule`) and on
   `workflow_dispatch`: `actions: read` and `pull-requests: read`, runs
   `cargo xtask ci-budget`, with `GH_TOKEN: ${{ github.token }}`, a
   timeout, pinned actions and `persist-credentials: false`, so
   `check-pins`, `check-workflows` and zizmor pass. GitHub dispatches
   only a workflow on the default branch, so for the PR it also runs on
   `pull_request` on its own paths, as `crew-watch.yml`'s `dry-run` does.
8. **The ADR** (`write-adr`), one per part that lands: a timeout on every
   job, twice its longest; the runs' ceilings and why (the wall time
   agents wait for, the queue in a burst). They name ADR-0130 and
   ADR-0207 as rules they sit beside, and amend nothing. **The docs**
   (`document`): the `run-gates` skill's line on `check-workflows` names
   the timeouts; with the budget, a row in `docs/README.md` for
   `tools/ci-budget.ron`. Run `pwsh -File
   scripts/sync-agent-skills.ps1 -Check`.

## Acceptance criteria

- [ ] `cargo xtask check-workflows` passes on the repository.
- [ ] Rule 11 has fixtures it refuses: a job with no timeout, one with
      `timeout-minutes: 200`, one of 180 with no entry in
      `long_timeouts`, and an entry whose job is gone; and it passes a job
      that calls a workflow with no timeout, a `${{ inputs.<name> }}`
      timeout with a default of 30, and `reuse` at 180 with its entry.
- [ ] Every job on a runner in the root's and the template's workflows
      has a timeout, and each one set here is at least twice its longest
      measured duration; the table is in the completion notes.
- [ ] ADR-0130's test passes unchanged.
- [ ] (The composite.) Fixtures: a job set up only through the composite
      passes rule 8; a composite without the `save-if`, and one that
      doesn't install, fail. The notes list the jobs converted, those left
      and why, and the cache keys before and after.
- [ ] (The budget.) `cargo xtask ci-budget` fails a fixture one past each
      ceiling and passes one at it; groups a docs-only, an xtask-only, a
      code and a sound pull request rightly; leaves a run whose `reuse` job
      ran out of every measure (a fixture with one reused run among full
      ones); and passes a week with no run, saying so.
- [ ] (The budget.) The first run after the merge is green, its output in
      the notes of the PR; zizmor and `check-pins` pass the workflow.
- [ ] The ADR and the docs are written.
- [ ] The book's chapter is updated (2802), or the completion notes have
      a `Book:` line saying why not (CI's own checks; no game reads them).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `workflows.rs`, rule 11's refusals and passes over small YAML
  fixtures, and the test that runs the rules over the repository's own
  workflows.
- Unit (the composite): rules 1, 3 and 8 over a workflow and its action.
- Unit (the budget): the ledger parses; the measures from a jobs-API JSON
  fixture (skipped jobs not counted, the median of an even count); the
  groups; each ceiling's edge.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
