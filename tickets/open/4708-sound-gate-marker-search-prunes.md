---
id: "4708"
title: "The sound gate's marker search leaves an offset as soon as it can't win, and a test signal is made alone"
type: infra
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4708 — The sound gate's marker search leaves an offset that can't win

## Context

From the audit of 2026-12-22, where two auditors found it apart. The sound
gate (`cargo xtask sound-parity gate`, ADR-0066) finds a marker of white
noise in each recording to place it in time.

**The search, read from the code.** `align`
(`crates/xtask/src/sound_parity/compare.rs:179`) tries each of up to 4,097
offsets around the first sound. For each it runs `correlation` over the
marker's 4,410 frames on both channels, and sums the marker's own energy
again each time. That is 4,097 × 4,410 × 2 = 36 million steps a call, each
of three `f64` multiplies, and it never stops early. xtask is a member of
the workspace, so it is built at opt-level 0: the root `Cargo.toml` raises
the level of dependencies alone.

**How often.** `scenarios.ron` has 17 recorded scenarios with a marker, in
two runs each. `check` aligns each recording once and `repeat_difference`
both again (68), and the seven faults align up to three times each (about
20). So about 88 calls a platform and 350 for the four: about 12.7 billion
steps.

**What it costs isn't measured.** CI's step *The gate* took 1.6 minutes
(one run, 51211440969). xtask's `sound_parity` tests, which align about 49
times, took 35 s in all in an earlier measurement on macOS. That `align` is
most of either is arithmetic, not a profile: step 1 settles it.

**The signals.** `corpus::sources()` (`corpus.rs:129`) makes all 12 test
signals, about 31 seconds of audio, each time. `oracle_samples`
(`sound_parity.rs:812`), `ogg_problems` (`decoders.rs:116`),
`mixer::signal` (`mixer.rs:62`), and `signal` and `oracle` in the tests
each call it to use one.

It matters only to pull requests that run the sound gate, where the gate is
on the longest chain, and to every run of xtask's tests.

## Nick input

None.

## Scope

**In:**
- **An exact early exit in `align`.** The answer, and the error's two
  correlations, stay what they are today for every recording.
  - The marker's energy is summed once. The recording's energy over any
    window comes from running sums of squares, one `i64` array a channel.
  - The products are summed in `i64`. Every sum stays far under 2^53
    (4,410 × 32,768² is 4.7 × 10^12), so the `f64` made from it is exact
    and the correlations equal today's.
  - Offsets are tried outward from the first loud frame, as the true one is
    nearly always there. After each block of 256 frames, an offset is left
    when its sum so far plus the most the rest can add can't reach the best
    `l + r`. The most the rest can add is the Cauchy-Schwarz bound, the
    square root of the two remaining energies' product.
  - Ties keep today's rule: the lowest offset with the greatest `l + r`
    wins, whatever the order of trial.
- **`corpus::source(name) -> Option<Signal>`** makes one signal.
  `sources()` maps it over the names, and the five callers above use it.
- **The time**, before and after, in the notes.

**Out (do not do):**
- Stopping at the first offset past `marker_correlation`. A recording that
  was resampled can pass one frame beside the best, and `Waveform` checks
  would then compare the wrong frames.
- The gate's shape, its scenarios and how many recordings it makes. (4222, done, left 50
  recordings where there were 144, and an optimized judge: the gate takes 5 seconds. The
  recorders judge their own unoptimized, 10 seconds in the browser.)
- A higher opt-level for xtask: it would slow every build of it. Note the
  step's time with it, if step 1 finds the time elsewhere.
- Any change to a limit in `budget.ron`.

**Estimated size:** about 280 lines (code 140, tests 130, docs 10).

## Implementation steps

1. **Prove it first.** Download the `sound-parity` artifact of a CI run
   (`gh run download <id> -n sound-parity`), make the corpus and its oracle
   on Linux (`cargo xtask sound-parity corpus --out <dir> --oracle`, which
   needs `vorbis-tools`), and time `gate` with the time in `align`, in
   `sources` and in the mixer's cells printed apart. If `align` and
   `sources` are under 30 % of the step together, do the corpus part alone,
   write what the profile showed, and retitle the ticket.
2. Move today's `align` into the tests as `plain_align`, the reference.
3. `align` as the Scope says, in small functions: the running sums, one
   offset's sum with its bound, the order of trial. Add a small margin to
   the bound for the rounding of its square root, so it never drops a tie.
4. `corpus::source` and its callers.
5. Time the gate again on the same artifact, and compare the two
   `matrix.json` files byte for byte.

## Acceptance criteria

- [ ] Step 1's times are in the notes: the whole step, `align`, `sources`.
- [ ] `matrix.json` from one stored artifact is byte-identical before and after.
- [ ] On that artifact the steps in `align` fall at least 8 times (a counter in a test build, or the measured time), and the notes give the gate's seconds before and after.
- [ ] The pinned message of `the_ogg_marker_with_its_first_pass_faded_is_ci_s_0_948_and_a_pass_of_silence_keeps_it` (0.948 and 0.951) is unchanged.
- [ ] **What keeps it:** a unit test counts the frames `align` reads on a clean recording and fails past an eighth of the full search's.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: `align` equals `plain_align` (the offset, or the error's text)
  over generated recordings: a pad of 0 to 5,000 frames, a gain, a fade of
  the first frames, noise laid over, the six faults of `Fault`, a recording
  shorter than the marker, and silence. Keep the cases few enough that the
  plain search stays under two seconds.
- Unit: two offsets that tie give the lower one.
- Unit: `source(name)` equals `sources()`' entry for each name.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line.)*
