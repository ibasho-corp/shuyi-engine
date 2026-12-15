---
id: "3376"
title: "The in-house sound's Windows CPU is read by thread, and its watch asks no default the system moves itself"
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

# 3376 — The in-house sound's Windows CPU is read by thread, and its watch asks no default the system moves itself

## Context

Split off ticket 3364 at its **Split** line (its steps 1–3 and their
acceptance boxes): 3364 shipped the other half, `cargo xtask sound-parity
budget --base <rev>`, which fails a limit of `tools/sound-parity/budget.ron`
that loosens without a higher `version` and a `raises` entry naming two
sightings and a ticket (`tools/sound-parity/README.md`, after *Raise a limit
only with new calibration runs*). This ticket's limits are held by it: a
lowered limit needs no entry.

The retro of PRs #720–#830 (2026-12-04) found the in-house backend on Windows
costs 2 to 4 times quad-snd's CPU. `old_new` compares a new backend with the
old one on the same platform and workload (ticket 3031, ADR-0067). Its
`windows-in-house` `cpu_ms` ratio is:

- 2.52, 3.16 and 3.16 in 3031's three runs (`budget.ron`, the comment above
  `old_new`);
- 2.131 to 4.254 over 2068's 100 jobs and the 17 of CI run 46569272573
  (the comment inside `old_new`'s `windows-in-house` row). Its limit rose
  from 4.0 to 5.32 (2068, #765; `budget.ron`'s first `raises` entry).

The same backend elsewhere costs 0.487 to 0.636 of quad-snd's on Linux (ticket
3032) and 1.289 to 1.970 on macOS (ticket 3360). The mixer, the decoders and
the feeding worker are the same code everywhere, so the Windows extra comes
from what only Windows runs:

- CPAL's WASAPI stream with the device's default buffer: `FIXED_BUFFER` is
  Linux only (`crates/sound-out/src/system/rules.rs`);
- the raised thread (`crate::sys::raised::Raised`, `crates/sound-out/src/sys.rs`);
- the default-device watch, which asks `default_output_device()` every `WATCH`
  (200 ms, `crates/sound-out/src/system.rs`).

Nothing has measured which of these it is. quad-snd goes after 3084 and 3079;
from then on the in-house backend's cost is every Windows game's, the game's
included: game#1241 plans to play the game's sound on the in-house backend
(`gh search code --repo ibasho-corp/visions-of-shuyi 'in-house-sound'` finds
`tickets/open/1241-play-the-games-sound-on-the-engines-in-house-backend.md`
and `docs/engine/pins.md`, at the game's pin `81ff016f`, searched 2026-12-04
for 3364).

## Nick input

None.

## Open questions

- Q1 [fact] Which `calibrate.yml` job runs the Windows sound jobs? | default:
  `sound-parity`, which runs every sound-parity job, Windows' among them |
  settled by doc: `.github/workflows/calibrate.yml`'s `runs` step lists
  `compile-times sound-parity`; step 1 says so
- Q2 [technical] Where are each thread's cycles read: a probe mode, or the
  capture? | default: the capture, beside the process's cycles it reads already,
  by each thread's description (Rust's thread names and CPAL's
  `cpal_wasapi_out`), with no change to the probe or a dependency for it |
  settled by agent: step 1

## Scope

**In:**

- **Where the cycles go.** A profile of the in-house backend on Windows
  against quad-snd: the same probe workload (`crates/app/examples/sound_probe.rs`,
  its `cpu_ms` phase), split by thread: the device's callback, the feeding worker
  (`sound-feed`) and the output's watch thread. It runs on Windows CI (the
  `sound-parity-windows` job, or a dispatch of `calibrate.yml`), never by a
  local mutation or a long run on Nick's machine (`AGENTS.md`, *Environment*).
- **The fix the profile points to**, in `crates/sound-out/src/system.rs` or
  `crates/sound-out/src/sys.rs`. It keeps:
  - latency inside `old_new`'s `latency_ms` limit (0.35 of quad-snd's);
  - device loss inside `device_loss_ms` (1,000 ms), and the move inside
    `device_move_ms` (1,000 ms, ticket 3365);
  - no underrun (`old-new:underruns`).
- **The target:** the `windows-in-house` `old_new` `cpu_ms` median ratio is
  at most 2.0 on every job of one 20-run calibration (macOS's worst is 1.970).
  Its limit is then set again by `budget.ron`'s `old_new` rule (a quarter past
  the worst measured) from those runs, and `performance`'s `windows-in-house`
  `cpu_ms` too if it moved; a lowered limit needs no `raises` entry, a raised
  one does (3364's check).

**Out (do not do):**

- Raising latency or the ring's size to save cycles. Latency's limits stay.
- Making the in-house backend the default (3084) or removing quad-snd (3079).
  This ticket blocks neither.
- The mixer's and the decoders' speed: the same code everywhere, measured
  equal.
- The game's backend switch (game#1241).

**Either order with 3942:** if 3942 is done, `windows-in-house`'s `own`
`cpu_ms` limit is set again from this ticket's calibration by 3942's rule; if
not, nothing to do (3942 calibrates `own` after this fix).

No public type changes: `shuyi-sound-out`'s changes are inside its backend,
and `sound_probe` is an example.

**Estimated size:** about 700 lines (code 300: the probe's per-thread cycles
100, the fix 200; tests 250; docs and data 150).

## Implementation steps

1. **Profile on CI.** `tools/sound-parity/capture.py` reads each of the
   probe's threads' cycles on Windows (`QueryThreadCycleTime`), beside the
   process's `QueryProcessCycleTime`, which it reads for `cpu_ms` there (the
   probe's own `cpu_ns` is Linux's `schedstat` only, and process CPU time
   misreads a capped loop), at the same `playing` and `played` lines, keyed by
   the thread's description: Rust's thread names set it (`sound-feed`, the
   output's watch thread `sound-out`), and CPAL names its callback thread
   `cpal_wasapi_out`. Each timing row carries the split, and the log a table of
   each side's medians. Dispatch `calibrate.yml` once (`-f job=sound-parity
   -f count=5`) and write the split in the completion notes.
2. **Fix the largest share.** Candidates, to be confirmed by step 1:
   - the 200 ms `default_output_device()` poll in `system.rs`'s watch loop (a
     COM device enumeration each time), which could become an
     `IMMNotificationClient` registration on Windows. The `windows` crate is
     already in the tree through CPAL: check its license as ADR-0002 §8 says,
     and add no new crate if CPAL's own handles reach it. Write what Microsoft's
     pages say of the notification in `tools/platform-facts.ron` (ADR-0202);
   - a second conversion pass in the callback (`convert_impl.rs`);
   - a busy wait in `sys.rs`'s raised thread.

   Keep the other platforms' behaviour: Linux's and macOS's `old_new` cells
   must still pass.
3. **Calibrate.** Dispatch `calibrate.yml` with `count=20` on the branch, check
   the target, and set the limits again as Scope says, citing the run in
   `budget.ron`'s comments.

## Acceptance criteria

- [x] The completion notes give the Windows profile: each thread's share of
      the in-house backend's cycles, and quad-snd's total beside it, with the
      CI run.
- [ ] ~~On one 20-run calibration of the branch, `windows-in-house`
      `old-new:cpu_ms` has a median ratio of at most 2.0 on every job, and the
      `old-new:latency_ms`, `old-new:underruns`, device-loss and device-move
      cells pass on every job (run id in the notes).~~ (not done: moved to
      3377; the ratio was 2.271 to 3.429 over 18 jobs, the rest of the cells
      passed on each, and two jobs lost their runner to 3958's flake)
- [x] Linux's and macOS's `old_new` cells still pass on that calibration's
      runs, or on the branch's own CI.
- [x] `cargo xtask sound-parity budget --base origin/main` passes with the
      limits set again.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- The sound-out tests that exist (`crates/sound-out`, `system/rules.rs`) pass.
- A watch that moves to notifications keeps a test that a new default device
  still moves the stream, through the rules' pure `Verdict` functions.
- The profile: a test that its report names each thread it found, where the
  platform gives none, says so rather than reporting zero.

## Completion notes

**The profile** (step 1). `tools/sound-parity/capture.py` reads each of the
probe's threads' cycles on Windows (`process_threads`, `thread_split`), at the
`playing` and `played` lines where it reads the process's for `cpu_ms`; each
timing row carries them as `threads`, and the log prints each side's medians
(`thread_table`). Calibration run 49589962956, 5 runs, Windows' 45 old-new
pairs, medians in millions of cycles over the 3 s window:

| Thread | in-house | quad-snd |
| --- | --- | --- |
| `sound-feed` (the streams' decoding) | 47.1 (42 %) | |
| `cpal_wasapi_out` (the mix, the conversion) | 40.5 (36 %) | |
| the probe's own (`main`) | 18.9 (17 %) | 18.7 (45 %) |
| `sound-out` (the default-device watch) | 4.8 (4 %) | |
| quad-snd's own threads (`unnamed`) | | 23.3 (56 %) |
| total (`cpu_ms`) | 111.4 | 41.8 |

**What it showed, against the ticket.** The ticket put the Windows extra in what
only Windows runs. The profile put 78 % of the in-house cycles in the feeder and
the callback, the same code everywhere, and 4 % in the watch. The probe's own
measures say what those two do: the feeder decodes 6 s of Ogg in the window
(the new decoder takes 17.6 ms per 10 s of audio on the runner, quad-snd's
22.9), and quad-snd decoded its music whole before the window
(`native_music.rs`), so the window charges that decoding to the in-house side
alone. Neither the decoders' speed nor the mixer's was in scope, so the 2.0
target was out of reach here: 3377 charges quad-snd its music's decoding.

**The fix** (step 2). The watch asked `default_output_device()` and both
devices' ids every 200 ms, five COM calls a look, about 0.3 M cycles each. On
Windows CPAL registers an `IMMNotificationClient` for every stream on the
default device, refuses the stream's build where it can't, and ends the stream
with `StreamInvalidated` at a new default, which the watch builds again from
(read in cpal 0.18.2's `host/wasapi`); every move of the profile's 5 runs came
so, never by the poll. So the watch asks only for a stream on an endpoint itself
(`rules::looks_for_a_move`, `DEFAULT_TOLD`), and macOS and Linux look as they
did. `tools/platform-facts.ron`'s two Windows facts say so, with Microsoft's
pages for the notification.

**Calibration** (step 3), run 49612472171, 20 runs dispatched; the 18 Windows
jobs that finished all passed (the macOS ones were cancelled, the branch's own CI
is their check). The watch fell from 4.8 to 0.6 M cycles (1 %); the in-house
total was 99.2 against quad-snd's 34.9. `old-new:cpu_ms`'s median ratio was
2.271 to 3.429 (median 2.873): the 4 % is inside how far the runners move it
(2.131 to 4.254 over 2068's 117 jobs), so its limit stays at 5.32, as the
comment above it in `budget.ron` now says, and `performance`'s, a ratio of
the in-house side with itself, didn't move. Latency 0.108 to 0.240 of
quad-snd's (limit 0.35), no underrun, device loss heard after 15 to 32 ms and
each move after 15 to 32 ms, rebuilt on the system's word. Jobs 11 and 18
lost their runner in `Move the default endpoint while music streams`, the flake
3958's ledger lists (it lost runners on `main` and on 3942's branch too).

**Deviations.**

- The per-thread read is in the capture, not a probe mode (Q2): it needs no
  dependency for the example, and reads CPAL's thread by its name.
- The fix is in the watch only, the profile's one Windows-only share; the
  target moved to 3377 with the reason above.
- `calibrate.yml`'s job is `sound-parity` (Q1).
- **3942's clause:** 3942 isn't done on `main` (its PR #989 is open), so
  nothing here; its own text gives 3376 the `own` limit's recalibration after
  this fix. This calibration has no reference rows (3942's workload isn't on
  this branch): the fix only takes cycles away from the in-house side, so
  `own`'s limit holds, and 3377's calibration sets it again by 3942's rule
  if 3942 is done by then (#989 adds `calibrate_own`, an ignored test that
  works it out over a calibration's artifacts; it isn't on `main` yet).

Linux and macOS: their watch looks as before (`DEFAULT_TOLD` is false
there); the pull request's own `sound-parity` job holds their `old_new` cells.

Book: none, no public item changed: the backend's watch and the capture's
script are internal.
Skills: none, no schema, template, format or problem code changed.
Game: nothing to adopt, the change is inside `shuyi-sound-out`'s backend, and
the game plays quad-snd until game#1241.
Coordinated: 3942 (3942 lands first; this branch merges `main` after it; the
per-thread split lives in `Metered.play_once`, so its reference rows get it).
Coordinated: 3994 (#992 lands first; 3994's optional old probe writes against
`capture.py`'s per-thread split, `write_old_new` still printing `thread_table`).
Coordinated: 3996 (#992 lands first; 3996 merges `main` after it, touching only
`build`, the `use rules::{…}` line and a new platform fact in the files both change).
Coordinated: 2884, 4007, 3502, 3799, 3975, 3949, 4006, 2339, 4002, 3980 (told,
no overlap).
Follow-ups: 3377
