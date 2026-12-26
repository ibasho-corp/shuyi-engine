---
id: "4334"
title: "Playing a session record back draws only the frames something reads, if a measurement shows drawing is half the time"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4334 — Playing a session record back draws only the frames something reads, if a measurement shows drawing is half the time

## Context

Found by the audit of 2026-12-22 (six auditors, each on their own).

`Game::frame` (`crates/ui/src/game.rs:635`) always ends in `redraw`: it
clears the buffer, draws every screen, sorts the items, may copy the
frame, and draws modules and gizmos. `HeadlessPlatform::present` then
compares the whole buffer with the last one and copies it when they differ
(`crates/platform/src/headless.rs:112`). `Harness::play_to`
(`crates/platform/src/harness.rs:285`) does this for every frame of a
session record, and nothing reads those pictures: a frame's hash is of its
phase, screens, quit, sounds, music and the game's own hash, never of the
picture (`FrameFacts`, `crates/platform/src/app.rs:1037`,
[ADR-0072](../../docs/adr/0072-session-records-app-notes-what-the-platform-gives-a-hash-per-frame-of-what-happened-and-ron-never-migrated.md)
§3).

Who pays: `run --session`, `scene --session` and MCP `start` with a
`session`, which play a record to its end (`Session::play_record`), and
what is planned over the same call: rewinding, and a rebuild that replays.
A session started from options doesn't: it plays no record.

What is known about the time, from
[`docs/research/2905-code-reload.md`](../../docs/research/2905-code-reload.md):
a 10-minute record (37,802 frames) of the template's game replays in 6.8 to
7.0 s in `dev` and 0.7 to 1.4 s in `release`. In `dev` most of it is the
game's own crates, unoptimised. **Nobody has split it into updating and
drawing.** The one split on file is two frames of Hello, Grid in an
unoptimised window build (2553): 58 µs update and 202 µs draw, then 25 and
184. If a playback were like that, skipping the drawing would make it 4 to
8 times faster. It may not be. So step 1 measures, and the ticket may end
there.

What stands in the way, all read in the code:

- **The pointer.** `Pointer::frame_after` looks up the hit area under the
  pointer in the last frame drawn on every frame the pointer is inside, with
  or without an event (`crates/ui/src/input/pointer.rs:440`). A record made
  with the mouse resting on the window needs nearly every frame drawn. The
  gain is for keyboard, controller and scripted records.
- **A transition look.** It starts from the picture of the frame before, it
  drops input while it plays, and a playback has idle motion on
  (`Setup::ctx`). Its start and its end must happen undrawn, or the hashes
  differ. Its outgoing picture can't be made later.
- **The debug menu** lists the channels the last drawing offered
  (`draw_gizmos`, `game.rs:1340`).
- **A panic in `draw`** on a middle frame isn't seen when that frame isn't
  drawn.

**Either order with 2357:** if 2357 is done, its `seek` and its rewind play
undrawn too, and its measured time is taken again; if not, nothing to do
(2357 turns this on when it lands).

## Nick input

None.

## Scope

**In:**
- The measurement, with a rule to stop on.
- Then: `Harness::draw_every_frame(false)`, off only for
  `Headless::play_record`, under which `play_to` draws the frames something
  reads and the last 120.
- The same hashes, sounds, log, events and final picture either way.

**Out (do not do):**
- `Harness::wait`, a script's waits, `Session::idle`, MCP `step`, `clip`,
  `verify`, `bench` and any test's Harness: they draw every frame, as a
  panic in `draw` must be found there and the times measured are the
  drawing's. An agent's usual wait is 60 to 600 frames, so little is lost.
- Hit areas without a drawing. Keyframes (2357's measure decides).
- Skipping frames in a window.

**Estimated size:** about 550 lines (code 200, tests 280, docs 70).

## Implementation steps

1. **Measure and decide.** Record 36,000 frames of the toy's grid game
   with `Harness::start_recording`, a key a second and no pointer, in an
   ignored test of `crates/platform/tests/it/session.rs`. Time `play_all`
   as it is, then, on a scratch change, with `redraw`'s painting and
   `present` skipped (leave the look's bookkeeping in, and check that every
   hash is equal). Do both in `--release` and in a debug build. Do the
   same with a game from `shuyi new --template grid` in its `dev` profile,
   as 2905 did.

   **Stop if** the playback without drawing isn't at least twice as fast in
   the template game's `dev` build or in `--release`. Then commit only the
   ignored test, write the numbers in the notes and in the measure line of
   2357 if it is open, and close this ticket with its other criteria
   dropped for that reason.
2. **Split `Game::redraw`** into `settle` and `paint`, called in the same
   order as today. `settle` takes the look, the shakes and the flash asked
   for, starts them, ends a look whose time is up, and with debug tools on
   asks the screens for their gizmos and offers the channels. `paint`
   writes the buffer. An undrawn frame runs `settle` alone. A look that
   starts from a frame that wasn't drawn is marked so.
3. **`App`** takes whether to draw the next frame, and doesn't present an
   undrawn one.
4. **`Harness::play_to`** with `draw_every_frame(false)` draws a frame when
   any of these holds:
   - it is among the last 120 before `frame` or the record's end;
   - the pointer is inside after it, or the record's next frame holds a
     pointer event (`Playback` can look one frame ahead). Take the pointer
     as inside from its first event to a `PointerLeft`;
   - a present hook or a perf clock is set.

   It stops early at the first frame that plays differently. That frame may
   not have been drawn: paint and present it then, from the state it left.
5. **A look still playing at the end** that started on an undrawn frame
   (one longer than two seconds) has the wrong outgoing picture. `Session`
   gets a defaulted `fn cut_look(&self) -> bool`, and `from_record`
   (`crates/cli/src/contract/session.rs:404`) then starts the record again
   and plays it drawn throughout.
6. Say in `docs/contract.md`, under `--session`, that a panic in a screen's
   `draw` shows only if the frame it is on is drawn, and that the last two
   seconds are: a crash record ends on its crash.

## Acceptance criteria

- [ ] The step 1 numbers, four or more, are in the completion notes, with
      what was decided on them.
- [ ] **Guard:** a property test plays random records of the toy both ways
      (keys, controller, pointer in and out, transition looks, shakes, the
      debug menu, a quit) and finds equal frame hashes, audio, log and
      events, and an equal last snapshot, also when `play_to` stops at a
      random frame.
- [ ] **Guard:** a screen that counts its `draw` calls is drawn at most 130
      times in a 10,000-frame record with no pointer (the last 120 and the
      load's own), and on every frame after the load with
      `draw_every_frame(true)`, the default.
- [ ] A record that differs at frame K answers the same frame, hashes and
      picture as a drawn playback.
- [ ] A record that ends one second into a 5-second look shows that look's
      right outgoing picture.
- [ ] A record that ends on a panic in `draw` still panics when played.
- [ ] A 36,000-frame record without a pointer plays at least twice as fast
      as in step 1, in the build that passed the rule.
- [ ] Only `Headless::play_record` and this ticket's own tests turn
      `draw_every_frame` off (`git grep draw_every_frame`).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: both ways equal, as the guard says. Name in the notes the one
  thing it can't promise: a skin that paints a run-time picture (ADR-0078)
  on top of the pixels it painted in the frame before.
- Unit (`crates/ui`): `settle` alone starts and ends a look at the same
  clock as `redraw`, drops the same presses and offers the same channels.
- Integration: `run --session` of Hello, Grid's golden session answers the
  same document as before.

## Completion notes

*(Filled in by the session that completes the ticket.)*
