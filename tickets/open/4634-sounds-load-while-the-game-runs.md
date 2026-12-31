---
id: "4634"
title: "The sound bank loads in the background: the game steps, draws and takes input from its first frame, on every platform"
type: feature
milestone: After MVP
tier: 0
model: opus-5.6 / gpt-6.2-sol
effort: high
status: in-progress
blocked_by: ["4173", "4174"]
nick_input: none
completed:
---

# 4634 — The sound bank loads in the background: the game steps, draws and takes input from its first frame, on every platform

## Context

A request from a game on the engine.

1. **The game ticket:** game#1614. It is not a blocker of this one.
2. **The job in one sentence:** the title answers the first key press,
   however many sounds the game has.
3. **No friction review:** found by reading. The game's manifest makes 40
   loads, and its decoded sounds take 23 MB. Nobody has timed the wait yet,
   so step 1 does.
4. **The generic shape:** `run` (`crates/app/src/lib.rs`) awaits
   `platform.start(..)` after the first frame, and `Player::load`
   (`crates/platform/src/audio/player.rs`) loads every sound of the
   manifest, one after another, before the loop goes on. Until then the
   game steps nothing.
   - 4173 makes the web ask the browser about all files at once and shows
     the last frame meanwhile. The game still steps nothing.
   - 4174 lets a sound whose bytes come late load during play, two files a
     frame, and says what a cue asked for too early does.

   What is left is this ticket: no wait at all, for files that are there.
5. **An example from another genre:** a rhythm game with 300 samples, or a
   platformer opened from a slow disk.

## Nick input

None.

## Scope

**In:**
- **Start returns at once** on the desktop and the web. The bank loads
  while `App` runs its frames.
- **Off the frame where the platform can:** on the desktop one worker
  thread reads and decodes, and hands over ready sounds. On the web, with
  no threads, a file is decoded in slices, so no frame spends more than
  about 4 ms on it (*Tunable*).
- **A cue asked for before its sound is ready** follows 4174's rule: a
  one-shot plays nothing and never late; a sound started with a handle
  starts when it is ready, unless it was stopped meanwhile. A file that
  fails gives its one warning.
- **Order:** the sounds a screen has asked for come first, then the
  menu's own sounds, then the manifest's order.
- **An ADR** amending ADR-0128 §2 (sound effects decoded at start): they
  are still decoded once and kept, but not before the first frame.
- Tests and captures stay the same from run to run: the harness and a
  capture run load the bank before their first step, as today.
- **Either order with 4618** (an effect's file decoded once): if 4618 is
  done, a slice or the worker decodes through the mixer's own decoder; if
  not, nothing to do (4618 changes what one load does, not when it runs).
- **Either order with 4635:** if 4635 is done, a cue that streams is never
  in the bank; if not, nothing to do (4635 leaves it out of the bank).
- A `Behaviour:` line. If `Backend` changes, a default keeps other
  backends as they are: no break to the public API. No dependency. The
  game's PR that moves the pin follows this one.

**Out (do not do):**
- Asking the browser about several files at once: 4173 does it.
- Sounds whose bytes haven't arrived: 4174 does it.
- Playing long loops from a stream: 4635.
- Music and voice clips, which are opened when played.
- The Playdate: its sounds are read by its own player.
- A bar or a card that shows the sounds' progress.

**Estimated size:** about 1,000 lines (code 420, tests 450, docs 130).

**Split:** past 1,000 lines, split off the desktop's worker thread into a
new ticket: the slices serve both platforms until then.

## Implementation steps

1. Measure: the time from the first frame to the second in a release
   build, on the desktop and in a browser, with a made-up manifest of 40
   files (six of them 40 s long). If neither is over 100 ms after 4173 and
   4174, write the numbers down, close this ticket and say so.
2. A bank that knows which sounds are ready, waiting, loading or failed
   (4174's slots), filled by a queue.
3. The slices for the web, then the worker for the desktop.
4. The order, from the cues asked for.
5. The ADR, `docs/platform-backends.md` and the book's audio chapter.

## Acceptance criteria

- [ ] With a fake backend whose loads take 30 frames, the game steps every one of those frames, and a key pressed in the second reaches the screen in the second.
- [ ] In that test a one-shot asked for on frame 3 never plays, a loop started on frame 3 plays once ready, and one stopped before that never does.
- [ ] In the web check, with the made-up manifest, no gap between two frames after the first is over 100 ms.
- [ ] A sound asked for is loaded before those nobody asked for.
- [ ] A missing file and a damaged one each give one warning, and the rest load.
- [ ] Two harness runs of one session give the same sound requests and frames.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the queue's order, the slots, the budget of a slice with a clock
  the test holds.
- Integration: the fake backend's run above; the web check.

## Progress

- **Step 1 (measured, release build, Windows, 40 files, six of 40 s, no
  output opened, by a scratch test since removed; "before" is the eager
  `Player::load`):** WAV: before, one wait of 161 ms; now 19 frames with the
  thread, longest share 2.2 ms, and 36 frames without it, longest 6.0 ms.
  The long ones as `tools/sound-parity/corpus/long.ogg` (its length not
  checked): 123 ms before; 0.4 ms with the thread, 4.2 ms without. Over
  100 ms, so the ticket goes on. **Not measured: the browser.**
- **Step 2 (done, d4283d43a):** `Player::unloaded`, `load_first`,
  `Backend::load_ahead` and the queue; `app/tests/sounds.rs` has the slow
  backend.
- **Steps 3 and 4 (done, 92acd6c6c):** `in_house/loader.rs` (slices),
  `loader/thread.rs` (the worker), `vets.rs`; the menu's cues go first.
  `Held` and `KeptPress` are gone, as every frame runs the game. The game's
  thread reads the files (`Files` isn't `Sync`), the worker only decodes: a
  deviation for the ADR and the notes.
- **Checks:** the lib tests of `shuyi-app` and `shuyi-platform` pass, their
  clippy (all targets and features) too, and `shuyi-app`'s for wasm32. No
  gates, docs checks or whole-crate tests were run.
- **Failing:** `pr-size` counts 2,171 lines, over 1,500: the notes need a
  `Size:` line (the code past the split point is finished and tested).
- **Next, step 5 and the web check:**
  1. The web check: an option of `tools/web-check/check.py boot` for the
     longest gap between frames after the first, a fixture that fails it, and
     a run in CI's `web-render` on a pack with 40 made-up WAVs; then
     `crates/cli/web/README.md`, whose *Checked in CI* still says a game that
     waits for the browser's answer steps nothing. The system's Python has no
     Playwright.
  2. The ADR is **0303** (the conductor's word: 0299 to 0302 are taken), and
     `in_house.rs` cites it: reserve it with `cargo xtask next-id reserve adr
     0303`. Amends ADR-0128 §2, ADR-0267 §§2–4, ADR-0271 §§2 and 5.
  3. `docs/platform-backends.md` (`Macroquad::start`, `present_again`,
     `still_arriving`), `docs/formats.md`'s line on late sounds, and the
     book's `games-and-screens.md` or a `Book:` line.
  4. 2424 is a property over `Held::take_input`, which is gone: drop or
     rewrite it. Handover lines in 4618 and 4635.
  5. Notes: `Behaviour:` (a one-shot in the first frames may be silent; the
     game steps during the load on the web; a `.flac` or `.mp3` effect is
     decoded by the mixer's decoder), `Game:` after a search of the game's
     code, what only ears or a real browser would show.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
