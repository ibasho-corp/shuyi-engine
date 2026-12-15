---
id: "3364"
title: "A sound gate limit rises only with two sightings and a ticket, checked on every PR"
type: infra
milestone: "Engine: in-house platform"
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-15
---

# 3364 — A sound gate limit rises only with two sightings and a ticket, checked on every PR

## Context

The retro of PRs #720–#830 (2026-12-04) found two linked problems in the
sound gate's budget, `tools/sound-parity/budget.ron`.

**The in-house backend on Windows costs 2 to 4 times quad-snd's CPU.**
`old_new` compares a new backend with the old one on the same platform and
the same workload (ticket 3031, ADR-0067). Its `windows-in-house` `cpu_ms`
ratio is:

- 2.52, 3.16 and 3.16 in 3031's three runs (`budget.ron`, the comment above
  `old_new`, about lines 293–302);
- 2.131 to 4.254 over 2068's 100 jobs and the 17 of CI run 46569272573
  (about lines 304–308).

The same backend on other platforms costs:

- on Linux, 0.487 to 0.636 of quad-snd's (ticket 3032, about lines 314–316);
- on macOS, 1.289 to 1.970 (ticket 3360, about lines 326–329).

The mixer, the decoders and the feeding worker are the same code everywhere.
So the Windows extra comes from what only Windows runs:

- CPAL's WASAPI stream with the device's default buffer: `FIXED_BUFFER` is
  Linux only (`crates/sound-out/src/system/rules.rs:14`);
- the raised thread (`crate::sys::raised::Raised`);
- the default-device watch, which asks `default_output_device()` every
  `WATCH` (200 ms, `crates/sound-out/src/system.rs:40`, about lines
  486–531).

Nothing has measured which of these it is. `budget.ron` says it is "a
little under 1 % of a core". quad-snd will be removed after 3084 and 3079.
From then on the in-house backend's cost is every Windows game's cost, the
game's included: game#1241 plans to play the game's sound on the in-house
backend. Search: `gh search code --repo ibasho-corp/visions-of-shuyi
'in-house-sound'` finds `tickets/open/1241-play-the-games-sound-on-the-engines-in-house-backend.md`,
`tickets/open/1348-…` and `docs/engine/pins.md`, at the game's pin
`81ff016f`.

**The limits only rise.** `budget.ron`'s rule (its header, lines 1–10, and
`tools/sound-parity/README.md` about line 287) says to change a limit only
"with new runs that justify it, written here, and raise `version`: never
to pass". It sets each limit from the worst ratio measured: 1 plus twice
its distance from 1 in `performance`, a quarter past it in `old_new`. So
every new worst raises the limit. Limits were raised by 2042, 2044, 2046 and 2068
(3032 and 3360 added a platform's first limits). In this window, 2068
(#765) raised six limits:

| Limit | Before | After |
| --- | --- | --- |
| `old_new` `windows-in-house` `cpu_ms` | 4.0 | 5.32 |
| `performance` `windows-in-house` `cpu_ms` | 1.15 | 1.40 |
| `performance` `windows-in-house` `latency_ms` | 1.25 | 1.66 |
| `performance` `browser-chromium` `cpu_ms` | 1.05 | 1.11 |
| `performance` `linux-native` `peak_kib` | 1.05 | 1.12 |
| `performance` `windows-in-house` `decode_ogg_ms` spread | 0.10 | 0.21 |

The `old_new` limit rose on two sightings, 4.093 (job 13 of CI run
42507044770) and 4.254 (run 13 of CI run 46569272573). Two of the
`performance` raises each came from a single failure (1.195 and 1.328).

No code reads the rule. `crates/xtask/src/sound_parity.rs` reads
`budget.version` only to stamp the matrix (about line 415). A PR may raise
any limit, with or without a new `version` or a run named, and every gate
still passes.

This is not a fix of a bug: no done ticket has dealt with the
in-house backend's CPU on Windows (`grep -rln 'cpu_ms' tickets/done`
finds only the calibration tickets above).

## Nick input

None.

## Scope

**In:**

- **Where the cycles go.** A profile of the in-house backend on Windows
  against quad-snd: the same probe workload (`crates/app/examples/sound_probe.rs`,
  `cpu_ms` about line 512), split by thread:
  - the device's callback;
  - the feeding worker;
  - the output's watch thread.

  The profile runs on Windows CI (the `sound-parity-windows` job, or one
  dispatch of `calibrate.yml`), never by a local mutation or a long run on
  Nick's machine.
- **The fix the profile points to**, in `crates/sound-out/src/system.rs` or
  `crates/sound-out/src/sys.rs`. For example, the watch could learn of a
  new default device from WASAPI's notification rather than asking every
  200 ms, or the callback could stop converting in a second pass. It must
  keep:
  - latency inside `old_new`'s `latency_ms` limit (0.35 of quad-snd's);
  - device loss inside `device_loss_ms` (1,000 ms);
  - no underrun (`old-new:underruns`).
- **The target:** the `windows-in-house` `old_new` `cpu_ms` median ratio
  is at most 2.0 on every job of one 20-run calibration (macOS's worst is
  1.970). Its limit is then set again by the rule from those runs: a
  lowered limit needs no record.
- **The rule, in code.** A `raises` list in `budget.ron`. Each entry says
  which number rose (its path, for example
  `old_new.windows-in-house.cpu_ms.max_ratio`), from what, to what, the CI
  runs that saw it over the old number (at least two distinct run ids, or
  two jobs of one calibration run), and the ticket that raised it.
  `cargo xtask sound-parity budget --base <rev>` compares `budget.ron`
  with the base's. It fails when a number the gate reads loosens without
  two things: a higher `version`, and an entry in `raises` matching that
  number's path and values, naming two sightings and a ticket that exists
  in `tickets/`. "Loosens" means:
  - a ceiling goes up: every `max_ratio`, `max_spread`, `max_share`,
    `max_held_frames` and `device_loss_ms`, and the correctness tolerances
    (`timing_ms`, `level_db`, `silent_peak`, `silent_tone`, `exact_peak`,
    `decoded_peak`, `repeat_db`);
  - a floor goes down: `min_slowdown`, `marker_correlation`;
  - a limit is removed: its entry has `to: None`.

  A number that tightens, or a new platform's first limits, needs no
  entry.
- **On every PR:** the check runs in CI's `tickets` job beside the sound
  footprint step (`.github/workflows/ci.yml` about line 1884), and as a
  `--fast` gate beside `sound footprint` (`crates/xtask/src/gates.rs`
  about line 329), with the base as CI gives it.
- **This window's raises written down:** `raises` entries for 2068's six
  numbers, with the runs `budget.ron`'s comments already name. Then `main`'s file passes against its own parent.
- **Docs:** `tools/sound-parity/README.md` (about line 287) and the
  header comment of `budget.ron` say what the check reads.

**Out (do not do):**

- Raising latency or the ring's size to save cycles. Latency's limits
  stay as they are.
- Making the in-house backend the default (3084) or removing quad-snd
  (3079). This ticket doesn't block either.
- The mixer's own speed (`mixer` `max_share`) and the decoders'. They are
  the same code on every platform and measured equal.
- A FLAC or MP3 seek (3806), and the limiter and resampling measures
  (3239).
- The game's backend switch (game#1241).

**3942 (open):** its `own` section is a new field of `Budget`, which the
`raises` check's flattening must give a direction before it compiles; 3942
says so. Its `windows-in-house` `own` `cpu_ms` limit after the CPU fix is
3376's and 3942's (their clause).

**Estimated size:** about 1,400 lines: code 600 (the `budget` check and
its diff of two `Budget`s 300, the CPU fix 200, CI and gate wiring 100),
tests 600, docs and data 200.

**Split:** past 900 lines, split off the CPU work (steps 1–3 and their
acceptance boxes) into a new ticket that this one's `raises` check then
holds.

## Implementation steps

1. **Profile on CI.** Add a `--profile` mode to `sound_probe`, or an
   optional metric. It reports each thread's cycles
   (`QueryThreadCycleTime` on Windows, beside the process's
   `QueryProcessCycleTime`), keyed by the thread's name: `sound-feed`,
   the output's watch thread, and CPAL's callback thread through the first
   callback's `GetCurrentThread`. Dispatch `calibrate.yml` once
   (`-f job=sound-parity-windows -f count=5`) and write the split in the
   completion notes.
2. **Fix the largest share.** Some candidates, to be confirmed by step 1:
   - the 200 ms `default_output_device()` poll in `system.rs`'s watch loop
     (a COM device enumeration each time), which could become an
     `IMMNotificationClient` registration on Windows (the `windows` crate is
     already in the tree through CPAL; check its license as ADR-0002 §8
     says, and add no new crate if CPAL's own handles reach it);
   - a second conversion pass in the callback (`convert_impl.rs`);
   - a busy wait in `sys.rs`'s raised thread.

   Keep the other platforms' behaviour (Linux's and macOS's `old_new`
   cells must still pass).
3. **Calibrate.** Dispatch `calibrate.yml` with `count=20` on the branch,
   check the target, and set `old_new` `windows-in-house` `cpu_ms` (and
   `performance` `windows-in-house` `cpu_ms`, if it moved) again by the
   rule, citing the run.
4. **`raises` in `Budget`** (`crates/xtask/src/sound_parity.rs` about line
   77): `raises: Vec<Raise>` with `#[serde(default)]`, and
   `Raise { path: String, from: f64, to: Option<f64>, sightings: Vec<String>, ticket: String }`.
   `to: None` is a limit removed, which has no value to rise to.
   `sightings` are `"<run id>"` or `"<run id>/<job index>"`.
5. **`cargo xtask sound-parity budget --base <rev>`** in a new
   `crates/xtask/src/sound_parity/budget.rs`. It reads the base's file
   with `git show <rev>:tools/sound-parity/budget.ron`, flattens both
   `Budget`s into `path → (value, direction)` with one function that
   matches every field (so a new field without a direction fails to
   compile, not to check), and compares them as Scope says. With no base
   file it passes.
6. **Wire it in** as Scope says: the CI step, and the `--fast` gate with
   `Filter::Always`, running `--base origin/main` locally.
7. **Write the past raises** into `budget.ron`'s `raises`, raise `version`
   to 12, and update the two docs.

## Acceptance criteria

- [ ] ~~The completion notes give the Windows profile: each thread's share
      of the in-house backend's cycles, and quad-snd's total beside it,
      with the CI run.~~ (not done: moved to 3376)
- [ ] ~~On one 20-run calibration of the branch, `windows-in-house`
      `old-new:cpu_ms` has a median ratio of at most 2.0 on every job, and
      the `old-new:latency_ms`, `old-new:underruns` and device-loss cells
      pass on every job (run id in the notes).~~ (not done: moved to 3376)
- [ ] ~~Linux's and macOS's `old_new` cells still pass on that calibration's
      runs, or on the branch's own CI.~~ (not done: moved to 3376)
- [x] `cargo xtask sound-parity budget --base <rev>` fails a copy of
      `budget.ron` that:
      - raises any one ceiling (one case for each section: `performance`,
        `decoders`, `mixer`, `mixer_memory`, `old_new`, `device_loss_ms`,
        `correctness`);
      - lowers a floor (`min_slowdown`, `marker_correlation`);
      - removes a limit;

      each with no matching `raises` entry. It also fails an entry with
      one sighting, one naming a ticket that isn't in `tickets/`, and a
      raise without a higher `version`.
- [x] It passes a tightened limit, a new platform's first limits, and a
      raise with a matching entry of two sightings, a known ticket and a
      higher `version`. The same goes for a removed limit whose entry has
      `to: None`.
- [x] `main`'s `budget.ron`, with this window's raises written in
      `raises`, passes against its parent.
- [x] The check runs in CI's `tickets` job on every PR, and as a `--fast`
      gate.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the `budget` diff over two in-memory `Budget`s:
  - one case for each section and direction in the Acceptance list;
  - the `raises` matching: path, values, sightings, ticket, `version`;
  - a base with no file.
- Unit: the flattening names every field of `Budget`. A test builds a
  `Budget` with every limit set and checks the paths' count against the
  fields', so a field added later must get a direction.
- Integration: `the_real_budget_passes_against_its_parent`, reading
  `git show HEAD^:tools/sound-parity/budget.ron`. If there is no parent,
  it skips with a message, as `real_repo_*` tests do.
- The CPU change: the sound-out tests that exist (`crates/sound-out`,
  `system/rules.rs`) pass. A watch that moves to notifications keeps a
  test that a new default device still moves the stream, through the
  rules' pure `Verdict` functions.

## Completion notes

**Split at the ticket's own valve.** The `raises` check alone measured 764
counted lines (`cargo xtask pr-size`, before the ticket moves), and the CPU
half (the probe's per-thread cycles, the fix, two Windows calibrations) is
about 500 more, past the **Split** line's 900. No CPU code was written: steps
1–3 and their three acceptance boxes moved, as text, to **3376** ("The
in-house sound on Windows costs at most twice quad-snd's CPU"), whose limits
this check now holds. The title and heading dropped the CPU half.

What was done:

- `crates/xtask/src/sound_parity/budget.rs`: `cargo xtask sound-parity
  budget --base <rev>` reads the working tree's `budget.ron` and the one
  where `HEAD` left `<rev>` (`pr_base::pr_base`, so a branch behind
  `origin/main` isn't failed for `main`'s own changes), flattens both into
  `path → (value, direction)` and fails each number that loosens without a
  `raises` entry of its path, `from` and `to`, with two sightings and a
  ticket in `tickets/open` or `tickets/done`, and a loosening with no higher
  `version`. `flatten` takes every struct apart with no `..`, so a field
  added to `Budget`, `Tolerance`, `Limit`, `DecoderLimit`, `MixerLimit` or
  `MixerMemory` doesn't compile until it has a direction.
- `Budget` gains `raises: Vec<Raise>` (`#[serde(default)]`), and
  `budget.ron` its six entries for 2068's raises (#765), `version` 12, and a
  header saying what the check reads. `tools/sound-parity/README.md` says it
  too, and `crates/xtask/src/usage.txt` has the command.
- Wired in: a step of CI's `tickets` job (`--base HEAD^1`, after the sound
  footprint step), and the `--fast` gate `sound budget` (`Filter::Always`,
  `--base origin/main`) with its row in the `run-gates` skill and its line
  in `reference/tickets.md`. `footprint.ron` takes all of it out on giving
  up (ADR-0068).
- Tests (`budget/tests.rs`): one loosening per flattened path (25, every
  section, ceiling, floor and removal), each failing without its entry and
  passing with it and a higher `version`; the matching of path and values;
  one sighting, the same run twice, a run and one of its jobs, a malformed
  sighting, an unknown ticket; no higher `version`; tightening, a new
  platform and a new `pulse_latency_ms` value passing; no base; and
  `the_real_budget_passes_against_its_parent`. The flattening test lists the
  fixture's 25 paths and requires a loosening case for each.

Deviations:

- **Directions for fields the ticket didn't list** (settled by agent, in
  `budget.rs`): `device_move_ms` (3365, added after the ticket was written)
  is a ceiling like `device_loss_ms`; a `slows: true` going `false` loosens
  (a floor: the injected slowdown stops being held); a `pulse_latency_ms`
  value removed loosens and one added doesn't; a platform's `Captured` or
  `NewBackend` turned `Blocked` loosens (`platforms.<p>.mandatory`, a floor).
- **Historical entries stay as seen.** The check reads an entry only for a
  number its PR loosens, so the six written after the fact keep their real
  sightings: four of 2068's raises had one (`performance`'s
  `windows-in-house` `cpu_ms`, `latency_ms` and `decode_ogg_ms` spread, and
  `browser-chromium` `cpu_ms`). They would fail today's rule.
- **Two sightings** count as two run ids, or two job indexes of one run; a
  run named alone and a job of it are one.
- The ticket named `gates.rs` "about line 329" and `ci.yml` "about line
  1884": they had moved to about 416 and 2084; same places.

Notes for Nick: none needed; a sound gate limit can no longer be raised in
a PR without the runs that saw it and a ticket that says why.

Handoffs: 3942 (open) now says its `own` section must get directions in
`flatten` and that its first limits need no entry, and has an *Either
order* clause with 3376 for its Windows `own` `cpu_ms`. 3079 (parked) now
says its removal commit writes a `to: None` entry for each number it
removes.

Coordinated: 3942 (whichever merges second takes `version` 13 and merges the other's `Budget` fields; if #985 is first, 3942 gives its `own` section directions in `flatten`, all ceilings, and writes a `raises` entry for any browser `peak_kib` limit it raises; Windows' `own` `cpu_ms` after the CPU fix is 3376's clause)
Coordinated: 4007 (#985 lands first; 4007's "no bpy" gate updates footprint.ron's quoted fast-set test lists at its merge of main)
Coordinated: 3980, 3502 (gates.rs, ci.yml and the run-gates table in separate hunks; the second to land keeps both, and whoever passes SKILL.md's 8,000-byte cap moves prose to a reference file, no cap raise)
Coordinated: 3799, 3991 (ci.yml, gates.rs and footprint.ron in separate hunks; the second to land keeps both)
Coordinated: 3974, 3975, 3949, 2184, 4006, 2525, 4002 (told; no overlap answered)

Game: nothing to adopt, the check is the engine's own gate over its sound
budget; game#1241's concern, the Windows CPU, is 3376's.

Book: none, `xtask` and `budget.ron` are not public: no item a game uses
changed.

Skills: none, no schema, template, format or problem code of the pack
changed.

No break: `xtask` is not published, and no public item changed.

Follow-ups: 3376
