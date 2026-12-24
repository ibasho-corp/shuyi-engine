---
id: "4261"
title: "The sound gate's Linux and browser recordings start with the others, and a small job judges all four"
type: infra
milestone: "Engine: in-house platform"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-23
---

# 4261 — The sound gate's recordings run side by side

## Context

From the audit of 2026-12-22, where three auditors found it. This is a part
of 4222 (*Parallel and sharded legs*) made a ticket of its own. 4222 waits
for an ADR (the speed checks stay on
pull requests, `D-2026-12-22.1`). This part needs
neither, weakens no check, and stays in the shape 4222 aims at.

In `.github/workflows/sound-parity.yml` the job `sound-parity` has `needs:
[sound-parity-windows, sound-parity-macos]` (line 39). It first uses what
they recorded at line 132. Before that it sets up, runs tests, builds two
probes and records two platforms of its own, all while nothing depends on
the other jobs.

**Measured**, in CI run 51211440969 (2026-12-22, one run, after 3079 took
quad-snd out):

| Job | From minute | To minute |
| --- | --- | --- |
| `sound-parity-windows` | 0.4 | 21.5 |
| `sound-parity-macos` | 0.4 | 15.3 |
| `sound-parity` (records Linux and the browser, judges) | 21.6 | 53.9 |
| the last other job of the run | | 27.9 |

So the sound chain alone made the run 54 minutes. The long steps of
`sound-parity` were the web recording 11.2, the native one 7.4, both probes
2.9, the gate's own tests 2.4, the corpus 1.9 and the gate 1.6.

**Estimated after.** Split in two, the Linux recorders take 14 to 18
minutes each, so Windows' 21 sets the pace, and the judge adds 5 to 7
(checkout, Rust, `vorbis-tools`, a build of xtask, the corpus with its
oracle, the gate). That is about 28 minutes in place of 54, 1.9 times
shorter. It is earned only on pull requests that run the gate: 31 of the
merged #1037 to #1109 did. It costs two more runners' setups.

## Nick input

None.

## Scope

**In:**
- **Four recorders and a judge.** `sound-parity-linux` and
  `sound-parity-browser` have no `needs`. The judge keeps the name
  `sound-parity`, needs all four, downloads their artifacts, makes the
  corpus with `--oracle`, and runs the gate, `port-ready`, the summary and
  the upload.
- **Each recorder measures its own noisy timings again**, with the loop
  Windows and macOS have (`cargo xtask sound-parity perf <platform>`, then
  `capture.py … --perf-only`, at most twice, and never after a failed
  cell). The judge's three-attempt loop goes, and `retry.py` and
  `retry_test.py` with it.
- **A failed cell re-runs its recorder.** `tools/flaky.ron`'s `matrices`
  entry gains `linux` and `browser` in `recorded`, and the summary's `for
  system in windows macos` loop names all four.
- **Every other step keeps a home.** `sound-parity-linux` takes the sound
  core's tests, the null output's, the ring's, `capture_test.py`, the
  probe's lints and `What the native probe loads`.
- The two recorders stay on `ubuntu-24.04`: the speed limits were measured
  on that image.
- The three Linux jobs share one rust-cache key (`shared-key:`), so
  `main`'s caches gain none.
- **Either order with 3507:** if 3507 is done, its Firefox recording moves
  to `sound-parity-browser` with the web one, and its folder joins that
  job's artifact; if not, nothing to do (3507 puts its step there).

**Out (do not do):**
- When the sound jobs run: 3908.
- The gate's shape, its scenarios, its limits, and the 10-minute target:
  4222, which starts from these jobs.
- The macOS recorder's lost frames, and scenarios played late: 4258.
- Any change to `capture.py`'s recordings or to `budget.ron`.

**Either order with 4271:** if 4271 is done, the step *The gates' own
tests* is gone from the workflow; if not, it goes to `sound-parity-linux`
as it is, and 4271 deletes it there.

**Estimated size:** about 420 lines (workflow 220, tests 100, docs 100).

## Implementation steps

1. From one run of the jobs as they are, note each job's start and end and
   each long step (`gh api repos/<repo>/actions/runs/<id>/jobs`): the
   baseline.
2. The two recorders. Each builds only its probe (`NATIVE_BUILD` or
   `WEB_BUILD`), makes the corpus without the oracle, records, measures
   again, and uploads its folder (`target/sound-parity/linux-in-house/`,
   `…/browser-in-house/`) under a name ending in `inputs.suffix`, as
   `calibrate.yml` calls this workflow N times in one run.
3. The judge. It must refuse a recording of another commit, as now:
   `REVISION` is the checkout's own in each job, and `stale` in
   `sound_parity.rs` compares it.
4. `tools/flaky.ron`, its header's words, and the summary.
5. `every_recording_comes_back_to_the_folder_it_was_made_in`
   (`crates/xtask/src/sound_parity/tests.rs:1878`) expects two downloads:
   four now. Add a test that no recorder has a `needs`.
6. Lower `sound-parity` in `tools/ci-jobs.ron` to what the PR's run
   measured (`cargo xtask ci-jobs --measure`'s rule).
7. The docs: the workflow's header, `ci.yml`'s comment on the job (about
   line 1023), and `tools/sound-parity/README.md` (the table's `retry.py`
   row, the jobs' names, *To record anew*, the paragraph on noisy timings).

## Acceptance criteria

- [x] On the PR's own run, the four recorders start together, and only `sound-parity` waits. The notes give the longest `needs` chain before and after, queue time left out.
- [x] That chain is under 35 minutes, or the notes say which step held it.
- [x] `matrix.json` holds the same cells as before the change: every platform and check, each as mandatory as it was.
- [x] **What keeps it:** a test fails when a recorder of `sound-parity.yml` gets a `needs`.
- [x] A fixture of one failed `linux-in-house` cell, listed in the ledger, makes `flaky rerun` answer with `sound-parity-linux`'s id.
- [x] `check-workflows` passes, its one-macOS-runner rule included.
- [x] `calibrate.yml` still runs the gate: one dispatch with `count=1` on the branch, linked in the notes.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the artifacts' folders, the recorders without `needs`, and the
  ledger's recorder for each of the four platforms.
- Integration: the PR's own run, which starts the matrix as it changes the
  gate.

## Completion notes

`sound-parity.yml` has four recorders with no `needs` (`sound-parity-linux`,
`-browser`, `-windows`, `-macos`) and a judge, `sound-parity`, that needs all
four. Each recorder measures its own noisy timings again; `retry.py` and its
test are gone. A failed cell of any platform names its recorder in the summary,
and one that `tools/flaky.ron` lists re-runs it.

**The chain, queue time left out** (jobs API, one run each):

| Run | Longest recorder | The judge | The chain |
| --- | --- | --- | --- |
| 51211440969, before | Windows 21.1 min | 32.4 min | 53.5 min |
| [51261992757](https://github.com/ibasho-corp/shuyi-engine/actions/runs/51261992757), `calibrate.yml` with `count=1` on this branch | Linux 18.7 min | 3.6 min | 22.3 min |
| [51453031923](https://github.com/ibasho-corp/shuyi-engine/actions/runs/51453031923), the pull request's own (#1132) | Windows 20.4 min | 3.8 min | 24.1 min |

In the pull request's run Linux took 16.3 minutes, macOS 15.7 and the browser
15.5, and the four started within a second of each other; in the calibration
Windows took 18.1, the browser 16.1 and macOS 15.5. The sound chain was no longer
the run's last: `coverage` ended seven minutes after it.

**The cells.** The `matrix.json` of all three runs holds the same 326 cells, by
platform and check, each as mandatory as it was, and every mandatory one passed.

Deviations:

- The recorders don't install `vorbis-tools`: only the judge decodes, so a
  recording's `meta.json` on Linux names no `oggdec` version (nothing reads it).
- The judge runs no `setup-linux.sh`: xtask links no system library.
- `sound-parity` in `tools/ci-jobs.ron` is 1,221 seconds, the longest leg of
  the pull request's run alone, not a median of twenty.

What changes for a flake: listed cells of Linux and the browser failing
together used to re-run the one job that recorded both. They have two recorders
now, and one call re-runs one job, so such a run gets no re-run by itself, as
with Windows and macOS before.

Guard: `no_recorder_waits_for_another_job` fails when a job that runs `capture.py` gets a `needs`, or the judge waits for fewer than all of them
Coordinated: told 3390, 3857, 4322 and 4514 before the first edit; 4514 answered no overlap, 4247 shares only `ci.yml`, in other lines, and 4808 was told what changes in the sound gate's files
Book: none, CI's own jobs changed and nothing a game sees
Skills: none, no schema, template, format or problem code changed
Follow-ups: none
