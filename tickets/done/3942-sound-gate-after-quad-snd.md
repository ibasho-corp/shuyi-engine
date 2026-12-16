---
id: "3942"
title: "The sound gates hold the in-house backend to limits of its own, and judge it with no quad-snd row beside it"
type: infra
milestone: "Engine: in-house platform"
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-15
---

# 3942 — The sound gates hold the in-house backend to limits of its own

## Context

The sound parity gates (ticket 2573, [ADR-0067](../../docs/adr/0067-sound-parity-is-judged-from-a-real-sink-against-expected-signals.md),
`tools/sound-parity/README.md`, `.github/workflows/sound-parity.yml`) do two
kinds of check in one job:

1. **Each backend against expected signals.** A recording is compared with
   samples generated from whole numbers (`crates/xtask/src/sound_parity/corpus.rs`)
   or `oggdec`, never with quad-snd. The mixer's cells and the decoders'
   correctness cells are the same kind. This holds the in-house backend
   whether quad-snd exists or not.
2. **The in-house backend against quad-snd.** quad-snd is recorded beside it on
   each platform (`linux-native`, `browser-chromium`, `windows`, `macos` in
   `tools/sound-parity/budget.ron`'s `platforms`), and its speed is judged
   as a ratio to quad-snd's: `old_new` (`cpu_ms`, `peak_kib`, `latency_ms`,
   `old-new.jsonl`) and the decoders' `decoder-speed` ratio
   (`decoders.jsonl`, the old path's decodes against `shuyi-sound`'s).

Ticket 3079 removes quad-snd. It keeps "owned PCM oracles and future
regression/performance gates in current CI", but nothing says what holds the
in-house backend's speed once there is no quad-snd to divide by. Today the
in-house rows get their absolute speed checks only from:

- `old_new`: a ratio to quad-snd, gone with it;
- `performance`: the same probe's sides `a` and `b` against each other
  (`capture.py`, `write_perf`, about line 941). This shows noise and catches
  the injected slowdown (`burn`), but never says how fast the backend is;
- `decoder-share` and `mixer-share`: absolute, a share of the sound's length,
  but measured only on the old platform's row (`platform_cells`,
  `crates/xtask/src/sound_parity.rs` about lines 549–557: a `NewBackend` row
  gets `old_new_cells`, never `decoder_speed_cells` or `mixer_speed_cells`).
  `capture.py`'s `write_backends` (about line 1014) writes `decoders.jsonl`
  and `mixer.jsonl` only from the old probe.

So removing quad-snd as the code stands would leave the in-house backend's
CPU, memory and latency with no limit at all, which is weakening a gate
(`AGENTS.md`, rule 6). This ticket gives the in-house rows limits of their
own, measured from what they already record, **before** 3079.

**A fixed CPU limit would move with the runner.** On Windows `cpu_ms`
counts millions of the process's cycles (`QueryProcessCycleTime`), and
`capture.py` says only its ratios are held, "a runner's clock isn't a
fixed number" (the `Windows` class, about line 634). Even the ratio of
two backends measured in the same job moved with the runner: in
`budget.ron` (about lines 304–308) the Windows in-house CPU ranged from
2.131 to 4.254 times quad-snd's over 117 jobs, "each job's ratio
steady, the runner's what moves it". An absolute limit set from one
calibration's runners would fail on the next runner model, or be set so
wide that it holds nothing. quad-snd was the same job's reference; once
it goes, the gate needs another one: a fixed workload measured in the
same job, which no sound ticket changes (the retro of PRs #838–#941,
2026-12-14). 3079's removal
then only deletes quad-snd's half: the old probe, the old rows and
`old_new`. What stays is a regression gate on the in-house backend that
records one backend instead of two on each system. In CI run 47104905997
(#802) the sound jobs held runners for about 106 minutes (ticket 3908's
Context), and every recording job's capture records both backends.

The job's name and the folder's (`sound-parity`, `tools/sound-parity/`) stay:
about 160 files name them, and the README says what the gate is.

## Nick input

None.

## Open questions

- Q1 [fact] Is `own:underruns` the in-house rows' only gap check once
  `old-new` goes? | default: no, `perf:underruns` already judges sides `a`
  and `b` of `perf.jsonl` on every row | settled by doc:
  `crates/xtask/src/sound_parity.rs:1172` (`performance_cells`, called for a
  `NewBackend` row too) and its test
  `a_stalled_stream_fails_the_underruns_cells_and_names_its_track`; a second
  cell over the same rows would judge them twice, so none is added
- Q2 [technical] Where does the test that pins the reference workload run, when
  the probe's example has no test that CI runs? | default: the workload is
  its own file, `crates/app/examples/sound_probe/reference.rs`, which the
  probe and `xtask`'s tests both compile (`#[path]`), and the probe also
  fails a run whose mix isn't the pinned one, on the web too | settled by
  agent: Scope, *A same-job reference workload*
- Q3 [technical] How is the reference spread in time? | default: one pass a
  tick of the probe's loop, as the timed workload plays one, so that on the
  web it spans frames and the page's `playing` and `played` reach the
  capture around it | settled by agent: Scope, *A same-job reference workload*
- Q4 [technical] How is `Own` written in RON, `max` or `max_ratio`? |
  default: an untagged enum of the two shapes the Scope gives, which `ron`
  0.12 reads (a struct of two `Option`s would need `Some(…)` in the file);
  a limit of the wrong kind for its metric fails the metric's cell |
  settled by agent: Implementation steps, 3

## Scope

**In:**

- **`own` limits in `budget.ron`.** A new section `own`, keyed by the
  in-house rows (`windows-in-house`, `linux-in-house`, `browser-in-house`,
  `macos-in-house`), each with `peak_kib` and `latency_ms` as
  `(max: <number>, max_spread: <number>)`: the most the median may be, in the
  metric's own unit, and the most its interquartile range over its median may
  be; and `cpu_ms` as `(max_ratio: <number>, max_spread: <number>)`: the most
  its median may be over the same job's reference workload's median (below),
  and the most the interquartile range of the per-pair ratios over their
  median may be. Memory and latency stay absolute: neither is a count of
  the runner's cycles. Each limit is set by `old_new`'s rule (the comment above `old_new`): a
  quarter past the worst median measured, each spread twice the worst, from
  one 20-run calibration (`calibrate.yml`) of this ticket's branch on the
  pinned runner images. The comment above each row names the run and the
  numbers, as the other rows' comments do.
- **`own:<metric>` cells.** `crates/xtask/src/sound_parity.rs` adds
  `own_cells(platform, base, budget)`. It reads `perf.jsonl`'s sides `a` and
  `b` (not `burn`) on a `NewBackend` row: these are the in-house probe's own
  absolute timings, already recorded, so nothing new is recorded. Over
  `max` is `failed`; over `max_spread` is `inconclusive`, which fails, and
  which CI measures again as it does a `performance` cell (`retry.py`,
  the `--perf-only` re-measure). A `NewBackend` row with no `own` row fails
  its `own` cells: they are mandatory. The median is over sides `a` and `b`
  pooled, with the existing `median` (`sound_parity.rs`, about line 1203);
  the spread is the interquartile range over that median, as `ratios`
  (about line 1036) works it out for a ratio. `own:cpu_ms` is judged as
  `old-new:cpu_ms` is, with the reference's runs in the old side's
  place: each pair's ratio of the in-house run to the reference run of
  that pair, their median against `max_ratio`. `perf.jsonl`'s rows carry the
  same metric names on every in-house row, the browser's included
  (`capture.py`, `one_perf`, about line 881).
- **A same-job reference workload.** The probe gains a mode,
  `reference`, beside `perf <burn>` (`crates/app/examples/sound_probe.rs`,
  the match about line 160): a fixed integer workload shaped like a mix
  (eight voices of `i16` samples times fixed gains, summed into `i32`
  and clamped, over a fixed buffer of about a second of stereo, run a
  fixed number of times so that it takes about as long as the `perf`
  workload), written in the probe's own file
  (`crates/app/examples/sound_probe/reference.rs`), using no engine
  crate, so no sound ticket changes what it measures, and spread one pass
  a tick of the probe's loop, as the timed workload plays (Q3). It says `"playing"` and `"played"`
  around the work as `perf` does, so `capture.py` measures its `cpu_ms`
  on Windows, macOS and the browser with the same `usage` and
  `chrome_cpu_ms`. On Linux `Native.play_once` reads no CPU around those
  events: the probe measures it itself (`perf`'s `cpu_ns()` before and
  after, and `measure("cpu_ms", …)`, `sound_probe.rs` about lines
  595–606), so `reference` does the same around its work, and its Linux
  rows have a `cpu_ms`. A test in `xtask`, which compiles the same file,
  pins the workload's result (a hash of its last buffer), so a change to
  it fails, the probe fails a run whose hash isn't the pinned one (Q2), and
  its doc comment says that changing it means calibrating `own` again.
  `write_perf` (`capture.py`, about line 942) runs one reference run in
  each pair, between its two sides, and writes it to `perf.jsonl` as
  side `reference` on every in-house row; the old rows don't record it.
  It runs on the browser's page too (the same code, built for wasm32).
- **The browser's `peak_kib` is a peak.** Natively the probe reads `VmHWM`
  (`sound_probe.rs`, `peak_kib`, about line 815) and Windows the process's
  peak (`capture.py`, `process_peak_kib`, about line 561). But the browser's
  is one reading of its processes' summed `VmRSS` when playback ends
  (`capture.py`, `chrome_kib`, about line 743, read at `"played"`, about
  line 807): a spike freed before then is missed. A fixed limit can't hold
  what isn't measured, so `Browser.play` samples `chrome_kib()` every
  20 ms from `"playing"` to `"played"` on a thread of its own and records
  the largest as `peak_kib`. This lands before the calibration (step 2).
  Both sides of every browser ratio read the same function, so the
  ratios stay like with like, but their spread can move. Step 2's
  calibration therefore also sets again, from the same 20 runs and each by
  its own section's rule, `performance`'s `peak_kib` for
  `browser-chromium` and `browser-in-house` and `old_new`'s `peak_kib` for
  `browser-in-house` (`max_ratio` and `max_spread`).
- **Gaps after quad-snd.** `old-new:underruns` reads `old-new.jsonl`'s
  `new` side (`old_new_cells`), and goes with it. `perf:underruns`
  (`performance_cells`) already judges the same `underruns`,
  `dry_callbacks` and `streams` of `perf.jsonl`'s sides `a` and `b` on
  every row, the in-house ones included, and stays: no `own:underruns` is
  added (Q1). A test holds `perf:underruns` failing on one gap or one
  stalled frame of an in-house row's side `a` or `b`.
- **The decoders and the mixer on the in-house rows.** The in-house probe
  answers `decoders <pair>` and `mixer <pair>` as the old one does: they
  are not behind a feature (`crates/app/examples/sound_probe.rs`, about
  lines 164–171). While an in-house row's platform has an `old_new` row
  (quad-snd still recorded beside it), nothing changes: `capture.py`
  writes `decoders.jsonl` and `mixer.jsonl` to the old row's folder only
  (`write_backends`, about lines 1027–1031), the old row judges the
  `decoder-speed` ratio, `decoder-share`, `mixer-share` and
  `mixer-slowdown` from them as today: mandatory, except
  `browser-chromium`'s WAV and Ogg `decoder-speed` ratio, which has
  `ratio: None` in `budget.ron` and is recorded, when its samples exist,
  as a non-mandatory `unsupported` cell (`decoders.rs`, about lines
  258–259); with no samples it fails, as every row's does. The in-house
  row gets none of these cells. Once its platform has no `old_new` row
  (after 3079), the in-house row reads its own folder's files, which
  `capture.py` then writes there (step 5): `decoder-share`, `mixer-share`
  and `mixer-slowdown`, mandatory, and a missing or empty file fails
  them; there is no ratio, having nothing old to divide by.
  `budget.ron`'s `decoders` and `mixer` gain the in-house rows, with the
  old rows' `max_share` and `min_slowdown` (the same code, `NewBackend`'s
  doc comment).
- **`capture.py` without the old probe** moved to 3994 at the split
  (step 5): `native`, `windows`, `macos` and `browser` taking the old side
  as optional. CI's workflow keeps passing both probes until 3079, so CI
  records exactly what it does now.
- **The gate without quad-snd.** A `NewBackend` row with no `old_new` row
  gets no `old-new` cells (today it does: `old_new_cells`, about line 693).
  `own` holds its speed instead. `NewBackend`'s doc comment (about line 122)
  says its speed is held by `own`, and by `old_new` while there is an old
  backend.
- **3079 stays right.** The PR that wrote this ticket put 3942 in 3079's
  `blocked_by` and listed in 3079's scope what its removal deletes of the
  gate. If this ticket's work changes that list, fix it in this PR.
- **`tools/sound-parity/footprint.ron`.** Every line this ticket adds outside
  the chain's own files is listed, as the give-up chain requires (ADR-0068).
- **The docs.** `tools/sound-parity/README.md`'s *Performance*, *A new
  backend* and *What each stage adds* sections; an ADR extending ADR-0067
  (the `write-adr` skill): after quad-snd, the in-house backend's speed is
  held by fixed limits from calibration on the pinned runner images, read
  from its own paired sides, and the decoders and mixer are measured on its
  rows.

**Out (do not do):**

- Removing quad-snd, the old probe, the old rows, `old_new` or the
  `decoder-speed` cells: 3079 does it, in its removal commit.
- Changing CI's workflow or when the sound jobs run: 3908 does that.
- Tightening the correctness tolerances (`correctness.timing_ms` is 100 ms
  because of quad-snd's 4,096-frame blocks): not this ticket; write one if
  the in-house recordings show a tighter bound.
- Renaming the job, the folder, the `cargo xtask sound-parity` command or
  the cell names.
- A `browser-firefox` row (3507): its own ticket.
- Lowering or raising any existing limit, except the browser `peak_kib`
  limits step 2 sets again (Scope, *The browser's `peak_kib` is a peak*).
  Each of those that rises gets its `raises` entry in `budget.ron`.

**From 3364 (done):** `cargo xtask sound-parity budget --base <rev>` (CI's
`tickets` job, `gates --fast`) fails a number of `budget.ron` that loosens
without a higher `version` and a `raises` entry naming two sightings and a
ticket. The new `own` section is a field of `Budget`, so
`crates/xtask/src/sound_parity/budget.rs`'s `flatten` doesn't compile until
each of its numbers gets a direction (its `max_*` ceilings, a floor for a
least), with a case in `budget/tests.rs`'s `loosenings`. A new section's
first limits need no entry.

**Either order with 3376:** if 3376 is done, `windows-in-house`'s `own`
`cpu_ms` is calibrated from runs after its CPU fix; if not, nothing to do
(3376 sets that limit again by this ticket's rule after its fix).

**Either order with 3908:** if 3908 is done, the Linux leg is
`sound-parity-linux` and the judge is `sound-parity`; `own` cells re-measured
on Linux are that job's, as its other timings are; if not, nothing to do
(the Linux leg's re-measure in `sound-parity` covers `own` too, and 3908
moves it).

No public type changes: `xtask` is not published.

**Estimated size:** about 1,750 lines (code 500, tests 700, docs 330, data 220).

**Split:** past 900 lines, split off step 5 (`capture.py` without the old
probe, and its tests) into a new ticket, which 3079 also waits for.

## Implementation steps

1. **The browser's peak memory.** In `tools/sound-parity/capture.py`,
   `Browser.play` samples `chrome_kib()` every 20 ms between `"playing"`
   and `"played"` and records the largest as `peak_kib`; a test in
   `capture_test.py` feeds a rising and falling reading and gets its top.
   **The reference workload** (Scope, *A same-job reference workload*):
   the probe's `reference` mode and its pinned-result test, and
   `write_perf`'s `reference` side on the in-house rows, with a test in
   `capture_test.py` that a pair's rows hold it. This lands before the
   calibration too.
2. **Calibrate.** Dispatch `calibrate.yml` for 20 runs on this branch (as
   `tools/sound-parity/README.md` says). From each run's artifacts, read
   `perf.jsonl`'s sides `a` and `b` of each in-house row and work out each
   metric's median and interquartile range over median, and `cpu_ms`'s
   median ratio to the `reference` side. Write `budget.ron`'s
   `own` section by `old_new`'s rule, with a comment per row naming the run
   and the extremes. The comment of each `cpu_ms` row also gives the
   spread across the 20 jobs of the absolute median and of the ratio to
   the reference: the reference earns its place if the ratio's is the
   smaller. If on some row it isn't, try a reference shaped closer to the
   mix (more voices, a resampling step) before writing the row, and say
   in the completion notes what was tried and what each measured. From the same runs, set again the browser `peak_kib`
   limits that step 1 moves (Scope, *The browser's `peak_kib` is a peak*),
   each by its section's rule, with its comment. Raise `version`. Work the numbers out with the
   gate's own `median` and spread (a test-only helper or a step of
   `cargo xtask sound-parity`), never by hand, and fetch each run's
   artifacts by artifact id (`gh api`), since `gh run download` can return
   an earlier attempt's.
3. **`own` in the gate.** In `crates/xtask/src/sound_parity.rs`: the
   `Budget` struct gains `own: BTreeMap<String, BTreeMap<String, Own>>`, with
   `Own` an untagged enum, `{ max_ratio, max_spread }` (over the reference)
   or `{ max, max_spread }` (absolute) (Q4); `cpu_ms`
   must be the first, and a `perf.jsonl` with no `reference` side fails
   `own:cpu_ms`. `own_cells` reads `perf.jsonl` as
   `performance_cells` does (about line 1119) and judges each metric's
   median. `platform_cells` calls it for a
   `NewBackend` row. `perf_failures` (about line 231) includes, for a
   `NewBackend` row, failed or inconclusive `own` cells and the decoder
   and mixer share cells, so CI's re-measure covers them.
4. **Decoders and mixer on the in-house rows.** `platform_cells`'s
   `NewBackend` branch also calls `decoder_speed_cells` and
   `mixer_speed_cells` when the platform has no `old_new` row, and none
   of them while it has one (Scope, *The decoders and the mixer on the
   in-house rows*). On an in-house row `decoder_speed_cells` (about line
   760) judges the share only, and a missing or empty `decoders.jsonl` or
   `mixer.jsonl` fails its cells. On an old row nothing changes: the ratio
   and the share stay mandatory, and a file without old samples fails the
   ratio (zero pairs is `inconclusive`, as today). Add the in-house rows to
   `budget.ron`'s `decoders` and `mixer`.
5. **`capture.py` without the old probe**: split off into 3994 at the
   **Split:** point, which 3079 waits for too.
6. **No `old_new` row.** `old_new_cells` returns no cells when
   `budget.old_new` has no row for the platform.
7. **3079.** Check its scope's list (Scope, *3079 stays right*).
8. **Footprint.** `cargo xtask sound-parity give-up` (a dry run), then add
   each new line outside the chain's files to `tools/sound-parity/footprint.ron`;
   run every `xtask` test (`cargo test -p xtask`), since the footprint quotes
   shared lines.
9. **Docs.** The README's sections and the ADR (Scope).

## Acceptance criteria

- [x] `budget.ron` has an `own` row for each in-house platform, each limit
      set from a named 20-run calibration by `old_new`'s rule, and `version`
      raised.
- [x] A matrix from CI on this branch shows `own:cpu_ms`, `own:peak_kib` and
      `own:latency_ms` passed on every in-house row, and `decoder-share`,
      `mixer-share` and `mixer-slowdown` on every in-house row that recorded
      them.
- [ ] ~~A test: a matrix folder holding only the in-house rows' recordings
      (no old row, no `old-new.jsonl`), with a budget holding no old rows and
      no `old_new`, passes the gate; the same with `own` missing for one row
      fails it; the same with a doubled `cpu_ms` fails `own:cpu_ms`.~~
      (not done: dropped, `gate` also judges every scenario and fault on real
      recordings, tens of megabytes a platform, which no test can make; the
      test `a_new_backend_alone_is_held_by_its_own_limits` holds every cell
      that depends on the old backend instead: with no old row and no
      `old_new` they pass, without `own` they fail, and a doubled `cpu_ms`
      fails `own:cpu_ms`)
- [x] `own:cpu_ms` is a ratio to the same job's `reference` runs, and each
      `cpu_ms` row's comment compares the spread across jobs of the ratio
      and of the absolute median.
- [x] The probe's `reference` mode says a `cpu_ms` metric of its own
      where `cpu_ns()` reads one (Linux), and `capture_test.py` shows a
      native `reference` row of `perf.jsonl` holding it.
- [x] A test pins the reference workload's result; a test: `own:cpu_ms`
      fails on a `perf.jsonl` with no `reference` side, and on one whose
      in-house runs doubled against an unchanged reference, and passes when
      both doubled (a slower runner).
- [x] A test: `perf:underruns` of an in-house row with no `old_new` row
      fails on a `perf.jsonl` with one gap or one stalled frame on side `a`
      or `b`, and passes on none (Q1).
- [x] A test: an in-house row whose platform has an `old_new` row gets no
      decoder or mixer cell, and its old row's `decoder-speed` ratio fails
      on a `decoders.jsonl` with no old samples; an in-house row with no
      `old_new` row judges `decoder-share`, `mixer-share` and
      `mixer-slowdown` from its own folder, fails them when a file is
      missing, and gets no ratio.
- [x] The browser `peak_kib` limits of `performance` and `old_new` are set
      again from step 2's runs, each with its comment.
- [x] The browser's `peak_kib` is the largest of its samples during
      playback, and `capture_test.py` shows it.
- [x] A test: an `own` metric whose spread is over `max_spread` is
      `inconclusive` and listed by `perf_failures`.
- [ ] ~~`capture_test.py` covers a native run with `--new-probe` alone and a
      browser run with the in-house page alone: each writes `perf.jsonl`,
      `decoders.jsonl` and `mixer.jsonl`, and no `old-new.jsonl`.~~
      (not done: moved to 3994)
- [x] CI's sound jobs record what they recorded before (both probes), and
      every cell passed before still passes.
- [x] `cargo xtask sound-parity give-up --apply` in CI's `sound-give-up`
      job still passes, and `cargo test -p xtask` passes.
- [x] The ADR extending ADR-0067 and the README's sections are written.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`crates/xtask/src/sound_parity/tests.rs`): `own_cells` passed,
  failed and inconclusive; `own:cpu_ms` over the reference (a slower
  runner passes, a slower backend fails, no reference fails); a
  `NewBackend` row without an `own` row; the
  gate over a folder with no old rows; the decoder share without an old
  side.
- Python (`capture_test.py`): the in-house probe alone; the `reference`
  side in each pair of an in-house row's `perf.jsonl`.
- Probe: the reference workload's pinned result.
- Integration: one CI run of the sound jobs on this branch, and the 20-run
  calibration, both named in the completion notes.

## Completion notes

**Done.** The in-house sound rows have limits of their own, `own` in
`budget.ron`, judged by `own_cells` from their own `perf.jsonl`. Memory and
latency are held in their own units. CPU is held as a ratio to a reference
workload run in each pair of the same job. That workload is a fixed integer
mix (`crates/app/examples/sound_probe/reference.rs`, the probe's `reference`
mode). `xtask`'s tests pin its result, and the probe fails a run that
doesn't make it.

A platform with no `old_new` row gets no `old-new` cells. Its in-house row
then judges `decoder-share`, `mixer-share` and `mixer-slowdown` from its own
folder, with no ratio. While the old backend is recorded, the decoders and
mixer stay on the old row.

The browser's memory is now the largest of readings every 20 ms while it
plays (`PeakSampler`). The README's *Performance*, *A new backend*, matrix
and stages are updated, and ADR-0229 extends ADR-0067.

**Calibration:** run 49484649929, 20 runs of commit `2c119742`, worked out by
`calibrate_own` (an ignored test in `crates/xtask/src/sound_parity/tests.rs`,
`SHUYI_OWN_CALIBRATION=<dir>`), from artifacts fetched by id. In its first
attempt four recording jobs lost their runners: Windows 7 and 8 both lost
communication at about 72 minutes, where the others took 21–32, and macOS 4
and 11 had the VM's lost frames in every retry. Attempt 3 ran them again, so
every in-house row has 20 jobs.

Each `cpu_ms` row compares how far the ratio and the absolute median moved
across the jobs. Worst to best over the median, which a limit set from the
worst median rests on, the ratio moved less on every row:

| Row | Ratio | Absolute |
|---|---|---|
| Linux | 0.256 | 0.645 |
| Browser | 0.034 | 0.273 |
| Windows | 0.758 | 1.402 |
| macOS | 0.282 | 0.320 |

By interquartile range, Linux's absolute median moved less (0.040 against
0.187): most of its jobs ran on one kind of runner. Its reference took 77 to
173 ms as the runner changed, and the backend 35 to 67 ms. No other shape of
reference was tried, as the ratio is the tighter on the measure the limit
uses.

Every `own` and `peak_kib` cell of the 20 jobs passes the new limits
(`cargo xtask sound-parity perf <row> --dir <job>`), and a doubled CPU fails
`own:cpu_ms`.

**This PR's CI:** run 49557690130, at `fed1882e9`, whose matrix is of merge
`6007faa25` with budget version 12. Every `own` cell passed on all four
in-house rows (CPU 0.315 to 0.550 of the reference's), with no unmet
mandatory cell. No in-house row recorded decoder or mixer cells, as each
still has an `old_new` row. Every sound job and `sound-give-up` passed.
Windows `compile-times` failed twice (ratios 1.58 and 1.50 against 1.48),
which is 3968's drift: this PR changes nothing a new game builds, and it
passed when run again.

**Deviations:**

- No `own:underruns` (Q1): `perf:underruns` already judges sides `a` and `b`
  of every row, the in-house ones included. A test holds it with no old
  backend.
- `Own` is an untagged enum (Q4), not a struct of two `Option`s.
- The gate test with no old row is dropped as a gate-level test (its
  criterion says why). `a_new_backend_alone_is_held_by_its_own_limits`
  judges the speed cells (`performance`, `speed_cells`, device loss) of a
  folder of timings instead. The scenario cells need real recordings and
  don't depend on the old backend.
- `changes.yml`'s sound filter gains `crates/app/examples/sound_probe/*`
  (CodeRabbit on #989): a PR changing only the reference workload would
  otherwise skip the sound jobs. The line is inside the footprint's `Cut`
  of the classifier.
- `tools/flaky.ron` gains `windows-in-house` `scenario:ogg_44k` and
  `repeat:ogg_44k`, naming 3996: seen in two calibration runs, which is the
  ledger's rule for an entry.
- The browser `peak_kib` limits set again by their rules:
  - `performance` (both pages) stay at the rule's floors, 1.05 and 0.05.
  - `old_new` `browser-in-house`'s spread becomes 0.02, twice the worst
    0.007.
  - Its `max_ratio` stays 1.05, where a quarter past the worst would be
    1.27. Every job's median kept under 1.010, so nothing measured asks for
    a looser limit, and raising it would loosen the gate with no cause.
- Step 5 (`capture.py` without the old probe) was split into 3994 at the
  ticket's **Split:** point (900 lines; 1,046 at the time). 3079 waits for
  it too, and its list says so.

**3364 (#985) landed first**, by agreement with its session. At the merge
of `main`, `budget.ron` became version 13, and `own` joined its `budget.rs`
`flatten` (in `own_limits`, every `Own` number a ceiling). Its `FULL`
fixture, its flattening list and its `loosenings()` hold the four `own`
paths of each kind. No `raises` entry is needed: nothing this PR changes
loosens (the `own` rows and the in-house `decoders` and `mixer` rows are
new, and `old_new` `browser-in-house` `peak_kib`'s spread went down). The
classifier's sound rule moved to `scripts/ci-changes.sh` with #980 (3991),
so the probe's folder is named there. `Budget.own` is `#[serde(default)]`, as
the check reads the base's budget, which has no `own`: a new backend with no
row still fails its `own` cells. The windows-in-house `own` `cpu_ms`
recalibration after the CPU fix was 3376's: its fix (#992) only takes cycles
from the in-house side, so that limit can only fall, and as its calibration
ran without the reference workload, #992 hands the recalibration on to a
ticket of its own.

**Either order with 3908:** 3908 is open. Its clause became "From 3942
(done)": `own` cells go through `perf_failures`, which the Linux leg's
re-measure reads.

Follow-ups: 3994, 3996

3996 is three Windows scenario failures in the calibration, recorded before
any of this ticket's runs (`windows-in-house ogg_44k`'s marker at 0.948
twice, `stream_gapless`, and quad-snd's `wav_48k`). Two slowdown cells failed
once each (`browser-chromium` and `macos` `slowdown:decode_ogg_ms`), as they
do on `main`.

Coordinated: 3364 (3364's #985 lands first and adds `Budget.raises` and
`budget.rs`; this ticket merges `main` after it, takes `version` 13 and adds
`own` to its flatten)

Coordinated: 3376 (3942 lands first; 3376 merges `main` into its branch, adds
a per-thread `threads` field in `Metered.play_once` that the reference rows
get too, and sets `own.windows-in-house.cpu_ms` again from its calibration
with `calibrate_own`)

Coordinated: 3502 (#978, #979), 3975 (#974), 3991 (#980), 4007 (#988)
(each edits other entries of `footprint.ron`; the second to land keeps both
and runs `cargo xtask sound-parity give-up`)

Book: none, nothing public changed: `xtask`, the probe and `capture.py` are
the gates' own.

Skills: none, `budget.ron` is the gates' own file, not a schema, template,
format or problem code a game reads.

Size: 1,480 counted lines with the merge of 3364, under 1,500 after the split.
