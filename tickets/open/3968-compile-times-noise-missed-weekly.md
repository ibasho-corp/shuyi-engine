---
id: "3968"
title: "`compile-times` fails only past its own noise, and a weekly job that missed its week is noticed"
type: bug
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3968 — `compile-times` fails only past its own noise, and a weekly job that missed its week is noticed

## Context

The retro of PRs #838–#941 (2026-12-14) found two of CI's own checks
wrong in opposite ways: one fails when nothing changed, and nobody
hears when the weekly ones don't run. Each fact was checked again on
2026-12-14.

**`compile-times` failed four times on noise and drift.** It holds a new
`grid` game's rebuild after a one-line change, as the median over three
pairs of its time over a reference build's timed just before it, to
`tools/compile-budget.ron`'s `rebuild_over_reference` (linux 1.40,
windows 1.48; `crates/xtask/src/compile_times.rs:184` and `:301`,
ADR-0120). The failures, from each job's log:

| Run (attempt 1) | Leg, CPU | Rebuilds, s | References, s | Ratio | Budget |
| --- | --- | --- | --- | --- | --- |
| `main` 49156628795 | windows, EPYC 7763 | 6.58, 5.19, 3.69 | 3.20, 3.48, 4.10 | 1.491 | 1.480 |
| 49086979282 | windows, Xeon 8573C | 2.67, 3.36, 3.23 | 2.00, 2.00, 2.15 | 1.502 | 1.480 |
| 48916695438 | windows, EPYC 7763 | 3.52, 4.37, 5.23 | 2.41, 2.58, 3.27 | 1.599 | 1.480 |
| 49198236046 | linux, EPYC 9V45 | 1.21, 1.24, 1.28 | 0.89, 0.88, 0.88 | 1.409 | 1.400 |

Each passed on a plain re-run of the same commit. Two things made them:

- **Noise inside one measure.** In 49156628795 the three pairs' ratios
  were 2.06, 1.49 and 0.90 (6.58 / 3.20, 5.19 / 3.48, 3.69 / 4.10): a
  rebuild that took 1.8 times another of the same run. The passing runs
  read are tight: e.g. 1.99, 1.96, 1.85 over 1.42, 1.49, 1.40.
- **Drift that ate the margin.** The budget is the highest ratio of 20
  calibration runs plus 20% (ADR-0120 §3): run 43775373036 on
  `9ac070d6` (2026-11-15) measured 1.069–1.171 on Linux and 1.136–1.232
  on Windows. Of 42 passing `compile-times` jobs read from 2026-12-04 to
  12-14 (the retro's CI data, each job's log), Linux gave 1.214–1.362 and
  Windows 1.299–1.432. It had risen by 2026-12-04, before this window,
  and the in-house sound's 40 crates (229 dependencies, 2026-12-05) left
  it about where it was. Windows' typical 1.39 sits 6% under 1.48, and
  the Linux EPYC 9V45 reads 1.36 against 1.40, so one slow pair or one
  slower CPU fails it.

**It was fixed before, and the fix didn't hold.** 2070 (done, #446,
2026-11-15) found the Linux budget failing "on the runner's speed, not
the code" and replaced seconds with this ratio, calibrated once. Its fix
held the CPU's speed, not the noise within a measure, and nothing
checks that the calibration still holds: a rise of 15–20% went unseen
until it failed, and each failure was cleared by a re-run (3958's
Context lists them among the 20 PRs re-run by hand). This ticket fixes
the class: a measure that can't tell noise from a slowdown says so and
measures again, and a measure creeping up to its budget warns before it
fails.

**A second round would time a build with nothing to do.** Each reference
build is a clean one only because its folder, `reference/target-<n>`, is
new. Nothing deletes those folders: `write_reference` overwrites two files,
and `make_game` wipes only the `timed` and `blank` games. CI is safe today,
as it uses a new folder a run. But a round measured again in the same run
with the same names (step 3) would find the crate already built, and time a
few hundredths of a second: a ratio far over any budget. And when no
reference is over 0 s, `ratio()` is 0, which passes every budget
(`the_ratio_is_the_median_of_each_rebuild_over_its_reference` pins that 0).
A second local run by hand reads a wrong ratio the same way; no local gate
times anything (`--count-only`).

**The weekly jobs missed a week, and nothing said so.** GitHub Actions
ran nothing from 2026-12-05 12:22:32 to 12-11 04:50:45 (`gh api
"repos/ibasho-corp/shuyi-engine/actions/runs?created=2026-12-05T12:23:00Z..2026-12-11T04:00:00Z"`
gives `total_count` 0). The Monday 2026-12-07 runs of `security.yml`,
`sonar-triage.yml`, `scorecard.yml`, `codeql.yml`, `long-run.yml` and
`mutants.yml` never happened: each one's newest scheduled run (`gh api
repos/ibasho-corp/shuyi-engine/actions/workflows/<file>/runs?event=schedule`)
is of 2026-11-30, and that `mutants.yml` run (46475597099) was
cancelled, after the failures of 11-09, 11-16 and 11-23. A RustSec
advisory published that week would have shown nowhere until the next
Monday. `conflict-report.yml` has never run on its schedule. The daily
`dependabot-waiting.yml` keeps one issue while its list isn't empty
(ticket 2057), and `crew-watch.yml` does so for the pin: nothing does it
for the scheduled runs themselves.

**From 3958 (done):** `tools/flaky.ron` lists the two `compile-times`
legs naming this ticket: remove those entries in this PR (the ticket lint
fails them once this is done).

**Either order with 3415:** if 3415 is done, its edit ratios (`lib` and
`rules`, through `tools` and `test`) are budgeted ratios of a round too:
the spread rule of step 3 judges each of them, and the calibration of
step 6 gives each its spread and, as step 5 changes what they time, its
budget. If not, write the rule over every
budgeted ratio a round gives, so 3415's new ones get it with no change
of its own.

Amended 2026-12-22 (audit): every reference build starts in an empty
folder, a round with no usable pair is an error, the `check` rebuilds,
which no budget reads, stay at three, and the timed game builds with the
incremental cache before the calibration.

## Nick input

None.

## Scope

**In:**
- **The drift:** found and fixed by 4221 (done), which recalibrated
  `rebuild_over_reference`: nothing left to find here.
- **The measure knows its noise.** Five pairs a round instead of three;
  a round whose pairs' ratios spread past a calibrated bound is
  *inconclusive* and is measured again, at most twice; the gate fails
  only a conclusive ratio over the budget.
- **The measure is a real one.** Each reference build of a run, in every
  round, starts in an empty folder, and a round with no usable pair is an
  error, never a pass.
- **The timed game builds as a developer's does**, with the incremental
  cache; the reference build stays without it (step 5).
- **A warning before the budget.** A conclusive ratio within 5% of its
  budget is a `::warning::` naming the budget and the calibration, so a
  drift shows before it fails.
- **A new calibration** behind the numbers, as ADR-0120 §3 asks, written
  in `tools/compile-budget.ron`.
- **The scheduled runs watched.** `cargo xtask schedules` reads every
  workflow's `schedule:`, and finds each whose newest scheduled or
  dispatched run on the default branch is late or didn't succeed. A
  daily workflow dispatches a late one once and keeps one issue labelled
  `missed-run` listing them, closed when the list is empty.
- An amendment of ADR-0120 for the noise rule (`write-adr`'s way of
  changing an ADR).
- What changes for a game: nothing. `compile-times` and the workflows
  are the engine's own; no public API changes.

**Out (do not do):**
- The budgets of the dependency count (`dependencies`): unchanged.
- The weekly mutation run: 3553 deletes it with its `schedule:`, and
  `mutants.yml` is then not a scheduled workflow. Before that it is
  listed as not succeeding, which is true.
- Timeouts on the workflows' jobs: 3508. A red run of 3965's cache
  check is listed here like any other scheduled run; nothing to do for
  it.
- Retrying a failed conclusive measure: a slowdown fails as before.

**Estimated size:** about 1,050 lines (code 390, tests 450, workflows and
docs 210).

**Split:** past 900 lines, split off the watch on the scheduled runs
(steps 7 and 8) into a new ticket.

## Implementation steps

1. **From 4221 (done):** the drift was the template's binary compiling
   the engine's generic loop on every rebuild, with the in-house sound's
   larger link; 4221 moved the loop into the game's library and set
   `rebuild_over_reference` from a new calibration. Step 6 starts from
   those numbers.
2. **Five pairs, each over a clean reference.** `REBUILDS`
   (`compile_times.rs:44`) becomes 5 for the `build` rebuilds. The `check`
   rebuilds keep 3 in a constant of their own: they are reported, and no
   budget reads them. `run` removes the `reference/` folder before it
   writes it (a folder it can't remove is an error), and the target
   folders are numbered across the rounds, never used twice.
   `Times::ratio` gives `None` without a usable pair (none, or every
   reference at 0 s), and `check` makes that an error. Note the job's time
   before and after from the PR's runs.
3. **The spread rule.** `Times` gains `spread()`, the largest pair ratio
   over the smallest (1.0 with fewer than two pairs). `Budget` gains
   `pair_spread: {"linux": …, "windows": …}`. `check` answers a third
   verdict, *inconclusive*, when `spread()` is over the OS's
   `pair_spread`, whatever the ratio. `run`'s caller in `main.rs` (the
   `compile-times --budget` path, `compile_times`, `main.rs:1280-1351`)
   measures the rounds again on an inconclusive verdict, up to two more
   times, keeping the game and its clean build and timing only new pairs,
   each with a new reference folder (step 2); it judges the last measure. A
   third inconclusive measure passes with a `::warning::` naming each
   measure's ratio and spread ("the runner was too noisy to judge"), and
   the step summary's table says so; but when all three measures' ratios
   are over the budget, it fails as a slowdown, noisy or not. Every
   measure's pairs go in the JSON artifact (a `measures` array). The rule
   judges the budgeted ratios only: `rebuild_over_reference` today (and
   3415's, see the clause); the `check` rebuilds are timed and reported
   as now. `Verdict` gains the third outcome as a field or an enum, as
   its tests read best.
4. **The warning.** A conclusive ratio over 95% of its budget writes a
   warning naming the ratio, the budget and the calibration run in
   `compile-budget.ron`'s comment, into `Verdict::warnings`, which the
   job already prints.
5. **The timed game builds incrementally**, before the calibration, so
   its runs happen once. `Game::run` (`compile_times.rs:400-418`) sets
   `CARGO_TARGET_DIR` and removes only the three `RUSTFLAGS` variables
   (`:49-53`). In CI, `compile-times.yml` runs Swatinem/rust-cache
   (`:52`) before the timing step, and that exports
   `CARGO_INCREMENTAL=0` (the audit saw it in the log of run
   51199492650). The audit also says that cargo since 1.99 turns the
   cache off by itself when `CI` is set: check it, and if it holds,
   removing the variable is not enough. Set `CARGO_INCREMENTAL=1` for
   the timed game's builds and checks, and `0` for the reference build;
   `run` gives both to one `Runner`, so tell the two apart. Print the
   mode in the table and the JSON.
   `.claude/skills/run-gates/reference/build-folders.md:46` says the
   cache is on there "as a real game builds", which this makes true in
   CI. The `main.rs` ratio may hardly move, as since 4221 that rebuild is
   little more than the link; it matters most for edits to the library
   and the rules (the 3415 clause). About 40 lines (estimated).
6. **The calibration.** On the PR's branch, `gh workflow run
   calibrate.yml --ref <branch> -f job=compile-times -f count=20`, then
   again on the same commit. From the first: each OS's `pair_spread` is
   the largest spread among its 20 runs plus 20%; each OS's
   `rebuild_over_reference` is the highest conclusive ratio plus 20%
   (4221 set today's, 0.29 and 0.54, from its calibration run
   49984921496: a number that comes out higher goes up only with what
   made the rebuild slower named in the comment, ADR-0120 §3). The second run must pass every
   run with no inconclusive third measure. If it doesn't, set both
   numbers from the two runs together (40 runs, the same rule) and run a
   third calibration of 20, which must pass so; name all of them. Both run ids, the commit and
   the spreads go in the file's comment and the notes.
7. **The schedules.** `crates/xtask/src/schedules.rs`, run as `cargo xtask
   schedules [--repo <owner/name>] [--summary <file>] [--dispatch]`
   (`main.rs`, `usage.txt`). It reads each `*.yml` of
   `.github/workflows/` with `serde_norway`, and for each with
   `on.schedule`, its crons' period: `M * * * *` hourly, `M H * * *`
   daily, `M H * * D` weekly; another form fails, naming the file, so a
   new one is taught. A workflow with several crons takes the shortest
   period. `schedules.yml` lists itself like any other. Through one small function over `gh api` (tests
   take fixtures), it reads the newest run of the workflow on the
   default branch whose event is `schedule` or `workflow_dispatch`, and
   that ran as the schedule does (below). A workflow is listed when that
   run was created more than its limit ago (in all, the period and its
   grace: hourly 6 hours, daily 2 days, weekly 8 days), or
   there is none, or its conclusion is `failure`, `cancelled` or
   `timed_out`. Each line names the workflow, its newest run's date,
   link and conclusion. With `--dispatch`, it runs `gh workflow run
   <file> --ref <default branch>` for each late one that has
   `workflow_dispatch`, at most once a day for each (it reads the newest
   dispatched run's date first), and says so on the line; a late one
   without it (`codeql.yml`, `scorecard.yml` today) is listed only. It
   writes the list to `--summary` and exits 1 when it isn't empty.

   **A dispatch runs as the schedule does.** A dispatched run takes each
   input's `default`, and a scheduled run takes none: they differ for
   `sonar-triage.yml`, whose `dry_run` defaults to `true` while its
   schedule applies (`DRY_RUN` is empty, so `-Apply`). So `schedules.rs`
   holds a table of the inputs each dispatch passes (`-f dry_run=false`
   for `sonar-triage.yml`), and fails, naming the workflow and input, on
   a scheduled workflow's `workflow_dispatch` input the table doesn't
   list, so a new input is taught; an input whose default is what the
   schedule gets (`adr-index.yml`'s `redispatched` and `tries`,
   `crew-watch.yml`'s `crew_sha`) is listed as such. A dispatched run
   that didn't run as the schedule does (Nick's dry run of
   `sonar-triage.yml` from the Actions tab) must not count as the
   newest run: `sonar-triage.yml` gains a `run-name` that ends in
   ` (dry run)` on a dry run, and `schedules` skips a run whose
   `display_title` ends so.
8. **The workflow** `.github/workflows/schedules.yml`: daily (`cron: "23
   9 * * *"`, after the Monday ones' usual start) and
   `workflow_dispatch`, `permissions: {}` at the top, one job with
   `actions: write`, `contents: read`, `issues: write`, a
   `timeout-minutes`, pinned actions and `persist-credentials: false`.
   It runs `cargo xtask schedules --dispatch --summary <file>`; on exit 1
   it opens one issue labelled `missed-run` with the list (or edits the
   open one's body), on 0 it closes an open one with a comment, as
   `dependabot-waiting.yml` does. The issue's body says what a session
   does: a dispatched run that passes closes it the next day; one that
   fails gets a ticket (`write-ticket`). The label is made as
   `dependabot-waiting.yml` makes its own (`gh label create --force`).
   **Either order with 4707:** if 4707 is done, make the label and keep
   the issue through its `scripts/keep-issue.sh`; if not, write the
   steps here as above (4707 leaves the planned workflows to their own
   tickets).
   GitHub dispatches only a workflow on the default branch, so for the
   PR it also runs on `pull_request` on its own paths (the workflow and
   `crates/xtask/src/schedules.rs`) as a dry run: `cargo xtask
   schedules --summary <file>` with no `--dispatch` and no issue step,
   `actions: read` only, as `crew-watch.yml`'s `dry-run` job does. Put
   the PR run's list in the notes.
9. **The docs.** ADR-0120 amended (five pairs, the spread rule, the
   warning, the new calibration). `docs/README.md`'s row for
   `tools/compile-budget.ron` names `pair_spread`. The `run-gates` skill:
   *compile-times* says what *inconclusive* means and that a third one
   passes with a warning; *When CI fails but local passes* names the
   `missed-run` issue. Then `pwsh -File scripts/sync-agent-skills.ps1`.

## Acceptance criteria

- [ ] Step 1's table and finding are in the notes.
- [ ] Guard: `check` answers *inconclusive* for the pairs of run
      49156628795 (rebuilds 6.58, 5.19, 3.69; references 3.20, 3.48,
      4.10, a spread of 2.28) with any `pair_spread` under that, and fails tight pairs over
      the budget (a unit test each).
- [ ] Guard: with a faked `Runner`, over two runs in one games folder and a
      run measured three times, each reference build's target folder is
      absent when the build starts.
- [ ] Guard: `check` is an error for a measure with no reference, and for
      one whose references are all 0.0.
- [ ] Guard: with `CARGO_INCREMENTAL=0` and `CI` set in the parent, the
      timed game's command carries `CARGO_INCREMENTAL=1` and the
      reference's carries `0` (a unit test).
- [ ] Guard: `compile-times` fails when the timed game's
      `target/debug/incremental` is empty or absent after the first
      rebuild.
- [ ] Guard: a conclusive ratio at 96% of the budget warns, and one at
      94% doesn't.
- [ ] Two calibration runs of 20 on one commit: every run of the second
      passes with no inconclusive third measure (ids in the notes and in
      `compile-budget.ron`).
- [ ] Guard: `schedules` lists a fixture weekly workflow whose newest run
      is 8 days and 1 minute old, and not one 7 days and 23 hours old;
      lists one whose newest run was cancelled; fails a cron it can't
      read; dispatches a late one once a day at most.
- [ ] Guard: a late `sonar-triage.yml` is dispatched with
      `dry_run=false`, a dry run of it is not counted as its newest run,
      and a scheduled workflow with a dispatch input the table doesn't
      list fails `schedules`.
- [ ] Guard: a measure whose three ratios are all over the budget fails,
      however noisy.
- [ ] `schedules.yml`'s dry run ran on the PR, dispatching nothing and
      touching no issue (link and list in the notes); zizmor,
      `check-pins` and `check-workflows` pass it.
- [ ] The ADR amendment and the docs of step 9 are written.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`compile_times.rs`): `spread`; `check`'s three verdicts at each
  edge, and its error with no usable pair; the warning's edge; the
  re-measure loop with a runner that gives noisy pairs twice then tight
  ones, and one that stays noisy; the reference's folders; each build's
  `CARGO_INCREMENTAL`.
- Unit (`schedules.rs`): each cron form and a refused one; the grace at
  each period's edge; the conclusions listed; the once-a-day dispatch;
  the inputs a dispatch passes, an input the table lacks, and a dry
  run's `display_title` skipped.
- Integration: the two calibration runs; the PR's dry run of
  `schedules.yml`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
