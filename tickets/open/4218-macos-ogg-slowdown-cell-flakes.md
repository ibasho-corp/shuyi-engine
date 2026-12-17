---
id: "4218"
title: "The macOS Ogg decode's injected-slowdown cell is caught on every run"
type: bug
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4218 — The macOS Ogg decode's injected-slowdown cell is caught on every run

## Context

The sound gate's matrix has a cell per platform and metric that checks
an injected slowdown is seen: a run with a burn added must come out
slower than the limit allows (`tools/sound-parity/budget.ron`, the
`slows: true` metrics; `crates/xtask/src/sound_parity.rs`'s perf cells).
On macOS, quad-snd's `slowdown:decode_ogg_ms` failed twice without a
change to blame:

- calibration run 49663325364 (ticket 3996's, 20 runs of commit
  `79c86fea`), run 2: a first sighting, left as the ledger's rule says
  (3996's completion notes);
- run 49744629360 of PR #1011 (ticket 3963, which changes none of the
  gate's code): `with the injected slowdown: median ratio 1.440, spread
  0.379`.

A second sighting gets an entry in `tools/flaky.ron` and a ticket (the
run-gates skill, `reference/ci-fails.md`): this one, with the entry
`Matrix(platform: "macos", check: "slowdown:decode_ogg_ms")`, rate 1 in 20.

**From 4219 (done):** 4044 had listed the same cell, and the ledger
holds a cell once, so the two entries are one naming 4044, with this
ticket's runs in it. 4044's scope (every macOS `slowdown:` metric under
1.5) holds this ticket's, and its fix removes the entry.

**From 4044 (done):** the cause was the comparison's inputs, not the limit:
the slowed runs did their own Ogg decodes in 0.876 of the others' time, as
quad-snd's audio thread freed the WAV decodes' sounds in the spin before
them. quad-snd's perf decodes now wait for those frees on every side, the
ledger's entry is gone, and calibration run 49969014837 (20 runs) failed no
macOS `slowdown:` cell, the Ogg's least 1.717. The cell's detail names the
slowed runs' own work. What this ticket asks is done: it moves to `done/`
with those runs in its notes.

## Nick input

None.

## Scope

**In:**
- Read the macOS recordings of both runs (their `sound-parity`
  artifacts) and say why a ratio of 1.44 wasn't counted as caught: the
  spread, the pairs, or the limit the cell compares with.
- Make the cell catch the injected slowdown on every run of a
  20-run calibration (`calibrate.yml`): a larger burn on macOS, or the
  comparison the cell makes, whichever the recordings show is wrong.
  Never a lower bar for a real slowdown.
- Remove the `tools/flaky.ron` entry.

**Out (do not do):**
- The other platforms' cells, and the Windows flakes (3998, 3999, 4009).

## Implementation steps

1. Download both runs' artifacts; read the cell's inputs.
2. Fix what they show, in the cell or the burn.
3. A 20-run calibration on the fix; its run in the notes.
4. Remove the ledger entry.

## Acceptance criteria

- [ ] 20 calibration runs, the cell passing in each (the run in the notes).
- [ ] `tools/flaky.ron` has no entry naming 4218 (4219 merged it into 4044's).
- [ ] The completion notes have a `Guard:` line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the cell's judgement on the recorded numbers of both failures.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
