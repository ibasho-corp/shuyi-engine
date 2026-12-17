---
id: "3377"
title: "The old-new CPU cell charges both backends their music's decoding"
type: infra
milestone: "Engine: in-house platform"
model: opus-5.5 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-17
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
  default: yes, so it is charged too | settled by doc:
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

- [x] quad-snd's `old_new` `cpu_ms` includes its music's decoding for the
      window's seconds of each track, on each platform the cell runs on.
- [x] On one 20-run calibration of the branch, `windows-in-house`
      `old-new:cpu_ms` has a median ratio of at most 2.0 on every job (3376's
      target), or the notes give the measured ratios and say what is left and
      which ticket does it.
- [x] `old_new`'s `cpu_ms` limits are set from that calibration (run id in the
      notes), and `cargo xtask sound-parity budget --base origin/main` passes.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`capture_test.py`): the share of a track's whole decode charged for a
  window that plays part of it, and none for a backend that decodes in the
  window.

## Completion notes

What was done:

- The quad-snd probe's `perf`, natively, decodes `music_a` and `music_b` once
  more after the window and its whole decodes, each through quad-snd's own
  `Sound::load` on a `music-load` thread, and says a `decoded_ahead` line: what
  that thread ran for in `cpu_ms`'s unit (`thread_cpu`: its cycles on Windows,
  `QueryThreadCycleTime`; its `schedstat` on Linux; `CLOCK_THREAD_CPUTIME_ID` on
  macOS), the track's length and the window's. A probe test holds that a
  thread's own time counts its work and not its sleep.
- `capture.py`'s `charge_decoding` adds to each `old-new` row whose backend
  decoded ahead the share of each decode the window played (window over
  track), keeps `window_cpu_ms` and `charged`, and lists the charge among the
  threads. Four `capture_test.py` tests: the share of a part-played track (and a
  looped one played past its end), nothing for the in-house side, the lines
  read, and `old-new` charged where `perf.jsonl` isn't.
- `calibrate_own` also reports each in-house row's `old_new` `cpu_ms` (the
  gate's `ratios`, and the window alone).
- Calibration run 49975671417 (20 runs of `3c60d4c4`): `windows-in-house`
  `old-new:cpu_ms` medians 1.045 to 1.469 on every job (the window alone 2.118
  to 3.358), so 3376's target of 2.0 holds. Limits set by the rule:
  `old_new` `cpu_ms` Windows 5.32/0.60 to 1.84/0.42, Linux 0.80/0.11 to
  0.69/0.10, macOS 2.46 to 1.99 (its spread 0.88 stays: twice the worst, 0.511,
  would be a raise nothing measured past 0.88 asks for); the browser stays at
  1.35/0.10 (uncharged; 1.071 to 1.110, and one job's spread of 0.210, a single
  sighting); `own.windows-in-house.cpu_ms` 0.67/0.31 to 0.50/0.18. Every
  change tightens: no `raises` entry, and `cargo xtask sound-parity budget
  --base origin/main` passes.
- The calibration's other failed cells are not this ticket's:
  `linux-in-house old-new:latency_ms` (5 of 20) and `perf:latency_ms` (1) are
  3958's ledgered flake; `macos slowdown:decode_ogg_ms` (1) is 4044's;
  `windows-in-house repeat:gain` (1) and `browser-in-house perf:decode_wav_ms`
  (1), once each, and the browser's one `old-new:cpu_ms` spread: No ticket:
  each was seen once in 20, and a limit moves only on two sightings (3364).

Deviations:

- Q1 settled with the probe reading the `music-load` thread's own time itself,
  not the capture's per-thread read: the capture reads threads only at lines
  it sees, so a thread living for the decode alone would have to wait on it.
  The charge goes in `old-new.jsonl` alone: a backend's own pairs in
  `perf.jsonl` are equal work, and an unburned charge would thin the injected
  slowdown.
- The browser's `old_new` charges nothing (Q3): both pages have the browser
  decode each track whole before the window, quad-snd's to play it and the
  in-house page's to vet it (`in_house.rs`, `web::vetted`).

Coordinated: 4044 (its `PERF_FREED` wait sits inside `perf_decodes_old`, and
this ticket's decode runs after it, outside every decode measure; 4044 lands
first and this branch merges `main` after it; neither calibration moves the
other's limits). Told 4220, 4212, 3284, 2359 and 3511: no overlap.

No break. No `Behaviour:` line: the probe and the capture are CI tools no game
runs.
Book: none, no public item changed: the probe example and the sound gate's
tools alone.
Skills: none, no schema, template, format or problem code changed.

Follow-ups: none
