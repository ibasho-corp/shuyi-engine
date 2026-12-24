---
id: "4258"
title: "A sound scenario whose steps the runner played late is recorded again, never judged"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4258 — A sound scenario whose steps the runner played late is recorded again, never judged

## Context

`main`'s CI run 51135316422 (attempt 1, on 3079's merge 6c2432f56) failed
the sound gate's `macos-in-house` cells `scenario:future_pause` and
`repeat:future_pause`. The scenario (`tools/sound-parity/scenarios.ron`)
asks for a pause at 1,100 ms. The probe's own thread woke about 0.1 s
late, so it asked late, and the player then did what it was asked. The
gate judges the sound against the scenario's written times, so a stopped
thread reads as a wrong sound.

**The evidence**, from the artifact `sound-parity-macos` 17581690301
(attempt 1), in milliseconds from the first step:

| | Pause asked (due 1,100) | Tone heard | Heard after the resume | Tone in all |
| --- | --- | --- | --- | --- |
| run-0 (failed) | 1,232 | 499 to 1,219 | 1,788 to 2,068 | 1,000 |
| run-1 (same job) | 1,128 | 511 to 1,115 | 1,800 to 2,196 | 1,000 |
| 10 other jobs, 20 recordings | 1,100 to 1,130 | to 1,068 to 1,115 | to 2,161 to 2,219 | 1,000 |

- The whole tone was heard in the failed run too, 720 ms before the pause
  and 280 after. It ended early only because the pause came late, which is
  both failed checks.
- The output never stopped: its longest gap between callbacks was
  14.46 ms, with no xrun, no silent callback and no stall. Only the
  probe's thread was late.
- Over 93 macOS jobs (4,439 recordings with two steps or more), the latest
  step was over 60 ms late in 4 recordings, and over 80 ms in this one
  alone. Over about 32 jobs each, Linux's and Windows' were at most 6 ms
  late, and the browser's 19 ms.
- **Not proven:** that the time went in the probe's sleep (`tick`, 4 ms a
  pass) and not in the player's call just before it. The probe logs
  neither, so this ticket makes it say both.

**The last times.** The gate has met this class before: a recording that
the machine spoiled, judged as the player's sound.

- 2047: the recorder lost frames.
- 2048 and 3360: the output's device ran late (`refuse_xruns`).
- 3363 and 4045: macOS stopped the recorder or the playing process.

Each fix reads the recording or the output. None looks at whether the
probe sent its steps on time, so this path went round them all.

## Nick input

None.

## Scope

**In:**

- **The probe says how late each step was.** In `play_scenario`
  (`crates/app/examples/sound_probe.rs`), each `step` line gains two
  numbers, on the clock the loop already reads:
  - `late_ms`: the pass's `elapsed_ms` less the step's `at`;
  - `own_ms`: how long the pass before spent in the player's and the
    backend's own calls (`play`, `set_rate`, `music_playing`, and what
    `say_state` asks the backend), 0 for the first pass. A step is late by
    at most the pass before it, so this is the part of the lateness the
    player could have caused.
- **`capture.py` refuses a late step.** Beside `refuse_xruns`, a
  `refuse_late_steps(lines)` raises `LostFrames` when a step's `late_ms`
  less its `own_ms` is over `STEP_LATE_MS`, 50: half of `budget.ron`'s
  `timing_ms`, and above every step seen on Linux and Windows. Its message
  names the step's `at` and both numbers. `Native.play_once` and
  `Metered.play_once` call it where they call `refuse_xruns`, for
  scenarios only, so `whole` records the scenario again under the
  platform's own patience (three tries, or macOS's ledger).
- **What the player caused is judged.** A step late because the player's
  own call took long is not refused: the recording goes to the gate as it
  is.
- **The guard can't lapse.** A native scenario with a `step` line that has
  no `late_ms` or `own_ms` stops the capture with an error, never passes
  as on time.
- `tools/sound-parity/README.md` says so where it says what the output's
  `xruns` do, and its row for `capture_test.py` names the new refusal.

**Out (do not do):**

- Any limit of `budget.ron` (`timing_ms` stays 100), and making any cell
  optional.
- The player and the output (`crates/sound`, `crates/sound-out`,
  `crates/app/src/audio/`): nothing here shows them at fault.
- The timed workload (`perf`): its markers are already read against their
  own steps (4227).
- The browser: its steps were at most 19 ms late, and `Browser.play` isn't
  changed.
- The gate's shape, its scenarios and how long it takes: 4222.

**From 4222 (done):** natively only `silence`, `onset`, `wav_44k` and `crossfade` are
recorded, all through the same `play_once` of each player, `--again` included, so the two
calls this ticket names cover every path.

## Implementation steps

1. Write the tests of *Tests required* in
   `tools/sound-parity/capture_test.py`, beside those of `xruns`, and see
   them fail.
2. Add `late_ms` and `own_ms` to the probe's `step` line. Check that
   nothing that reads `step` lines refuses a new field (`read_probe` in
   `capture.py`, and `crates/xtask/src/sound_parity/`).
3. Add `STEP_LATE_MS` and `refuse_late_steps`, and call it in both
   `play_once`.
4. Write the README's lines.
5. Run the sound gate on the pull request, and write in the completion
   notes the largest `late_ms` and `own_ms` of each native platform, and
   any scenario that was recorded again for it.

## Acceptance criteria

- [ ] A native scenario with a step past the limit is recorded again, and
      one late in every try fails the step, naming the scenario's step.
- [ ] A step made late by the player's own call is judged, never recorded
      again.
- [ ] A native `step` line without the two numbers is an error.
- [ ] No limit of `budget.ron` changed, and no cell became optional.
- [ ] The completion notes have a `Guard:` line naming the tests in
      `capture_test.py`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`capture_test.py`), on `Native` and `Metered`:
  - the failed run's pause (asked at 1,232 for 1,100, `own_ms` 0) is
    refused and recorded again; the good run's (1,128) is taken;
  - the same 132 ms late with `own_ms` 130 is taken;
  - exactly 50 ms is taken, and just over it is refused;
  - late in every try fails with the step's name;
  - a `step` line without the numbers is an error;
  - a `perf` order with a late step isn't refused.
- Integration: CI's `sound-parity` job on the pull request.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
