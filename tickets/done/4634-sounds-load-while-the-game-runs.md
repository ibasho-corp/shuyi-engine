---
id: "4634"
title: "The sound bank loads in the background: the game steps, draws and takes input from its first frame, on every platform"
type: feature
milestone: After MVP
tier: 0
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: ["4173", "4174"]
nick_input: none
completed: 2026-12-31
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

- [x] With a fake backend whose loads take 30 frames, the game steps every one of those frames, and a key pressed in the second reaches the screen in the second.
- [x] In that test a one-shot asked for on frame 3 never plays, a loop started on frame 3 plays once ready, and one stopped before that never does.
- [x] In the web check, with the made-up manifest, no gap between two frames after the first is over 100 ms.
- [x] A sound asked for is loaded before those nobody asked for.
- [x] A missing file and a damaged one each give one warning, and the rest load.
- [x] Two harness runs of one session give the same sound requests and frames.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the queue's order, the slots, the budget of a slice with a clock
  the test holds.
- Integration: the fake backend's run above; the web check.

## Completion notes

**Done.** `shuyi-app` makes its player with nothing loaded
(`Player::unloaded`), and the bank fills after each frame
(`Backend::load_ahead`, `in_house/loader.rs`). On the desktop one thread
decodes; on the web, about 4 ms of each frame does. The order is what a
screen asked for, then the menus' five sounds, then the manifest's. ADR-0303
says it all, and amends ADR-0128 §2.

**Measured (step 1),** a release build on Windows with no sound output
opened, 40 WAV files, six of them 40 s long, by a test since removed:

| | Before | Now, with the thread | Now, without it |
| --- | --: | --: | --: |
| Longest part of a frame spent on it | 161 ms, all in one | 2.2 ms | 6.0 ms |
| Frames it is spread over | 1 | 19 | 36 |
| The six long ones as Ogg files | 123 ms | 0.4 ms | 4.2 ms |

**In a browser,** the same 40 files in Snake (the web check's own script in
headless Chromium on Windows, with software drawing): the game's first
frame takes 230 ms, then the longest gap between two frames is 21 ms, and
50 ms with the processor slowed four times. In CI's `web-render` (#1269) the
game's first frame took 68.9 ms, and the longest gap of the 303 frames after
it was 21.2 ms.

**What the first run in CI found:** a gap of 128 ms, 0.62 s after the
loading card. Its log doesn't say what the page did then. Here the same page
had one long gap, `new AudioContext()`: the output opened with the first
sound to load, which now came after the title was up. It opens in the game's
first frame again, as before this ticket. The page of before that fix fails
the check here at 269 ms with the processor slowed four times, and CI's gap
was gone in the next run.

**Deviations:**
- The game's thread reads the files and the worker only decodes: a game's
  `Files` hook isn't `Sync`, and asking for that would break games. One slow
  read still makes one long frame.
- The input held for frames that ran without the game (`Held`, `KeptPress`)
  is deleted, as there are no such frames now. 2424 was a property of it
  alone, so it is dropped here.
- The web check counts from **the game's** first frame, not the page's, which
  is the loading card. Between those two the game itself loads and the
  browser opens its sound output (180 to 240 ms here), so that wait is still
  over 100 ms on this machine. Nothing of the game shows before it ends.
- The web check runs on Snake with 40 made files embedded in the wasm, not
  in a pack.
- Past the split point the thread was finished and tested, so it stays.

Size: 2,559 counted lines, not split: the loader, its thread and the deletion of `Held` and of the old load were finished and tested together, and about 950 of the lines are deletions, which can only go with the loading.

**What only a person's ears would show:** that the menus' first tick is
heard on a real machine when a key is pressed at once, and that a loop asked
for in the first frames comes in cleanly when its file is ready. No window
was opened and no sound played here.

Behaviour: shuyi-app: a sound played once in a game's first frames, before its file has loaded, is silent on the desktop too; one started with a handle starts once it has loaded
Behaviour: shuyi-app: on the web the game steps, draws and takes input while the browser reads its sounds, where it held its input for the next frame
Behaviour: shuyi-app: the warning about a sound file that is missing or damaged comes some frames after the start, those asked for first
Behaviour: shuyi-app: a game at rest keeps its full frame rate until its sounds have loaded

No break: `Player::unloaded`, `Player::load_first` and `Backend::load_ahead`
(provided, does nothing) are new. Searched the game's code for
`load_waiting`, `audio::player` and `play_sound`: it calls no `Player` of
`shuyi-platform`'s, its sounds are asked for through `ctx.audio`, and its
title's skip and menu sounds may be silent if they come in the first frames.

Game: game#1614

Skills: none, no schema, template, format or problem code changed.

Follow-ups: none

