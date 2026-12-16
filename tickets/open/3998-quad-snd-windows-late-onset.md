---
id: "3998"
title: "quad-snd's Windows recordings start a sound up to 103 ms late against its marker, past the gate's 100 ms"
type: bug
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.2-sol
effort: high
status: in-progress
blocked_by: []
nick_input: none
completed:
---

# 3998 — quad-snd's Windows recordings start a sound up to 103 ms late

## Context

Found by ticket 3996 in calibration run 49484649929 (20 runs of commit
`2c119742`). Run 17's judge failed quad-snd's `windows scenario:wav_48k`: "no
sound starts within 100 ms of 500 ms (a wrong onset or duration); the sound
doesn't end within 100 ms of 1500 ms". In that run's `windows/run-1/wav_48k.pcm`
the 1 kHz tone starts 103 ms after where the marker places 500 ms, and ends as
late: the whole sound is late, none of it lost.

Measured over all 40 Windows quad-snd recordings of the 20 runs (artifacts
`sound-parity-run-1` to `-20`, first attempt), how late the second sound of a
scenario starts against the marker, in ms:

| Scenario | 0 | 10 | 83 | 93 | 103 |
| -------- | - | -- | -- | -- | --- |
| `wav_48k` | 28 | 6 | | 5 | 1 |
| `wav_22k` | 25 | 9 | 1 | 5 | |
| `ogg_48k` | 27 | 10 | | 3 | |
| `ogg_22k` | 25 | 12 | | 3 | |
| `onset` | 33 | 6 | | 1 | |

93 ms is 4,096 frames at 44,100 Hz: quad-snd 0.2.8 asks WASAPI for a buffer
of `BUFFER_FRAMES = 4096` (`src/wasapi_snd.rs`) and fills all its free room at
each event, so a sound waits behind what is queued. 10 ms is one pass of the
audio engine. The marker and the sound after it are each placed by that
queue: when the two waited differently, the second sound is late against the
marker by the difference, at worst a whole buffer and a pass, 103 ms, past the
`timing_ms` of 100 ms (`tools/sound-parity/budget.ron`). In about 1 sound in
13 it is 83 ms or more.

Ticket 3089 measured quad-snd's latency at about 85 ms. Ticket 3079, which
removes quad-snd, is parked. `tools/flaky.ron` lists the cell seen, naming
this ticket.

## Nick input

None.

## Open questions

- Q1 [fact] Is the late sound the marker played early (the buffer not yet
  full when the scenario starts) or the second sound played late (the
  buffer full)? | default: the marker early, the old probe starting its
  scenario before quad-snd's buffer has filled | settled by doc: run
  49484649929's 20 `sound-parity-windows-run-N` artifacts (first attempts,
  by id): the marker early. In all 19 late cases the marker was heard −11
  to +1 ms after its step's `wall`, and the second sound its usual 75 to
  92 ms after its own; in the 181 others every marker waited 70 to 99 ms.
  It came only in scenarios whose clock starts as the loads end
  (`settle` 0, about 1 in 10); `crossfade`, settled 1.5 s, had none in 40
  (completion notes)
- Q2 [technical] Where does the fix go: quad-snd's WASAPI start, filled
  with silence before `Start` as `IAudioClient::Start`'s page asks, or the
  old probe? | default: the probe | settled by agent: the probe, Scope
  below. A patch of quad-snd is the whole crate copied (about 2,400 lines)
  for a backend that is no game's default, and a fill before `Start` would
  not cover a marker sent as a stalled output catches up, which the
  recordings can't tell apart from a late start

## Scope

**In:**

- Find, from the 20 runs' recordings and the old probe's code
  (`crates/app/examples/sound_probe.rs`, its `play_scenario` on quad-snd), which of the two
  sounds waited differently and why (Q1), and fix it in the old probe or
  quad-snd's output, here: a local patch of quad-snd is allowed (`AGENTS.md`
  rule 12), a smaller buffer for quad-snd is a change of what games hear
  and is not. Settled (Q2): the old probe, natively on quad-snd, starts a
  scenario's clock no sooner than `OLD_SETTLE_MS` (500 ms) after its
  loads, the longer of that and the scenario's own `settle`.
- Every quad-snd Windows scenario whose expectations time a sound against
  the marker (`Rise`, `Fall`, `Tone`, `Silent` ranges) is the class.
- `tools/flaky.ron`'s entry naming this ticket goes with the fix.

**Out (do not do):**

- Raising `timing_ms` or any tolerance.
- The in-house backend (3996 fixed its own first-pass fade; 3999 owns its
  dry buffer).
- Removing quad-snd (3079, parked).

**Estimated size:** about 300 lines (code 100, tests 150, docs 50).

## Implementation steps

1. Download run 49484649929's `sound-parity-run-N` artifacts by id (not
   `gh run download`, which can return an earlier attempt's), and for each
   Windows quad-snd recording place the marker against the recording's
   `start` and the probe's step lines (`*.jsonl`), to answer Q1.
2. Fix it where it starts, so both sounds of a scenario wait the same.
3. A test that fails with the cause put back: a unit test of the probe's
   logic where it can be one, else the calibration below as the guard,
   named in the notes.
4. Dispatch a 20-run calibration (`calibrate.yml`) and name it: no quad-snd
   Windows sound late by more than 10 ms against its marker.

## Acceptance criteria

- [ ] Q1 is answered from the recordings, in the completion notes.
- [ ] A 20-run calibration with no `windows` scenario cell failing on a
      timing, and no second sound more than 10 ms late against its marker.
- [ ] `tools/flaky.ron` names no done ticket.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the probe's start, where it is logic.
- Integration: the 20-run calibration.

## Completion notes

## Progress

- Steps 1–3: Q1 answered from the recordings (the marker early); the probe settles 500 ms on quad-snd natively; `a_scenarios_clock_starts_once_quad_snds_output_is_steady` fails with the floor taken out. Next: gates, push, the 20-run calibration (step 4).
