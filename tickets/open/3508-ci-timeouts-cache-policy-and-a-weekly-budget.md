---
id: "3508"
title: CI has a timeout on every job, and a weekly budget check of its runs
type: infra
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3508 — CI has a timeout on every job, and a weekly budget check of its runs

## Context

Nothing measures or caps CI's own cost. A blind-spot audit of the engine
(2026-11-22) found it, and this ticket's writer checked it again on
2026-11-23:

- **No timeouts.** `grep -c timeout-minutes .github/workflows/*.yml`
  gives 0 for `ci.yml` (32 jobs: 27 on a runner, 5 calling a
  workflow), `changes.yml`, `sound-parity.yml`, `export.yml`,
  `compile-times.yml`, `pages.yml` and the rest. Only
  `mutants.yml` (4 jobs: 15, 30, 90 and 90 minutes), `playtest.yml` (an
  input, `timeout-minutes`) and `pr-title.yml` set one. GitHub's default
  is 360 minutes, so a hung Xvfb capture or a hung browser holds a runner
  for six hours.
- **No cache policy.** `Swatinem/rust-cache` is used 35 times in the
  root's workflows (21 in `ci.yml`, 6 in `mutants.yml`, 2 in
  `sound-parity.yml`, one each in six others), and in the template's
  `ci.yml` and `export.yml`. None sets `save-if`, so a pull request's run
  saves caches of its own beside `main`'s.
- **The cache is at GitHub's limit.** `gh api
  repos/ibasho-corp/shuyi-engine/actions/cache/usage` gave 11,853,596,791
  bytes in 64 entries on 2026-11-22 and 10,528,934,439 bytes on
  2026-11-23, against the repository's 10 GB. GitHub then evicts the
  least recently used entries, and jobs build cold. Of the 60 entries
  listed on 2026-11-23 (`gh api …/actions/caches?sort=size_in_bytes`),
  56 were `main`'s (9.81 GB):
  - most keys are there twice, one per dependency hash (the key's last
    part, `…-786d4027` and `…-4cd8ffdc`): the superseded one stays until
    it is evicted;
  - the `tutorial` matrix job (`ci.yml`, `tutorial (${{ matrix.step }})`,
    one workspace per step) wrote 13 entries of 149–192 MB under one key
    prefix, `v0-rust-tutorial-Linux-x64-eb21f145-`, because its key names
    no step.
  - the two pull-request refs held 4 entries (1.03 GB), the
    `sound-parity` and `web-render` builds.
- **The runs.** One push to `main` (CI run 45078957922) ran 52 jobs (49
  that weren't skipped) for 240 runner-minutes and 56 minutes of wall
  time; `sound-parity / sound-parity` took 33 of them. Run 44474708379
  took 303 runner-minutes and 67 minutes (`templates (grid)`, 67). Run
  45108481844 took 165 minutes and 18. Measured with `gh api
  repos/ibasho-corp/shuyi-engine/actions/runs/<id>/jobs`, summing
  `completed_at - started_at`.

The repository is public, so standard runners' minutes cost nothing. What
does bite is the 10 GB cache, the account's concurrent jobs (20, 5 of
them macOS, on GitHub's Free plan), and the wall time an agent waits for
before it can merge. Every new target, template, example and tutorial
step adds a full build, so all three grow with the backlog.

**Split, 2026-12-11.** Saving caches from the default branch only (this
ticket's old step 1 rules 2–4, step 4 and step 5) moved to 3923, measured
again on PR #860: no cache of `main`'s was left at all, and every job of
the run built cold. This ticket keeps the timeouts, the composite setup
step, and the budget with its prune.

**Split, 2026-12-14.** The cache's ceiling (`cache_bytes`), the prune of
superseded generations, and merging caches under shared keys moved to
3965. The retro of PRs #838–#941 measured the cache at 10.9 GB, all of it
`main`'s, with the weekly jobs' caches evicted; 3965 has the numbers.
This ticket keeps the timeouts, the composite setup step, and the
weekly budget of `main`'s runs (wall time, runner minutes, jobs).

The patterns to follow: `cargo xtask check-pins`
(`crates/xtask/src/pins.rs`, ADR-0037) walks every `.github/workflows`
folder and checks the `uses:` lines; `tools/flaky.ron` with `cargo xtask
flaky` (ticket 2064) is a ledger CI reads; `tools/compile-budget.ron`
(ADR-0049) is a budget CI holds a measurement to. ADR-0130 rules which
caching steps a job with the private files may have
(`cache-targets: ${{ hashFiles('.github/actions/private-files/action.yml') == '' }}`);
this ticket keeps that guard and adds to it.

## Nick input

None.

## Scope

**In:**
- `cargo xtask check-workflows`'s timeout rule: every job has a
  timeout. The lint covers `launch.yml`'s jobs (3336), which set their
  own `timeout-minutes`.
- A `timeout-minutes` on every job of the root's workflows and of the
  template's (`templates/shuyi-default/**/.github/workflows/`), set from
  measured times.
- `cargo xtask ci-budget`: measures a week of `main`'s CI runs and
  holds them to `tools/ci-budget.ron`.
- `.github/workflows/ci-budget.yml`: the budget every week.
- An ADR for the policy; the docs map's row for the ledger; the
  `run-gates` skill's line for the new gate.
- What changes for a game: a new game's `ci.yml` and `export.yml` get
  timeouts (the template). No public API changes; the
  game's own workflows are its own.

**Out (do not do):**
- Skipping a job when the pull request's crates are outside its
  dependency closure. The budget shows first whether it is needed; when
  the budget fails, write that ticket then.
- The cache's ceiling, the prune of superseded cache generations, and
  merging two jobs' caches under one shared key: 3965.
- Moving the tutorial's web builds out of `web-render`: 3502 does it.
- Saving caches from the default branch only, and `check-workflows`'
  cache rules: 3923 (done). **From 3923 (done):** `check-workflows`
  exists with its cache rules (`crates/xtask/src/workflows.rs`, ADR-0207)
  and every rust-cache step has its `save-if` (`workflows.rs`' `SAVE_IF`):
  add the timeout rule to `workflows.rs`, move the `save-if` into the
  composite of *One Rust setup step first*, extend rule 1 to read the
  composite as well as each workflow, and give the composite a
  `shared-key` input (mutants' `pr` and `weekly` share `mutants`,
  `adapters` and `weekly-adapters` share `mutants-adapters`).
- Changing what any job checks, or its runner.
- Opening a GitHub issue from the budget run: a failing budget is a red
  scheduled run, and the session that sees it writes a ticket
  (`write-ticket`). 3968's daily check lists a scheduled workflow whose
  last run failed.

**Either order with 3965:** if 3965 is done, `crates/xtask/src/ci_budget.rs`,
`tools/ci-budget.ron` (with `cache_bytes` and `generation_bytes`) and
`ci-budget.yml` (its `prune` and `cache` jobs) exist: add the runs'
ceilings to that ledger, the runs' measure to that command, and the
weekly `budget` job to that workflow; and when the composite of *One
Rust setup step first* replaces the rust-cache steps, carry each
`shared-key` 3965 set into its input. If not, create the three files
with the runs' parts only (their header comments say 3965 adds the
cache's), and nothing else to do.

**Either order with 3502:** if 3502 is done, its `web-tutorial` job gets
its timeout in step 3 like every other job; if not, nothing to do here
(`check-workflows` makes 3502's new job carry one).

**From 3593 (done):** `ci.yml`'s short jobs are its `lint` and `checks`
jobs, and the `tutorial` job is two legs of five steps whose rust-cache
key is already the leg's (`tutorial-<index>`): give those jobs their
timeouts (`checks` has 45 minutes, `layers`' 20 plus the
steps it gained), and read runs for `ci-budget` through
`crates/xtask/src/ci_jobs.rs`' `--measure` code where it can.
`tools/ci-jobs.ron` holds each job's measured seconds: step 2's table
can start from it.

**Either order with 3553:** `mutants.yml`'s `weekly-baseline`, `weekly`
and `weekly-adapters` jobs have no `timeout-minutes` today, and their
scheduled runs never finish (3553's *Context*). If 3553 is done, they
have timeouts of 1 to 120 minutes: keep them (step 3's "`mutants.yml`'s
stay"). If not, give each a `timeout-minutes: 120` so `check-workflows`
passes, and leave their sharding to 3553, which keeps or lowers them.

**Estimated size:** about 950 lines (code 440, tests 330, docs 180),
since the cache rules went to 3923 and the cache's budget to 3965.

**Split:** past 1,000 lines, split off steps 6–8 (the `ci-budget`
command, its ledger and the scheduled workflow) into a new ticket.

**One Rust setup step first** (the redundancy sweep of 2026-11-28): `rustup show`,
`Swatinem/rust-cache` and `scripts/setup-linux.sh` begin about 38
jobs. Add `.github/actions/rust-setup/` (a composite action with
inputs for the cache key, the `shared-key` and whether to run the setup
script, and the `save-if` written once, as 3923 (done) left it: its line in
**Out**), and call it from every engine job before adding the
timeouts. `export.yml` keeps its own steps: it is byte-identical to
the template's and runs in games, which have no such local action.

## Implementation steps

1. **The gate.** Add `crates/xtask/src/workflows.rs`, run as `cargo
   xtask check-workflows` (`main.rs`, its usage text and module list) and
   listed in `gates.rs` beside `check-pins` (fast, no network), and run
   by a step of `ci.yml`'s `tickets` job beside `cargo xtask check-pins`
   (CI runs no `cargo xtask gates`; 3923 added the step).
   It reads
   each `*.yml` and `*.yaml` in every `.github/workflows` folder that
   `check-pins` walks (reuse its walk), parses it with `serde_norway`,
   and fails, naming the file, job and step:
   a job with `runs-on` and no `timeout-minutes`. The value is an
   integer from 1 to 120, or `${{ inputs.<name> }}` where the input has
   a number default from 1 to 120 (`playtest.yml`). A job that calls a
   workflow (`uses:`) is skipped: GitHub allows no timeout there, and
   the called workflow's jobs carry it. A file that doesn't parse is a
   failure too. 3923 made the module: this is a rule beside its three,
   reusing its walk and parse.
2. **Measure the timeouts.** For each job, take its longest duration
   over the last 20 successful push runs of its workflow on `main` (`gh
   api repos/ibasho-corp/shuyi-engine/actions/runs/<id>/jobs`), or over the
   runs there are. Its timeout is twice that, rounded up to 5 minutes,
   at least 10. Put the table (job, longest, timeout) in the completion
   notes. A template job, which only runs in a game, gets the time of the
   `templates` job's matching step in the engine's CI, by the same rule.
3. **Set them.** Add `timeout-minutes` to every job step 2 measured: the
   27 of `ci.yml` that run on a runner, `changes.yml`'s `detect`,
   `sound-parity.yml`'s two, and those of `export.yml`,
   `compile-times.yml`, `pages.yml`, `calibrate.yml`, `flaky-rerun.yml`,
   `codeql.yml`, `scorecard.yml`, `security.yml`, `sonar-triage.yml`,
   `dependabot-waiting.yml` and `notify-dependents.yml`, and the
   template's. `mutants.yml`'s stay. `compile-times.yml`'s job has
   none today (3415's Out leaves it here): if 3415 is done, its
   completion notes give the job's time with the new lib and rules
   measures, and that time goes in step 2's table; if not, measure it
   as the others. Run `check-workflows` until it passes.
4. (The cache's `save-if`: moved to 3923.)
5. (Its check on a pull request: moved to 3923.)
6. **The ledger.** `tools/ci-budget.ron`, read by
   `crates/xtask/src/ci_budget.rs` with `serde` and `ron` (as
   `flaky.rs` reads `flaky.ron`), with a header comment saying what reads
   it and how to change a ceiling (a ticket that raises one says why).
   Its ceilings (the cache's are 3965's, see the clause):
   - `main_wall_minutes: 60`, the slowest successful push run of
     `ci.yml` on `main` in the week, `run_started_at` to `updated_at`;
   - `main_runner_minutes: 300`, the median of those runs' summed job
     durations;
   - `main_jobs: 60`, the most jobs that weren't skipped in one of them.
7. **The command.** `cargo xtask ci-budget [--repo <owner/name>]`
   lists the week's successful push runs of `ci.yml` on the default
   branch and their jobs through `gh api` (as `tickets.rs` lists the
   game's tickets). It writes a Markdown table to standard output and to
   `$GITHUB_STEP_SUMMARY` when that is set: each measure, its ceiling,
   and the five longest jobs. It fails past any ceiling, naming it. With
   no run in the week it passes and says so. The API calls sit behind one
   small function, so the logic takes JSON fixtures.
8. **The workflow.** `.github/workflows/ci-budget.yml`, `permissions:
   {}` at the top: job `budget`, weekly (`cron: "41 4 * * 1"`, the `if:`
   reading `github.event.schedule`) and on `workflow_dispatch`:
   `actions: read`, runs `cargo xtask ci-budget`, with `GH_TOKEN: ${{
   github.token }}`, a timeout, pinned actions and
   `persist-credentials: false`, so `check-pins`, `check-workflows` and
   zizmor pass. Run it once by `workflow_dispatch` on the PR's branch,
   and put what it printed in the completion notes.
9. **The ADR** (`write-adr`): CI's own budget. A timeout on every job,
   twice its longest; the runs' ceilings and why (concurrent jobs, the
   wall time agents wait for, minutes free on a public repository). It
   names ADR-0130 as a rule it sits beside, and amends nothing. It names
   ADR-0207 (3923's: caches saved from the default branch only) beside
   ADR-0130, and 3965's ADR for the cache's budget if it exists.
10. **The docs** (`document`): a row in `docs/README.md` for
    `tools/ci-budget.ron`, beside `tools/flaky.ron`'s; a line for
    `cargo xtask check-workflows` in the `run-gates` skill's list beside
    `check-pins`; run `pwsh -File scripts/sync-agent-skills.ps1 -Check`.

## Acceptance criteria

- [ ] `cargo xtask check-workflows` passes on the repository and is a
      gate of `cargo xtask gates`.
- [ ] The timeout rule has fixtures it refuses: a job with no timeout,
      one with `timeout-minutes: 200`; and it passes a job that calls a
      workflow with no timeout, and a `${{ inputs.<name> }}` timeout with
      a default of 30.
- [ ] Every job on a runner in the root's and the template's workflows
      has a timeout, at least twice its longest measured duration; the
      table is in the completion notes.
- [ ] ADR-0130's test passes unchanged.
- [ ] `cargo xtask ci-budget` fails a fixture of a week whose slowest run
      took 61 minutes and passes one whose slowest took 60; the same at
      the edge of each other ceiling (median 301 runner-minutes against
      300; 61 jobs against 60); and passes a week with no run, saying so.
- [ ] `ci-budget.yml` ran once by `workflow_dispatch`, its output in the
      notes; zizmor and `check-pins` pass it.
- [ ] The ADR, the docs map's row and the `run-gates` line are written.
- [ ] The book's chapter is updated (2802), or the completion notes have
      a `Book:` line saying why not (CI's own checks; no game reads them).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `workflows.rs`, the timeout rule's refusals and passes over
  small YAML fixtures in the test module, and a test that runs it over
  the repository's own workflows.
- Unit: `ci_budget.rs`, the ledger parses; the measures from a jobs-API
  JSON fixture (skipped jobs not counted, the median of an even count);
  each ceiling's edge.
- Integration: one `workflow_dispatch` run of `ci-budget.yml`
  (step 8).

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
