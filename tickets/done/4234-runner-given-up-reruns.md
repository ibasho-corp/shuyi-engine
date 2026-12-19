---
id: "4234"
title: "A CI job that gives up its own runner is re-run on a fresh one without a ledger entry"
type: infra
milestone: "Engine: in-house platform"
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-19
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

## Open questions

- Q1 [fact] Does a job's log keep an annotation's title, so `flaky rerun`
  can read `title=runner given up`? | default: yes | settled by doc: no;
  failed run of `pr-body.yml` on 2026-12-17 printed `::error
  title=pr-body::the PR's head moved…` and its log holds `##[error]the
  PR's head moved…`, the title dropped (as macOS job 155686569892's
  `::warning::` lines read `##[warning]…`)
- Q2 [technical] (needs Q1) How does the line carry the words the log
  keeps? | default: the message starts with the title too, `::error
  title=runner given up::runner given up: <why>`, read as
  `##[error]runner given up: ` (or as printed) at a line's start after its
  timestamp | settled by agent: the Scope's first bullet,
  `crates/xtask/src/flaky.rs`' `GIVEN_UP` and `given_up`

## Scope

**In:**
- A line a job prints to give its runner up, one form for every job:
  `::error title=runner given up::runner given up: <why>` (a GitHub
  annotation, so the run's summary shows it too; its message repeats the
  title, as the log keeps the message alone, Q1). `RunnerLosesFrames`' message in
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

- [x] `flaky rerun` re-runs, on attempt 1 only, a run whose every failed
      job failed with the line, with no entry in the ledger; a unit test
      over a fixture of such a job's log says so.
- [x] A failed test beside the line is still a real failure (no re-run).
- [x] `tools/flaky.ron` holds no entry for 4234.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `crates/xtask/src/flaky/tests.rs`, a job given up, alone and
  beside a failed test, on attempts 1 and 2.
- Unit (Python): `tools/sound-parity/capture_test.py`, the annotation's
  form.

## Completion notes

- `crates/xtask/src/flaky.rs`: `given_up` reads a failed job's
  `runner given up` line (`GIVEN_UP`), as the log keeps it
  (`##[error]runner given up: …`) or as printed, at a line's start after
  its timestamp and colours, so a script that only echoes the annotation
  isn't read. `judge` puts such a job, when it names no failed test, in
  its own list (`Judgement::given_up`); `rerun` re-runs a first attempt
  whose failed jobs are all listed or given up, its note naming each job
  and its line, and never a later one; `report` warns with each.
  `sightings` returns `Sightings`, the unlisted cells and, apart, the jobs
  given up with their runs; the summary lists them under *Runners given
  up*, and they never count toward the cells seen twice.
- `tools/sound-parity/capture.py`: `give_up(why)` prints the annotation,
  and `RunnerLosesFrames` exits with it.
- `tools/flaky.ron`: the 4234 entry is gone (the sound gate's markers,
  which `footprint.ron` cuts, stay), and its header says it.
- Tests: four in `crates/xtask/src/flaky/tests.rs` over a fixture of such
  a job's log (`crates/xtask/tests/fixtures/flaky/runner-given-up.log`,
  written from job 155686569892's warnings and the form Q1 read): the
  line read and not read, a job given up alone on attempts 1 and 2 and
  beside a listed flake, beside a failed test on both attempts, and in
  the sightings. One in `capture_test.py` holds the annotation's form.
- Deviation: the line's message repeats its title (Q1, Q2), as GitHub's
  log drops an annotation's title.
- Also updated: `.claude/skills/run-gates/reference/ci-fails.md`,
  `tools/sound-parity/README.md`, the comments of `flaky-rerun.yml` and
  `sound-parity.yml`, and 4222's handoff from 4228.

No break: `xtask` and the sound-parity tools are not published.

Book: none, no public API or book topic changed (CI tooling only).

Skills: none, no schema, template, format or problem code changed; the
`run-gates` skill (not the shipped pack) is updated.

Coordinated: 4235 (both edit `.github/workflows/sound-parity.yml`: 4234 only the comment above the macOS job's first recording step, 4235 its apt-get and pip lines; whichever merges second keeps both sides)

Follow-ups: none
