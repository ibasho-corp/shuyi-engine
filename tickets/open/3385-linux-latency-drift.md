---
id: "3385"
title: "The in-house sound's Linux latency rose from 12–19 ms to about 20 ms: the cause is found, and the old-new latency cell stops failing at its edge"
type: bug
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.2-sol
effort: high
status: in-progress
blocked_by: []
nick_input: none
completed:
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

**Either order with 3958:** if 3958 is done, remove the ledger entry it gave this cell (`tools/flaky.ron`) when the cell passes the calibration; if not, nothing to do (3958 gives the cell no entry once this ticket is done).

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

- [ ] The notes name the cause: a commit, or the runner change with its image versions, and what part of the latency it moved.
- [ ] A 20-run calibration where `linux-in-house old-new:latency_ms` passes in every run (its run in the notes).
- [ ] No limit raised without a `raises` entry holding two sightings and this ticket (`cargo xtask sound-parity budget --base origin/main` passes).
- [ ] The notes have a `Guard:` line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: if the cause is fixed in code, a test in that crate holding the
  latency it restores (an output's buffer or period, as 3999's test does).
- Integration: the 20-run calibration.

## Progress

- Step 1–2 (cause), from the sound gate's artifacts of main's and the PRs' CI runs, 2026-11-30 to 2026-12-18, no bisection run needed: every run before 3370's PR run (49155368669, 2026-12-13) has the in-house Linux latency spread 14–18 ms; every run on a main with 3370 (`558a68ee1`) has it in two clusters, 11–13 and 19–22.8 ms. Same runner image (ubuntu24 20261129.29.1), kernel, PulseAudio 16.1, device (F32, Fixed(882)) and output ahead (26.6 ms) on both sides. Scratch calibration 50244476122 (4 Linux-only runs of main plus `taken_ms`): latency less `taken_ms` is 9.30–9.57 ms in 107 of 108 samples (11.23 once); `taken_ms` alone moves, 0.05 to 13.0 ms, the output's period of 588 frames (13.3 ms). So 3370 moved the marker's moment within the period, not the output's path.
- Step 3 (keep): the probe says `taken_ms`, `capture.py` writes `path_ms`; probe clippy (native both ways, wasm32) and `capture_test.py` pass. Next: the 20-run calibration on this branch, then `budget.ron`'s limits, the ADR and the follow-up ticket.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.)*
