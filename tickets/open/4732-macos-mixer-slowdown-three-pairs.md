---
id: "4732"
title: "The sound gate's mixer-slowdown cell isn't failed by a runner that stalls in two of three pairs"
type: bug
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4732 — The mixer's slowdown cell on a stalled runner

## Context

On 0.1.1's release commit 5c45d4e45 (4727), CI's sound gate failed with
`macos-in-house mixer-slowdown: failed: with the slowdown: median ratio
1.389` ([run
52161035073](https://github.com/ibasho-corp/shuyi-engine/actions/runs/52161035073),
attempt 2, job 161310657533; the recording is job 161308069557's).

The cell proves that the measure sees a doubling: each process mixes ten
seconds of 32 voices (`render`), then again with a spin as long (`burn`), and
the median of `burn / render` must be 1.5 or more (`mixer_cells`,
`crates/xtask/src/sound_parity/speeds.rs`). The recording, in ms:

| pair | `render` | `burn` | ratio |
| --- | --- | --- | --- |
| 0 | 108.6 | 215.1 | 1.98 |
| 1 | 225.9 | 313.8 | 1.39 |
| 2 | 339.4 | 325.0 | 0.96 |

The three `render`s are the same work, so the runner was stalled in pairs 1
and 2 while the unslowed side ran. It wasn't the mixer: `crates/sound`,
`crates/sound-out`, the probe and `tools/sound-parity/` are the same at
`v0.1.0` and at that commit, `mixer-share` passed (0.0226 against 0.14), and
the other three platforms read 1.93 to 2.20.

24 other macOS recordings of 2026-12-24 to 27, those whose artifact was kept,
all passed, their medians 1.876 to 2.567. Until 4222 (ADR-0260) the cell had
nine pairs; it has had three since, so two stalled pairs decide it. This is
the first failure seen since.

**The class before it:** 4044 and 4218 (done) were the Ogg decode's
`slowdown:` cell on macOS, with another cause.

## Nick input

None.

## Scope

**In:**
- The cell tells a stalled runner from a measure that sees no doubling, from
  the samples it has: the `render`s of one recording are the same work, so
  how far they lie apart says it. More pairs, the least of each side, or an
  `inconclusive` that is recorded again as an `own` cell's is
  (`tools/sound-parity/README.md`, *Performance*): whichever the kept
  recordings support.
- The same question for `slowdown:cpu_ms`, which has three slowed runs.
- A measured rate: a 20-run calibration (`calibrate.yml`) on the fix.

**Out (do not do):**
- Lowering `min_slowdown`, or any limit that loosens.
- Going back to 4222's old running time.

## Implementation steps

1. Judge the recording above, and those of the kept artifacts, in a unit test.
2. The fix, in `mixer_cells` or `write_mixer` (`capture.py`).
3. The calibration.

## Acceptance criteria

- [ ] A test holds the recording above: it isn't `failed` as a mixer whose
      doubling goes unseen, and it isn't `passed` either.
- [ ] A test still fails a recording of steady samples with a ratio under 1.5.
- [ ] 20 calibration runs with no macOS `mixer-slowdown` failing (the run in the notes).
- [ ] The completion notes have a `Guard:` line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `mixer_cells` on the two recordings above.
- Integration: the calibration.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
