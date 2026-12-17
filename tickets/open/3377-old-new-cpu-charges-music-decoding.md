---
id: "3377"
title: "The old-new CPU cell charges both backends their music's decoding"
type: infra
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.2-sol
effort: high
status: in-progress
blocked_by: []
nick_input: none
completed:
---

# 3377 — The old-new CPU cell charges both backends their music's decoding

## Context

`old_new` compares the in-house sound backend with quad-snd on the same
platform and workload (ticket 3031, ADR-0067): `cpu_ms` is what the probe's
process ran for in the timed window of `crates/app/examples/sound_probe.rs`'s
`perf`, 3 s of four looped sounds and two music tracks, `music_a` and
`music_b`, both Ogg.

The two backends decode that music at different times:

- quad-snd decodes each track whole as it loads, on a `music-load` thread
  (`crates/app/src/audio/native_music.rs`), in the probe's 1.5 s settle,
  before the window;
- the in-house backend streams it: its `sound-feed` worker decodes each
  track into a ring as it plays (`crates/app/src/audio/in_house.rs`,
  `Worker`), inside the window.

So the window charges the in-house side 6 s of Ogg decoding that it charges
quad-snd none of. Ticket 3376 measured each thread's cycles on Windows
(`tools/sound-parity/capture.py`, `process_threads`; calibration run
49589962956, 45 old-new pairs): the in-house side's 111.4 M cycles were
`sound-feed` 47.1 (42 %), `cpal_wasapi_out` 40.5 (36 %, the mix), main 18.9
and the default-device watch 4.8; quad-snd's 41.8 were main 18.7 and its
own threads 23.3. The probe's decoder measure puts the new Ogg decoder at
17.6 ms per 10 s of audio against quad-snd's 22.9 on the same runner, so
most of `sound-feed` is decoding, and quad-snd would pay more for the same
seconds. 3376's target, a median ratio of at most 2.0 (macOS's worst), was
out of its reach with the decoders and the mixer out of its scope (its
completion notes).

## Nick input

None.

## Open questions

- Q1 [technical] How is quad-snd charged its decoding of the window's music?
  | default: the old probe's `perf` decodes `music_a` and `music_b` whole
  through quad-snd's own loader once more after the window, timed on its
  `music-load` thread as `cpu_ms` is (cycles on Windows through the
  capture's per-thread read, the thread's own time elsewhere), and the
  capture adds to the old side's `cpu_ms` the share of it for the seconds of
  each track the window played | settled by agent: the default, but the
  probe reads the `music-load` thread's own time itself on every native
  system, in the unit `cpu_ms` has there (Windows its cycles,
  `QueryThreadCycleTime` on itself; Linux its `schedstat`, as `cpu_ns`
  reads; macOS `CLOCK_THREAD_CPUTIME_ID`), and says it on a `decoded_ahead`
  line with the track's length and the window's: the capture reads a
  thread only at a line it sees, so a thread that lives for the decode
  alone would have to wait on it. `capture.py`'s `charge_decoding` adds the
  share in `old-new.jsonl` alone (`perf.jsonl`'s burn runs aren't charged),
  and the README's *Performance* says so
- Q2 [technical] Does the in-house side keep its decoding in its `cpu_ms`?
  | default: yes: what a player's machine runs while the game plays is the
  measure, and only quad-snd's side gains what it ran before the window |
  settled by agent: the default (Scope's **Out**)
- Q3 [fact] Does the browser's quad-snd side decode ahead the same way? |
  needs: `crates/app/src/audio.rs`, `in_house.rs` | settled by doc:
  quad-snd's web side has the browser decode each track whole as it loads
  (`audio.rs`, `device::Macroquad::load_music`), and so does the in-house
  page before it streams (`in_house.rs`, `load_music` on wasm32 and
  `web::vetted`): both sides run that decode ahead uncharged, so the
  browser's quad-snd side is not charged

## Scope

**In:**

- quad-snd's side of `old_new`'s `cpu_ms` charged its music's decoding for the
  seconds the window plays, on every platform the cell runs on (Linux,
  Windows, macOS; the browser's `old_new` too if its quad-snd side decodes
  ahead the same way, or a line in the completion notes saying why not);
- the cell's limits set again from one 20-run calibration
  (`gh workflow run calibrate.yml --ref <branch> -f job=sound-parity -f
  count=20`), each by `budget.ron`'s `old_new` rule (a quarter past the worst
  measured median ratio): a lowered limit needs no `raises` entry, a raised
  one does (3364's check, `tools/sound-parity/README.md`).
- **From 3376 (done):** `budget.ron`'s `own` section (3942), its
  `windows-in-house` `cpu_ms` limit set again from this ticket's
  calibration by 3942's rule (`calibrate_own`, an ignored test in
  `crates/xtask/src/sound_parity/tests.rs`): 3376's fix took the watch's
  cycles from the in-house side after `own` was calibrated, and 3376's runs
  had no reference workload to set it from.
- **From 3376 (done):** 3376's target, the `windows-in-house` `old_new`
  `cpu_ms` median ratio at most 2.0 on every job of one 20-run calibration
  (macOS's worst is 1.970), judged with quad-snd charged its music's
  decoding.

**Out (do not do):**

- Taking anything out of the in-house side's measure.
- The decoders' and the mixer's speed.
- The in-house feeder's wake rate, its ring's size or the output's latency.

**Estimated size:** about 450 lines (code 150, tests 150, docs and data 150).

## Implementation steps

1. Settle Q1 and Q2, and write the choice in `tools/sound-parity/README.md`'s
   *Performance*.
2. Charge quad-snd's side as chosen, in the probe and `capture.py`, with a
   `capture_test.py` test of the share.
3. Calibrate with `count=20`, and set the `old_new` `cpu_ms` limits again,
   citing the run in `budget.ron`'s comments.

## Acceptance criteria

- [ ] quad-snd's `old_new` `cpu_ms` includes its music's decoding for the
      window's seconds of each track, on each platform the cell runs on.
- [ ] On one 20-run calibration of the branch, `windows-in-house`
      `old-new:cpu_ms` has a median ratio of at most 2.0 on every job (3376's
      target), or the notes give the measured ratios and say what is left and
      which ticket does it.
- [ ] `old_new`'s `cpu_ms` limits are set from that calibration (run id in the
      notes), and `cargo xtask sound-parity budget --base origin/main` passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`capture_test.py`): the share of a track's whole decode charged for a
  window that plays part of it, and none for a backend that decodes in the
  window.

## Progress

- Probe: quad-snd's `perf` decodes `music_a` and `music_b` after the window on a
  `music-load` thread and says `decoded_ahead` (its own time, the track's length,
  the window's); a test of `thread_cpu`.
- `capture.py`: `decoded_ahead`, `charge_decoding` in `write_old_new`, four tests;
  the README's *Performance*. Next: push, the 20-run calibration.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
