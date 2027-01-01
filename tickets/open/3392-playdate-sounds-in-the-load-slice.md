---
id: "3392"
title: "The Playdate loads a game's sounds a slice a callback, as it loads the game, and its run report counts them"
type: bug
milestone: "Engine: Playdate"
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3392 — The Playdate loads a game's sounds a slice a callback, as it loads the game, and its run report counts them

> **After 0.2.0 and 0.3.0** (Nick, 2026-12-30, `docs/decisions.md`, D-2026-12-30.4): the Playdate ships later than the releases lined up so far. No game asks for this ticket; if one does, the request is questioned first (D-2026-12-30.5).

## Context

Found by the audit of 2026-12-22, by reading the code. No stall has been
seen on a device, and nobody has timed a sound's load there.

The Playdate ends a game whose update callback takes 10 seconds. **3097
fixed this for a game's load** (ADR-0097): the load runs in steps, a second
of them a callback (`load_slice_ms` in `targets/playdate.ron`). It covered
the load the game writes, and not the one the backend does itself:

- `Driver::after_frame` (`crates/playdate/src/driver.rs:287-293`) calls
  `Playdate::start` in the callback in which the load ended.
- That calls `audio::player` (`crates/playdate/src/audio.rs:424`), which runs
  `Player::load` to its end with `ready_now`: one `sample_load` for each
  file of each cue, with no slice, after a load slice of up to a second.

A game can't split it, because the player belongs to the platform. The time
grows with the number of sounds. As an example only, 120 files at an assumed
80 ms each would be 9.6 s in one callback.

**The run report hides it.** `Driver::update` reads `ended` before
`after_frame`, so no line counts the sounds. "First frame of the game shown"
is too early by all of it, as the screen changes only when the callback
returns.

A smaller fault beside it: a file that isn't in the `.pdx` isn't remembered,
so each cue that names it opens it again.

## Nick input

None.

## Scope

**In:**

- The backend's sounds load over as many callbacks as they need, each held
  to the profile's slice, from the callback after the one that finished the
  game's load. The game's first picture shows at once.
- While they load, `App::frame` isn't called: the game steps nothing, so no
  sound or music it asks for is lost (`PlayerDevice::play` drops what comes
  before the player). Its clock doesn't jump, since `App` restarts it at
  the end of a load.
- The system's events (lock, menu, terminate) are heard meanwhile, as now
  through `Driver::event`.
- The run report gets a line for the sounds.

**Out (do not do):**

- `Player::load` and the `Backend` trait: nothing changes in
  `shuyi-platform`.
- A progress bar for the sounds.
- Timing it on a real device (3011 does it).
- Voice clips (3078).
- Keeping the buttons pressed while the sounds load. They are dropped, as
  under the loading card.

## Implementation steps

1. **The test first** (`crates/playdate/src/driver/tests.rs`, beside
   `a_load_in_steps_runs_over_several_callbacks_each_within_the_slice`).
   `FakeSdk::sample_load` (`fake.rs:598`) gains a time it moves the fake
   clock by, 0 unless a test sets it. With 100 ms a sample and 30 sounds, no
   callback may take more than the slice and one sample. On `main` one takes
   3 seconds.
2. **`Speaker`** (`audio.rs`): `loaded` becomes `BTreeMap<String,
   Option<S::Sample>>`, so a missing file is remembered. `load_sound_file`
   reads it, with the same error text.
3. **`Speaker::preload(&mut self, files: &mut Vec<String>, until_us:
   Option<u64>) -> usize`**: loads from `files` into `loaded`, taking each
   out, reading `S::clock_us` after each, until the time is reached. At
   least one a call. `None`, a profile with no slice, loads them all.
4. **`Playdate::load_sounds(game) -> bool`** (`backend.rs`): the first call
   lists the manifest's distinct files. Each call preloads one slice
   (`load_slice_us`) and answers whether none is left. `Playdate::start`
   stays as it is: its `Player::load` then finds every file in `loaded`. A
   caller that never calls `load_sounds` gets today's behaviour.
5. **`Driver`:** `update`, with a game and not `started`, calls
   `load_sounds` in place of `App::frame`, then `start` once it answers
   true. A game whose manifest names no sound starts in the callback that
   loaded it, as today. `event` needs no change but must not start a game
   whose sounds aren't in: give `after_frame` that check.
6. **The report** (`report.rs`, `Driver::report`): `Sounds loaded in N ms (n
   files, m callbacks)`, summed over the callbacks. "First frame of the game
   shown" is now true as it stands, since the callback that shows it loads
   no sounds. Fix the tests that count callbacks or clock reads
   (`with_the_report_off_nothing_is_measured_or_said`,
   `report_lines_on_the_fake`).
7. **Docs:** `docs/targets/playdate.md`, the paragraph on the 10 seconds
   (about lines 40-53) and the report's example (about lines 144-157). No
   ADR: ADR-0097's rule is unchanged, and now covers the backend's own
   load.

## Acceptance criteria

- [ ] **Guard:** step 1's test: with 30 sounds at 100 ms each, every callback
      from the first to the game's first step stays within the slice plus
      one sample, and all 30 sounds play.
- [ ] A title that starts its music on its first frame is heard, with 30
      sounds still to load when the game's load ends.
- [ ] A lock, an unlock and a terminate while sounds load are heard by the
      game (it saves), and the sounds still finish loading after the unlock.
- [ ] A file missing from the `.pdx` that two cues name is opened once, and
      warned of for each cue as today.
- [ ] The report has the sounds' line, and its time is in no other line.
- [ ] A game with no sounds starts in the same callback as before.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`audio/tests.rs`): `preload` with a time, without one, with a
  missing file and with a shared one.
- Integration (`driver/tests.rs`): the slice, the first frame's music, the
  events while loading, the report's line.

## Completion notes

*(Filled in by the session that completes the ticket: a `Guard:` line, a
`Behaviour:` line for shuyi-playdate (the sounds load over several
callbacks, and the report gains a line), `Follow-ups:`.)*
