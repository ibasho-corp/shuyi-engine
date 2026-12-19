---
id: "3385"
title: "The in-house sound's Linux latency rose from 12–19 ms to about 20 ms: the cause is found, and the old-new latency cell stops failing at its edge"
type: bug
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-18
---

# 3385 — The in-house sound's Linux latency drift

## Context

The sound gate's cell `linux-in-house old-new:latency_ms` compares the
in-house backend's latency on Linux with quad-snd's on the same runner.
Its limit, `old_new."linux-in-house".latency_ms.max_ratio: 0.64` in
`tools/sound-parity/budget.ron`, was set by 3032 (#534, `6e8855548`,
2026-11-29). It follows `old_new`'s rule: a quarter past the worst ratio
over 20 calibration runs. Then, the in-house latency was 12 to 19 ms
against quad-snd's 27 to 39 ms, a ratio of 0.420 to 0.509 (the comment
above the row).

The limit is a tripwire for a backend that got worse. It isn't a demand
to be 36 % better than quad-snd. The in-house side got worse, and the
tripwire now sits on the median:

- 3942's calibration 49484649929 (`2c119742`, 2026-12-15) measured the
  in-house Linux latency at **19.1 to 22.3 ms** (the comment above
  `own."linux-in-house"` in `budget.ron`).
- `main`'s CI run 50107236262 (2026-12-17, `74986a852`) failed the cell:
  "median ratio 0.642, spread 0.020, 9 pairs, new 20.52, old 32.88".
- 3958's table lists the same cell failing on 49174838642, on job 1 of 17
  in calibration 49726412012, and on jobs 1, 4, 6 and 10 of 20 in
  49859477896: ratios 0.640 to 0.654. Its fix ticket was "none" until
  this one.

quad-snd's side didn't move (27 to 39 ms then, 32.88 now), so the ratio
rose because the in-house latency rose. `own."linux-in-house".latency_ms`
(`max: 28`) still passes. Nobody has said why 12–19 ms became about 20.

**What changed between the two calibrations.** These are the commits from
`6e8855548` to `2c119742` that touch the in-house path or the capture
(`git log --oneline 6e8855548..2c119742 -- crates/sound-out
crates/app/src/audio tools/sound-parity/capture.py
crates/app/examples/sound_probe.rs`): 3350 (PulseAudio's
`PULSE_LATENCY_MSEC` and a stalled stream treated as lost, `1b3c600b2`),
3360 (macOS joins the gates and the capture changed, `a8a84501a`), 3366
(CPAL's Linux and macOS platform facts, `c55b1e61f`), 3369 (the first
sound after a quiet spell, `ea563f90e`), 3370 (the output opens without
holding the game's thread, `558a68ee1`), 3371, 3372, 2275 and 2068 (the
timing cells' noise, `6d60922f8`), and 3942's own reference workload
(`00f182797`). The runner's image may also have changed.

**The last time this class was fixed.** 3999 met the same thing on
Windows. Its latency ratio rose from 0.14–0.26 to 0.229–0.381, and its
cell failed. 3999 found the cause (the audio engine taking periods early),
fixed it with a 32 ms buffer (decision D-2026-12-16.7), and only then
raised Windows' limit from 0.35 to 0.48 with two sightings
(`budget.ron`'s `raises`, 3364). This ticket follows that order.
Raising the limit first would hide a drift nobody understands.

Why now: 3079 starts with a fresh complete matrix in which no mandatory
cell fails. At about one job in five, this cell fails that matrix by
itself. So 3079 is blocked on this ticket.

**From 3958 (done):** `tools/flaky.ron` lists this cell, `Matrix(platform: "linux-in-house", check: "old-new:latency_ms")`, naming this ticket: remove that entry when the cell passes the calibration (the ticket lint fails it once this ticket is done).

## Nick input

None.

## Open questions

- Q1 [fact] Can `calibrate.yml` run the Linux leg alone? | default: no, its `sound-parity` job runs the whole matrix | settled by doc: .github/workflows/calibrate.yml:79
- Q2 [technical] Is `own."linux-in-house".latency_ms` reset too when the old-new limit is? | default: only if the new calibration's numbers pass its rule | settled by agent: Scope, *Then one of two things*
- Q3 [technical] Are `budget.ron`'s comments added to or rewritten? | default: rewritten, keeping 3032's numbers as one clause | settled by agent: Scope, *The comment above each row*
- Q4 [technical] If neither end of the bisection reproduces 12–19 ms? | default: the runner changed; record its image versions and keep, resetting the limit by the rule | settled by agent: Implementation steps, step 2
- Q5 [fact] Is a bisection run needed, or did CI already record each commit's Linux in-house latency? | default: bisect | settled by doc: the `sound-parity` artifacts of main's and the PRs' CI runs, 2026-11-30 to 2026-12-18 (the notes' table): the move is at 3370's PR run 49155368669, so no bisection run was made
- Q6 [technical] Fix or keep, once the cause is 3370 moving where the probe's one marker lands in the output's period, and the output's path is unchanged? | default: keep, and reset the limits by the rule | settled by agent: keep 3370 (it took the output's open off the game's thread), reset the phase-bound cells by `old_new`'s rule, and hold the output's path in a cell of its own, `own."linux-in-house".path_ms`, which no play's moment moves (ADR in this PR)
- Q7 [technical] The same phase in every other platform's latency cells? | default: a ticket | settled by agent: a follow-up ticket, as Windows' and macOS's cells are **Out**

## Scope

**In:**
- **Find the cause.** Bisect the in-house Linux latency between
  `6e8855548` and `2c119742`. `calibrate.yml` has no Linux-only run: its
  `sound-parity` job runs the whole matrix
  (`gh workflow run calibrate.yml --ref <branch> -f job=sound-parity -f count=<n>`).
  So each bisection step is a scratch branch at the commit, run that way
  with a small count (3 to 5), and only the Linux in-house latency of its
  `matrix.json` is read. About ten commits take four steps. Find the commit or the runner change where the median moved
  from 12–19 ms to about 20. Say what the latency is made of before and
  after: the output's buffer and period, PulseAudio's latency, the
  stream's start, and how `capture.py` reads the onset (`latency_ms`,
  about line 1143).
- **Then one of two things, from what the cause is:**
  - a change that made the sound later and doesn't need to: undo or fix
    it, so the in-house Linux latency is back near 12–19 ms and the cell
    passes under 0.64 as it stands;
  - a change that is right, or the runner's own (for example, 3350
    keeping a PulseAudio buffer the sound needs): keep it, and reset the
    limit by `old_new`'s rule from a fresh 20-run calibration. That
    means a `raises` entry in `budget.ron` with `from: 0.64`, the new
    `to`, two sightings (the calibration's run and run 50107236262) and
    this ticket, and `version` raised. `own."linux-in-house".latency_ms`
    is reset by the same calibration only if its numbers moved past its
    rule.
- **The comment above each row changed** is rewritten, not added to.
  It says what the latency now is, why, and the calibration's run, as
  3999's comment does for Windows. It keeps 3032's numbers in one clause
  as history, so the comment never contradicts the limit.

**Out (do not do):**
- Windows' and macOS's latency cells: 3999 settled Windows, and macOS
  has no failing latency cell.
- Removing `old_new` or quad-snd: 3079.
- Lowering the latency below what it was at 3032 as a goal of its own.
  The aim is to know what moved it, and to have a cell that holds at its
  rule.
- Any other flake of 3958's table.

**Estimated size:** about 300 lines (code 60, tests 40, budget and docs
200), much more if the cause needs a fix in `crates/sound-out` or
`crates/app/src/audio`.

## Implementation steps

1. Re-read run 50107236262's Linux recordings (its `sound-parity`
   artifact) and the in-house latency samples of 3942's calibration
   49484649929. Confirm it's the in-house median that moved, not the
   pairs.
2. Run the Linux leg at `6e8855548` and at `2c119742` on the same
   runner image, and bisect the commits listed above until one moves the
   median. If neither end reproduces 12–19 ms, the runner changed:
   say so, with the image versions from the jobs' logs, and take the
   keep branch of the Scope.
3. Fix or keep, as Scope says. A fix lands with a test in the crate it
   changes, holding what made the latency rise.
4. Run a 20-run calibration (`calibrate.yml`) on the result. The cell
   passes in every run, or the limit is reset by the rule from that run.
5. Write the comments, `raises` if any, and the notes.

## Acceptance criteria

- [x] The notes name the cause: a commit, or the runner change with its image versions, and what part of the latency it moved.
- [x] A 20-run calibration where `linux-in-house old-new:latency_ms` passes in every run (its run in the notes).
- [x] No limit raised without a `raises` entry holding two sightings and this ticket (`cargo xtask sound-parity budget --base origin/main` passes).
- [x] The notes have a `Guard:` line.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: if the cause is fixed in code, a test in that crate holding the
  latency it restores (an output's buffer or period, as 3999's test does).
- Integration: the 20-run calibration.

## Completion notes

**The cause: ticket 3370 (#915, `558a68ee1`), and not the runner.** The sound gate's
artifacts from main's and the PRs' CI runs, 2026-11-30 to 2026-12-18, give each commit's
Linux in-house latency, so no bisection run was needed. Every run before 3370's PR run
49155368669 (2026-12-13) had it spread over 14 to 18 ms; every run on a main with 3370 has
it in two clusters, 11 to 13 ms and 19 to 23 ms. The runner image (ubuntu24
20261129.29.1), its kernel (7.0.0-1018-aws and 7.0.0-1020-azure, on both sides),
PulseAudio 16.1 and the device (F32, 2 channels at 44,100 Hz, `Fixed(882)`, at most 26.6
ms ahead) are the same on both sides.

**What part moved: the marker's wait for the callback, not the output's path.** A
scratch calibration (run 50244476122, four Linux-only runs of main) had the probe say how
long the marker's play waited for the callback that took it (`taken_ms`). Latency less
that wait was 9.30 to 9.57 ms in 107 of 108 runs (11.23 once); the wait alone moved, 0.05
to 13.0 ms, one period of the output's callbacks (588 frames, 13.3 ms). The probe plays
the marker a fixed 1.5 s after the play that opened the output, 4 ms ticks at a time, so
in a job every run lands at about one moment of the period. 3370 builds the stream on the
output's thread after the open answers (its first callback 5 to 9 ms after the open), so
that moment moved: the marker now waits nearly a whole period on most jobs (about 21 ms)
and none on some (about 11 ms), where before 3370 it waited about half one (14 to 18
ms). A game's plays fall anywhere in the period: on average 9.45 ms and half a period,
about 16 ms, as before 3370. The sound did not get later.

**Kept, with the path held apart** (Q6, ADR-0240). 3370 took the output's open off the
game's thread, which held a frame 0.6 to 3.3 s on a cold Windows device; a phase put back would be the gate's
luck. So:

- The in-house probe says `taken_ms` after its marker natively (`play_marker`,
  `InHouse::taken_ms_since`), and `capture.py` writes `path_ms`, the latency less it
  (`output_path`, tested in `capture_test.py`).
- `own."linux-in-house".path_ms` is `(max: 14, max_spread: 0.37)`, by ADR-0229's rule.
  The path has two values as the play falls: 9.4 ms, or 10.9 to 11.3 ms when the
  callback takes the play within 3 ms (all 91 such runs of 1,035 across the scratch
  run, the calibration and #1047's run 50282610879; none otherwise). Medians 9.41 to
  9.57 ms over the 20 jobs of calibration run 50252358943, 11.17 in #1047's run, where
  most plays were taken at once; spread at most 0.182. 14 is a quarter past 11.17.
- `old_new."linux-in-house".latency_ms.max_ratio` 0.64 → 0.81: 0.499 to 0.646 over the
  same 20 jobs, a quarter past the worst; its spread, at most 0.261, stays 0.29.
- `own."linux-in-house".latency_ms.max_spread` 0.29 → 1.02: at most 0.507, in job 1,
  whose runs fell on both sides of a callback (the cell was inconclusive in all three
  attempts there, and on #1043's run 50228348931), twice which by the rule. Its `max`
  of 28 holds (19.4 to 22.0 ms), so it stays.
- Each raise has its `raises` entry with two sightings and this ticket, and `version` is
  15. The comments above the rows say what the latency is now and why, keeping 3032's
  12 to 19 ms in one clause.

**The calibration** (run 50252358943, 20 runs of `6246779b9`, which has this PR's probe
and capture but ran under the old limits): `linux-in-house old-new:latency_ms` was
0.499 to 0.646, inside the new 0.81 in every run. Under the old 0.64 it failed jobs 13
(0.642) and 17 (0.646), and `own:latency_ms` was inconclusive in job 1 (spread 0.429).
`cargo xtask sound-parity gate`, run here with the new budget on jobs 1, 13 and 17's
artifacts, passes all four Linux latency cells, `own:path_ms` included. The calibration's
other failure, `macos perf:underruns` in job 3, is not this ticket's.

Deviations:

- No bisection run (step 2): CI's artifacts held each commit's latency (Q5). The
  experiment run instead (scratch branch `scratch-3385-new`, deleted after) ran
  the Linux job alone. A second at 3370's parent was not pushed: the pre-push hook calls
  `cargo xtask-process`, which that commit predates, and the hook is not gone around.
- No fix in `crates/sound-out` (step 3): what moved is the probe's phase, not the sound.
- CodeRabbit's review of #1047 found `taken_ms` counted from before the marker's play
  while the latency counts from the step's wall clock after it, so `path_ms` came out
  short by what `play` took. `taken_ms` now counts from the step's own moment, read on
  both clocks at once (negative if the callback took the play before `play`
  returned), so the path is the callback to the onset. The calibration above ran
  before that fix; #1047's run with it reads the same two values (9.43 ms at the
  least), so what `play` took is within the runs' own spread. Its other finding, that a timing retry truncates the first
  attempt's `old-new.jsonl`, was there before this ticket: 4229.
- 3079 was its last open blocker: its `status` is now `todo` (the ticket lint's rule for a
  ticket not parked whose blockers are done), and its *From 3385* line says what holds.
- Beside the limit, the ticket's keep branch gains a guard of its own, `path_ms`, and
  an ADR (ADR-0240), as a limit raised alone would tell the next drift from a phase
  move no better.

Guard: `own:path_ms` (`own."linux-in-house".path_ms` in `budget.ron`, judged by
`own_cells` on every sound-gate run) fails when the output's path itself grows, however
the marker's moment lands, and `capture_test.py`'s `OutputPath` holds how it is worked
out. The phase-bound class on every other platform and backend is 4227's.
Book: none, the change is the sound gate's probe, capture and budget, and an `InHouse`
method behind the `sound-probe` feature only the probe turns on; no game-facing chapter
names any of them.
Skills: none, no schema, template, format or problem code changed.
Behaviour: none a game sees: `taken_ms_since` is behind `sound-probe`, and the probe's
marker waits at most a period after its step for its callback.
No break. Nothing in the game changes: `gh search code --repo ibasho-corp/visions-of-shuyi
'sound-probe'` finds only its done ticket 1241, and `taken_ms_since` nothing.
Game: nothing to adopt, the game neither builds the probe nor reads the gate.
Coordinated: 3958 (#1044 added this cell's `tools/flaky.ron` entry naming 3385 and landed
first; this PR removes it and its comment line, keeping the Cut's two bounding comments,
as the cell holds at its rule over calibration run 50252358943); 3363 (lands first on
`tools/sound-parity/capture.py`; this ticket's one line there, `output_path`, is written
against its `read_probe` shape); 4202 (no overlap; its run 50228348931 is a sighting
here); 3359 (no answer, no overlap).
Follow-ups: 4227, 4229
