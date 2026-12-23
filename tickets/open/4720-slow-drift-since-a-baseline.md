---
id: "4720"
title: "A weekly job fails when frames or a game's rebuild have grown past a margin since the last release"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4720 — Slow drift is seen

## Context

From the audit of 2026-12-22. Every speed measure here is held to a ceiling,
and none is compared with where it was a month ago:

- `bench` holds a frame's instructions to a target's budget, and keeps its
  report 7 days;
- `compile-times` holds a new game's rebuild to a ratio in
  `tools/compile-budget.ron`.

(A web package's size is 3396's: a cap close to today's size, checked on
every pull request, so it can't drift unseen.)

So a number can grow for weeks under its ceiling. It has. By
`compile-budget.ron`'s own comment, a game's rebuild went from 1.07–1.17
times the reference build (2026-11-15) to about 1.33 (2026-12-17) under a
budget of 1.40, before 4221 found why and brought it to about 0.2.

3319 will compare a pull request's frames with `main`'s and fail a rise of
over 1 %. It leaves this out by name: "Drift: many rises each under the
margin … comparing with a release's numbers is another ticket's." Ten rises
of 0.9 % make 9.4 %, and none of them fails that gate.

This makes nothing faster. It tells us within a week that something got
slower.

## Nick input

None.

## Scope

**In:**
- **`tools/speed-baseline.ron`:** the commit and day it was measured at, and
  - for each run of Hello, Grid's bench (`scenario`, `on`, `one_bit`), its
    `most` and `mean` instructions;
  - the rebuild ratio on Linux and on Windows, the median of three runs;
  - a margin for each kind: 5 % for instructions, 15 % for the ratio. One run's ratio is noisy (20 calibration runs on one commit gave
    0.172 to 0.239 on Linux), so the weekly job takes the median of three
    runs too. The rise from about 1.1 to 1.33 was 21 %.
- **`cargo xtask speed-drift --bench <bench-report.json> --times
  <times.json>…`** prints a table (the measure, the baseline, now, the
  change), and exits 1 naming each one past its margin. A scenario only one
  side has is listed and never fails. `--write` makes the file from the
  measures given, keeping its margins and comments.
- **`.github/workflows/speed-drift.yml`**, weekly and by hand, on `main`:
  Hello, Grid's web export and bench, `compile-times.yml` called three times
  (a suffix each, as `calibrate.yml` calls it), then the command, its table
  in the step summary. A failing run is red and changes nothing else.
- **`docs/releasing.md`:** each release writes the baseline again, from that
  week's run or one started by hand. Until the first release, the baseline
  is the one this ticket's PR measures.
- A drift that is meant (a new default feature) is accepted by writing the
  baseline again in a PR, with a comment saying why, as the budgets' rows
  do.
- The docs map's row for the file.

**Out (do not do):**
- A data branch, a history or a chart. One baseline answers the question.
- Failing a pull request: 3319 compares frames with `main`, and the budgets
  hold the rest.
- The size of the web program: 3396 caps it on every pull request.
- CI's own minutes: 3508 holds them to a weekly budget.
- A clean build's critical path: 4210. Its ratio can join the file later.
- Agents' minutes and tokens: too few runs are recorded to compare.
- Noticing a red scheduled run: 3968's daily check.

## Implementation steps

1. **Measure first.** Read the `bench-report` artifacts of the last five
   runs on `main`, and compare each scenario between runs at commits that
   changed no crate. If two runners differ by more than 1 % on one commit,
   raise the margin to four times the difference and say so.
2. `crates/xtask/src/speed_drift.rs`, with its entry in `main.rs` and
   `usage.txt`. Read the bench report's fields as
   `crates/cli/src/bench/report.rs` writes them, with a small type of its
   own that ignores the rest, and the times as `compile_times.rs`' `json`
   writes them.
3. The workflow: pinned actions, a timeout, `contents: read`.
4. Run it by hand on the PR's branch three times. If the medians of the
   ratio differ by more than 10 % between those runs, raise its margin to
   one and a half times the difference. Then write the baseline with
   `--write`.
5. `docs/releasing.md`, the docs map.

## Acceptance criteria

- [ ] A fixture at 4.9 % over passes, one at 5.1 % fails and is named (a
      test for each kind, at its own margin).
- [ ] A fall is shown and never fails. A new and a gone scenario are listed
      (tests).
- [ ] `--write` then a run on the same measures shows no change, and keeps
      the file's comments and margins (a test).
- [ ] The workflow ran three times by hand on the PR's branch, and the notes
      give the spread of each measure between the runs.
- [ ] With a baseline ratio of 1.10 and 1.33 now (the drift of 2026-11-15 to
      2026-12-17), the command fails and names it (a test). If step 4 raised
      the margin past 21 %, the notes say that this drift would be missed.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the comparison, `--write`, a bench report with a run without
  instructions, and a times file of each system.
- `check-workflows`, `check-pins` and zizmor pass on the workflow.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
