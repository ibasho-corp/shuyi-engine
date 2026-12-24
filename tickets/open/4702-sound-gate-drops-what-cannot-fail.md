---
id: "4702"
title: "The sound gate stops comparing one build with itself, and what served quad-snd alone leaves it"
type: infra
milestone: "Engine: in-house platform"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4702 — The sound gate drops what no change to the engine can fail

## Context

From the audit of 2026-12-22, read in the code. 3079 (done, ADR-0252) took
quad-snd out of the sound gate. Two kinds of leftover still cost each run.

**Cells that compare a build with itself.** `write_perf`
(`tools/sound-parity/capture.py:1484`) times two sides, `a` and `b`, with
the same probe and no slowdown. `performance_cells`
(`crates/xtask/src/sound_parity.rs:1157`) judges the median of `b / a`. An
engine that got twice as slow is twice as slow on both sides, so the ratio
stays 1. `budget.ron:229` says the limits "still catch a change that adds a
buffer of 10 ms": they can't. These cells were the noise floor of the
old-against-new comparison, which is gone. Today they can only fail or be
`inconclusive` by noise, and 4222 counts such false reds. They are:

- 23 `perf:<metric>` cells (6 each on Windows, Linux and the browser, 5 on
  macOS);
- 11 of the `slowdown:` cells, for file reads and decodes. They prove that
  a measure sees a doubling, where the measure's only limit is the ratio
  above.

What holds the speed is `own` (3942): CPU against the reference workload,
memory, latency and the output's path, each with a spread of its own, from
the same runs pooled. Decoding is held by `decoder-share`.

**What forgave quad-snd's joins.**

- The scenario `loop` has the steps and the file of `loop_gapless`, and
  forgives a 4,096-frame block at each join. Whatever fails it fails
  `loop_gapless`.
- `Boundary` checks nothing: it hides a moment from the comparison of two
  runs. It is in `loop`, `voices_full`, `gain` and `copies`, and 11 times in
  `device_loss`, whose `expect` no backend is judged by.
- `smear` serves only `loop`. `Expect::Warned` is in no scenario.
- `markers_played` reads a probe "from an older revision". A run always
  uses the probe it built.
- 140 entries of `raises` (`budget.ron:53-192`) name limits that are in no
  budget. The check reads an entry only for a number its own pull request
  loosens (`budget.rs:125-141`), so none is ever read again.

**From 4222 (done):** the cells of this ticket went there, as its time needed them gone
([ADR-0260](../../docs/adr/0260-the-sound-gate-records-only-what-needs-a-device.md)): the 23
`perf:<metric>` cells and the 11 `slowdown:` ones, with their limits and `raises` entries,
nine timed runs of one side, three slowed, and the scenario `loop`. `fault:loop` breaks
`wav_44k`. **What is left here:** `Boundary` (in `voices_full`, `gain` and `copies`, which
only the browser records now, and in `device_loss`), `smear`, `Expect::Warned`,
`markers_played`, the probe's file reads and decodes in its `perf` order, whose numbers
nothing reads now, the budget's empty `performance` field, and the spent `raises`, those of
3079 and of 4222. The lines above and below that say otherwise are done.

## Nick input

None. No check that a change to the engine can fail goes away (`AGENTS.md`
rule 6). 4222's question, whether the speed checks may leave pull requests,
stays 4222's.

## Scope

**In:**
- `performance_cells` keeps `perf:underruns` and `slowdown:cpu_ms`. The
  other 34 go, with their limits and their comments in `budget.ron`.
- `slowdown:cpu_ms` is judged from three `burn` runs, not nine: their median
  over the pooled `a` and `b` median, at least `MIN_SLOWDOWN`. The least
  slowdown measured was 25.8 on Windows, 22.2 on Linux and 15.7 on macOS,
  against a floor of 1.5. The browser's isn't written down: read it from a
  stored `perf.jsonl` first, and keep nine there if it is under 3.
- The probe's `perf` order reads each file once and decodes nothing. The 18
  runs of `a` and `b` stay: `own` pools them.
- `loop`, `Boundary`, `smear`, `Warned`, `markers_played` and the spent
  `raises` go, with their tests. `fault:loop` points at `loop_gapless`.
- **The budget's check stays as strict as it is.** This pull request writes
  a `raises` entry for each number it removes (23 limits of three numbers,
  69 lines). The file's header then says that an entry of a removed limit
  may go in a later pull request, since git keeps it.
- ADR-0252 §3 and ADR-0067 are amended (`write-adr`), with a table of each
  cell that went and what holds its fault now. Say in it that a decoder
  twice as slow passes today and still would, as `decoder-share` sits about
  ten times over the worst measured.
- `tools/sound-parity/README.md` (*Performance*).

**Out (do not do):**
- The gate's jobs and their order (4261), and its shape, its target and the
  weekly run (4222).
- Any limit of `own`, `decoders`, `mixer` or `correctness`.
- The command `port-ready` and its CI step: ADR-0067 and the README give it
  to future ports, and 3507 names the step.
- The recorder's own faults: 4722.

**Estimated size:** about 600 lines, most of them removed (budget and
scenarios 300, code 150, tests 150).

## Implementation steps

1. Download the stored recordings of a calibration or of three CI runs. Run
   the new judge over them before any other change: every platform that
   passed still passes. Without `Boundary`, `repeat:gain`, `repeat:copies`
   and `repeat:voices_full` now compare the joins. If two runs differ there,
   stop: that is a finding of its own, for a ticket.
2. Take a copy with `cpu_ms` doubled on both `a` and `b`: `own:cpu_ms` fails
   it, and today's `perf:cpu_ms` passes it. This is the proof the ADR
   quotes.
3. The judge, the scenarios, `capture.py`, the probe, the budget.
4. The ADR and the README.

## Acceptance criteria

- [ ] Steps 1 and 2 are in the notes, with the run ids.
- [ ] `matrix.json` lacks exactly the 34 cells, and `scenario:loop` and
      `repeat:loop` of each platform. Every other cell is there, each as
      mandatory as before.
- [ ] `cargo xtask sound-parity budget --base origin/main` passes, and a test
      still fails a limit removed with no entry.
- [ ] A test fails when a `perf.jsonl` whose `a` and `b` both doubled their
      CPU passes the gate.
- [ ] The notes give each platform's recording minutes before and after.
      Expected, by arithmetic: six slowed runs of about 9 s and the reads
      and decodes, about a minute natively and more in the browser, and
      eight recordings of about 3 s.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the judge on three `burn` rows (a pass, a slowdown the measure
  misses, no rows), and `fault:loop` on `loop_gapless`.
- Integration: the pull request's own sound matrix.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line.)*
