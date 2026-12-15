# ADR-0229: The in-house sound backend's speed is held by limits of its own, its CPU over a reference workload run in the same job

- **Status:** Accepted
- **Date:** 2026-12-15
- **Related tickets:** 3942, 3994, 3079
- **Extends:** ADR-0067 (a new backend's speed held without the old one: `own` limits, a same-job reference workload, and the decoders and mixer on its own rows)
- **Governs:** `tools/sound-parity/budget.ron`, `tools/sound-parity/capture.py`, `crates/xtask/src/sound_parity.rs`, `crates/app/examples/sound_probe/`

## Context

[ADR-0067](0067-sound-parity-is-judged-from-a-real-sink-against-expected-signals.md)
judges each backend's recordings against expected signals, and its speed two ways:
its paired timings against each other (`performance`), which show noise and catch an
injected slowdown but never say how fast it is, and the in-house backend against
quad-snd recorded beside it (`old_new`), a ratio. Ticket 3079 removes quad-snd, and
with it the only number that bounded the in-house backend's CPU, memory and latency.
The decoders' and mixer's shares were measured only on quad-snd's rows.

A fixed CPU limit moves with the runner: Windows counts a process's cycles, and even
the ratio of two backends in one job ranged from 2.13 to 4.25 over 117 jobs, each
job's steady (`budget.ron`, `old_new`'s comment). quad-snd was the job's own reference.
Memory and latency are no count of the runner's cycles. In the browser the memory was
one reading of the browser's processes at the end of playback, which misses a spike
freed before it.

## Decision

1. **`own` limits.** `budget.ron`'s `own` has a row per in-house platform:
   `peak_kib` and `latency_ms` as `(max, max_spread)` in the metric's own unit, and
   `cpu_ms` as `(max_ratio, max_spread)` over the reference workload. `own_cells`
   (`crates/xtask/src/sound_parity.rs`) reads `perf.jsonl`'s sides `a` and `b` pooled,
   the same runs `performance` judges: the median against `max` (or each run's ratio
   to its pair's reference run, their median against `max_ratio`), the interquartile
   range over the median against `max_spread`, past which the cell is `inconclusive`
   and CI measures it again. Every cell is mandatory; an in-house row with no `own`
   row, no samples or no reference runs fails. Each limit is `old_new`'s rule over a
   20-run calibration on the pinned runner images, named in its comment.
2. **The reference workload** is a fixed integer mix in its own file,
   `crates/app/examples/sound_probe/reference.rs`, using no engine crate, so no sound
   ticket changes what it measures. The probe's `reference` mode runs it one pass a
   tick between `playing` and `played`, as the timed workload plays, so its CPU is
   read the same way on every platform. `capture.py` runs it once in each pair of an
   in-house row, between the two sides (side `reference`). `xtask`'s tests compile the
   same file and pin its result, and the probe fails a run that doesn't make it:
   changing it means calibrating `own` again in the same PR.
3. **After quad-snd.** A platform with no `old_new` row gets no `old-new` cells, and
   its in-house row judges `decoder-share`, `mixer-share` and `mixer-slowdown` from its
   own folder, with no ratio. While the platform has an `old_new` row, nothing moves:
   the decoders and the mixer stay on the old row. Gaps stay `perf:underruns`', which
   judges the in-house rows' sides `a` and `b` already.
4. **The browser's peak memory** is the largest of readings taken every 20 ms from
   `playing` to `played`.

## Consequences

- 3079's removal deletes quad-snd's half of the gate and nothing else: what stays
  bounds the in-house backend's speed on every platform.
- Each in-house recording job runs nine more short probe runs (about a second each
  natively, a few in the browser).
- The reference measures the runner's integer speed, not its memory or its sound
  stack: a runner much faster at one than the other moves the ratio. Over the
  calibration's 20 jobs (run 49484649929), from worst to best over the median, which
  a limit set from the worst median rests on, the ratio moved less than the absolute
  CPU on every row: 0.256 against 0.645 on Linux, 0.034 against 0.273 in the browser,
  0.758 against 1.402 on Windows, 0.282 against 0.320 on macOS. By interquartile range
  Linux's absolute median moved less (0.040 against 0.187), as most of its jobs ran on
  one kind of runner; the others' ratios moved less by that measure too
  (`budget.ron`'s comments).
- A new runner image can still move memory and latency; their limits come from
  calibration and are set again, by the same rule, when one does.

## Alternatives considered

- **Absolute CPU limits from one calibration's runners** — would fail on the next
  runner model, or be wide enough to hold nothing.
- **A synthetic benchmark of the engine's own mixer as the reference** — a sound
  ticket could change it, and the ratio would hide a slowdown of the mixer itself.
- **No speed limit after quad-snd, `performance` alone** — catches a sudden slowdown
  within one job, never a slow drift across merges: weakening a gate (`AGENTS.md`,
  rule 6).
