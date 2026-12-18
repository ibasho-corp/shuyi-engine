---
id: "4223"
title: "The in-house sound's dry-ring test runs its ring dry on every run, on a slow machine too"
type: bug
milestone: "Engine: in-house platform"
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: in-progress
blocked_by: []
nick_input: none
completed:
---

# 4223 — The in-house sound's dry-ring test runs its ring dry on every run, on a slow machine too

## Context

`audio::in_house::tests::a_track_run_dry_by_a_burst_of_the_mix_is_heard_again`
(`crates/app/src/audio/in_house/tests.rs`, ticket 3365) pulls a third of a
second of the mix at once, so that the track's ring runs dry, and checks
the track is heard again. Its last assert checks the case is the one meant:
some feeder counted underrun frames. Now and then none did, and the test
panics with "the burst ran its ring dry: the case is the one meant":

- `sound-parity / sound-macos (macos-15-intel)`, step `The output and the
  backend, on this architecture`: `main` run 49006521848 (2026-12-12),
  PR runs 49610639253, 49738274157 and 49939184286 (2026-12-15 to 17);
- `test (windows-latest)`, now the leg `test (windows-latest, 1/2)`: PR
  runs 49393860223 and 49650371500 (2026-12-14 and 15);
- `sound-parity / sound-parity-windows`: PR run 49198236046 (2026-12-14),
  and run 1 of calibration 50160650942 (2026-12-17, 4045's notes).

Each PR run passed on a plain re-run (`flaky sightings` over CI's runs of
2026-12-03 to 17, 3958).

The pull is one call (`left(&mut side, 64 * 256)`), while the track's
feeder fills its ring on its own thread: when the feeder keeps ahead of
that pull (a burst that lands as the feeder wakes, or a machine whose
feeder ran first), the ring never runs dry, and the test's case wasn't
played. Its assert says so, as it should: the case is timing-dependent.

`tools/flaky.ron` lists the test in the three jobs, naming this ticket
(3958): four entries, as the Windows test job is listed under its old
name and its leg's.

## Nick input

None.

## Scope

**In:**
- The test makes its ring run dry on every run: a burst sized from the
  ring's capacity read from the backend (not a constant), or the feeder
  held while the burst pulls, whichever the backend's test hooks allow
  without a new public item.
- The same check over the other in-house tests that count on a feeder
  falling behind or keeping ahead (`grep -n "underrun_frames\|sleep"
  crates/app/src/audio/in_house/tests.rs`): each one's case made
  deterministic, or a line in the completion notes saying why it already
  is.
- Remove the test's four entries from `tools/flaky.ron`.

**Out (do not do):**
- Changing how the in-house backend feeds a track (the test is wrong, not
  the backend, unless step 1 shows otherwise: then write a ticket).
- A retry inside the test.

## Implementation steps

1. Read how a track's ring is filled (`feedings`, the feeder's thread)
   and how big it is, and find why a 16,384-frame pull leaves no underrun
   on some runs.
2. Make the burst exceed what the ring can hold however fast the feeder
   runs, or hold the feeder for the pull; keep the test's other asserts.
3. Run the test 200 times in a row (`cargo test -p shuyi-app --lib
   a_track_run_dry -- --test-threads 1` in a loop), and once more with the
   machine loaded (a parallel `cargo build`), with no failure.
4. Calibrate `sound-parity` once (`calibrate.yml`, 20 runs) and name the
   run in the notes.
5. Remove the four entries from `tools/flaky.ron`.

## Progress

- Steps 1–3 and 5: cause found (the test thread off its core mid-burst
  while the worker refills), the feeder held for the burst, 200 runs
  plain and 200 loaded pass, the four entries gone. Next: gates, push,
  calibration.

## Acceptance criteria

- [ ] The test runs its ring dry on every run: 200 local runs and a
      20-run calibration with no failure of it (links in the notes).
- [ ] `tools/flaky.ron` has no entry naming 4223.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the changed test, 200 runs in a row.
- Integration: the calibration run.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
