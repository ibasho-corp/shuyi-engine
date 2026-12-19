---
id: "4223"
title: "The in-house sound's dry-ring test runs its ring dry on every run, on a slow machine too"
type: bug
milestone: "Engine: in-house platform"
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-18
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

## Acceptance criteria

- [x] The test runs its ring dry on every run: 200 local runs and a
      20-run calibration with no failure of it (links in the notes).
- [x] `tools/flaky.ron` has no entry naming 4223.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the changed test, 200 runs in a row.
- Integration: the calibration run.

## Completion notes

**What was done.** Step 1 found the case lost to the scheduler, not to a
slow mix: the burst's 16,384 frames mix in 1.1 to 1.6 ms in a debug
build here, and the ring holds 4,096 of the track's 15,053. Each turn of
the worker (every 10 ms, above the game's thread on Windows) tops the
whole ring up, so a test thread taken off its core mid-burst for about
three turns leaves no underrun. Reproduced by pinning the old test to
one core shared with two busy loops: 9 and 1 failures in two runs of 200
(none in 200 runs on a quiet machine, or loaded by a parallel build).

The test now holds the feeder for the burst: it holds the worker's list
of feedings, whose turn skips a list it can't lock (`Feedings::step`'s
`try_lock`), sizes the burst at four times the ring's capacity read from
the feeding, and checks the stall right after it, under the hold. No new
item, and the backend is unchanged. Its other asserts (heard at first,
heard again, its voice playing on) stay.

Runs, all of the test alone, `--test-threads 1`: 200 in a row with no
failure; 200 during a parallel `cargo build --workspace`, no failure;
200 on the crowded core that failed the old test, no failure.
Calibration of `sound-parity`, 20 runs: run 50374931308
(https://github.com/ibasho-corp/shuyi-engine/actions/runs/50374931308).
The test passed in all 20 runs of `sound-parity-windows` and all 20 of
`sound-parity` on Linux, and failed nowhere. Three Windows runs (10, 16,
20) failed later, after the test, at `A second render endpoint`:
Scream's download from GitHub was refused, which is 3590's. Three Linux
runs (8, 12, 13) failed later at `The gate`, on `linux-in-house
old-new:latency_ms`, which is 3385's. The
calibration doesn't run `sound-macos` (it needs the `ports` input), and
its macOS leg of the sightings, `macos-15-intel`, is gone since 3359:
the test runs on macOS in that job alone, on Apple silicon.

**The other in-house tests that count on a feeder** (`grep -n
"underrun_frames\|sleep"`, and every test that plays a track): already
deterministic, each for one of three reasons.
- Its track fits the first fill, which `start_stream` makes on the
  game's thread before the play is sent: `a_track_streams_from_the_ring_with_its_first_frames_ready`, `playing_a_track_again_starts_it_over_alone`, the play once of `a_tracks_region_is_heard_through_the_mix_and_a_play_once_plays_through`, and both `the_musics_clock_waits_*`
  (4,000 frames against a 4,096-frame ring).
- It drops the silence a late worker leaves, which loses and repeats no
  frame: `a_looped_track_comes_round_on_the_exact_frame` and the loop of
  `a_tracks_region_is_heard_through_the_mix_and_a_play_once_plays_through`.
- It waits for what it looks for (`until`, 20 s): `a_stopped_track_gives_its_stream_back_and_a_new_one_can_start`, `a_flac_and_an_mp3_track_play_through_the_ring_and_loop`, and Windows' half of `the_feeder_says_whether_its_thread_was_raised`. Its other half sleeps 50 ms and
  checks the thread was not raised, which nothing raises there.
`a_feeding_keeps_its_lowest_margin_and_its_stalls` steps a feeding by
hand, with no worker.

**Deviations.** `tools/flaky.ron` had four entries naming 4223, not
three: the Windows test job under its old name and its leg's. All four
are gone, with the comments above them; the ticket's text says four.

Guard: the stall is checked under the held feeder, right after the
burst, so a change that lets a ring fill during a mix the test holds
(the worker's turn waiting on the list's lock, or filling from elsewhere)
fails it on every run, not one in a hundred; the class's other members
are deterministic as listed above.
Book: none, a test's change: no public item, format or behaviour moved.
Skills: none, no schema, template, format or problem code changed.
No break.
Coordinated: 3385 (#1047 and this PR each delete adjacent entries of `tools/flaky.ron`; #1047 lands first, and this one keeps both deletions; the sound gate's opening comment stays, as `sound-parity/footprint.ron` bounds its Cut with it)
Coordinated: 4224 (#1048 deletes its cells between this ticket's; the second to land keeps both deletions)
Coordinated: 4226 (#1049 changes other entries of `tools/flaky.ron`; the second to land keeps both changes)
Coordinated: 4231 (it removes its own entry of `tools/flaky.ron`; the second to land keeps both sets of deletions)
Coordinated: 4228 (it adds its entry to `tools/flaky.ron` between the sound gate's two bounding comments, both kept; the second to land keeps the other's change)
Follow-ups: none
