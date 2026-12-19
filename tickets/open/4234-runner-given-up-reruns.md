---
id: "4234"
title: "A CI job that gives up its own runner is re-run on a fresh one without a ledger entry"
type: infra
milestone: "Engine: in-house platform"
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4234 — A CI job that gives up its own runner is re-run on a fresh one without a ledger entry

## Context

4228 (done) made the sound gate's macOS recording job give up a runner
that keeps losing frames: `capture.py`'s `outlasted` fails the job at
once, saying `this runner keeps losing frames`, on the job's second play
to lose all its quick tries, its 75th lossy recording, or a play whose
window runs out (`tools/sound-parity/capture.py`, `RunnerLosesFrames`).
Such a runner is the machine's fault, not the change's, and a fresh
runner records the job again: 39 of the 40 calibration jobs 4228 read
(50160650942 and 50227763334) never came near the limits.

What re-runs it today is `tools/flaky.ron`'s entry
`Log(job: "sound-parity / sound-parity-macos", text: "this runner keeps
losing frames")`, under this ticket. The ledger is for flakes a ticket
will fix (its header: "fixing a flake removes its entry"), and this one
has no fix in this repository: a macOS runner's virtual machine stops
when it stops. A second macOS job in the same run can't take its place:
ADR-0239 allows one macOS runner a pull request, and `check-workflows`'
rule 6 counts them. A re-run of the job doesn't count.

So `cargo xtask flaky rerun` should know a failure that the job itself
declared a bad runner, as it knows a lost runner's step, without an
entry that never goes.

## Nick input

None.

## Scope

**In:**
- A line a job prints to give its runner up, one form for every job:
  `::error title=runner given up::<why>` (a GitHub annotation, so the
  run's summary shows it too). `RunnerLosesFrames`' message in
  `capture.py` is printed in that form.
- `flaky rerun` (`crates/xtask/src/flaky.rs`, `rerun` and `judge`)
  explains a failed job whose log holds that line, and names no failed
  test, as a listed cell does: re-run once on attempt 1, with a warning
  that names the job and the line, never on a later attempt.
- `flaky sightings` counts these failures as their own kind, so the
  weekly issue shows how often runners are given up.
- The ledger's entry under this ticket goes.

**Out (do not do):**
- Any change to when `capture.py` gives a runner up (4228's limits).
- A second macOS job in the run (ADR-0239).

**Estimated size:** about 200 lines (code 80, tests 90, docs 30).

## Implementation steps

1. In `crates/xtask/src/flaky.rs`, read the `runner given up` line from
   a failed job's log lines (as `Log` cells are read), and treat the job
   as explained in `judge`.
2. Print `RunnerLosesFrames`' message as that annotation in
   `tools/sound-parity/capture.py`, and update `capture_test.py`'s
   checks of the message.
3. Remove the `Log` entry for `this runner keeps losing frames` from
   `tools/flaky.ron`.
4. Say it in `tools/flaky.ron`'s header and in the `run-gates` skill's
   *When CI fails but local passes*.

## Acceptance criteria

- [ ] `flaky rerun` re-runs, on attempt 1 only, a run whose every failed
      job failed with the line, with no entry in the ledger; a unit test
      over a fixture of such a job's log says so.
- [ ] A failed test beside the line is still a real failure (no re-run).
- [ ] `tools/flaky.ron` holds no entry for 4234.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `crates/xtask/src/flaky/tests.rs`, a job given up, alone and
  beside a failed test, on attempts 1 and 2.
- Unit (Python): `tools/sound-parity/capture_test.py`, the annotation's
  form.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
