---
id: "3256"
title: "The grid kit plays back a computer side's move: the camera pans, the piece is marked, it walks its path with a step cue, and a held key hurries it"
type: feature
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2027-01-01
---

# 3256 — A computer side's move played back on the grid

## Context

A request from the game.

1. **The game ticket:** game#1417, which puts the game's enemy-phase
   playback on this once it lands
   (`github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1417-enemy-phase-playback-from-the-grid-kit.md`).
   It is not a blocker of this one.
2. **The job in one sentence:** when a computer-controlled side moves a
   piece, the screen slides the camera to it, marks it for a moment,
   walks it along its path a tile at a time with a sound per tile
   entered, and plays all of it faster while the player holds a key.
3. **The friction numbers:** sweep game#1397 (2026-11-27). The game would
   keep about 40 lines: its pacing numbers, its unit list and what
   follows the move (its combat playback). It measures 182 code lines in
   `crates/ui/src/screens/battle/ai_phase.rs` at its pin 230080d
   (`Pacing`, `AiAction`: the phase times, two `HurryClock`s made fresh
   every tick, `tiles_entered`, `walker_pos`, the camera lerp), on top of
   this kit's `grid::walk::{steps, gait}` and `HurryClock`. About 4.5×.
4. **The generic shape:** a tactics-kit `grid::playback::MovePlayback`:
   a pure function of a path, a camera origin to pan from and to, a
   `MovePacing` (pan seconds, mark seconds, walk tiles per second, held
   walk tiles per second, hurry factor) and its clock. It answers, at any
   time: the camera origin (a straight slide, a tile at a time, using
   `shuyi_core::ease::Lerp`), whether the mark shows, whether the piece
   is walking, its `Gait` (facing, frame, offset), the tile it stands on,
   how many tiles the next `tick(dt, held)` enters (for step cues), and
   `done()`. `repan` changes the pan's ends without changing its time
   (the view was resized). It holds no units: the screen draws its own
   pieces at `tile()` with `gait()`.
5. **An example from a game that isn't tactics:** none outside the grid:
   a board game's or a roguelike's computer turn is the same sequence, so
   it belongs in the tactics kit, not the engine's core.

## Nick input

None.

## Scope

**In:**
- `crates/ui/src/grid/playback.rs`: `MovePlayback` and `MovePacing`
  (`#[non_exhaustive]`, with a constructor and `MovePacing::at_speed`
  scaling the pan and the mark, as the game's `Pacing::at_speed`);
  re-exported from `grid`.
- The hurry rule kept exactly: the pan and the mark hurry until the walk
  starts; the walk hurries whatever is left of the frame (the game's
  `advanced`, `ai_phase.rs` about line 167). A bad `dt` counts as 0.
- A still camera keeps the pan's time (game#1358, 2026-11-30): when the
  pan's two origins are equal it still lasts its seconds, and the mark
  shows from the start. How far the camera moves depends on the look
  (its tiles' size, the zoom), and the look must not move when a sound
  plays.
- Additive: no break to the public API.

**Out (do not do):**
- Choosing the move (the bots and planners) and what follows it (an
  attack's playback): the game's.
- Following the walker with the camera after the pan: the screen's
  camera already does (`grid::camera`).

## Implementation steps

1. Port `AiAction`'s clock, times, steps, gait and camera into
   `MovePlayback`, generic over nothing: a path of `Pos`, the two camera
   origins and the pacing.
2. Make `HurryClock` able to scale a `dt` with no state of its own
   (`HurryClock::scaled(dt, held, factor)` or the like) if the port needs
   one; if `hurry.rs` already has it, use it.
3. Tests: total time, the mark's window, step counts at the end of a
   walk whatever rounding leaves, `tiles_entered` summing to the path's
   steps over any split of `dt`, hurrying across the walk's start.
4. Docs: `skills/shuyi-stage-grid/SKILL.md` and `skills/shuyi-animate/SKILL.md`
   name it; the book's grid chapter.
5. The PR says the game's PR that moves the pin (game#1417) follows it.

## Acceptance criteria

- [x] A 4-tile path with pan 0.25 s, mark 0.2 s and 8 tiles/s takes
      0.825 s; `marked()` is true from 0.25 s to 0.45 s only.
- [x] With the camera's two origins equal, that path still takes 0.825 s
      and `marked()` is true from 0 s to 0.45 s.
- [x] Over any split of the same total `dt`, `tiles_entered` adds up to
      3 for that path, held or not.
- [x] With the key held, the pan plays `fast` times faster and the walk
      at the held speed, and a frame that crosses the walk's start
      splits as the game's `ai_phase.rs` tests expect.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the times, the steps and the camera at chosen moments.
- Property: `tiles_entered` over random splits of `dt` sums to the
  path's steps.

## Completion notes

`shuyi_ui::grid::playback` (re-exported from `grid`, so in
`shuyi::prelude::grid`): `MovePlayback` and `MovePacing`, with unit and
property tests. Named in the `shuyi-stage-grid` and `shuyi-animate`
skills and in the book's chapter 2.

- `MovePacing::new(WalkSpeeds)` takes the walk speeds from the skin's
  setting and sets a 0.25 s pan, a 0.2 s mark and a held speed-up of 4;
  `with_pan`, `with_mark`, `with_fast` change those. `at_speed(speed)`
  changes the pan, the mark and `fast` as the game's does; the walk
  speeds, which the game's also takes, are `new`'s.
- `HurryClock` is unchanged: a clock with no delay is a multiplication,
  which the playback does itself.
- Beside what the ticket lists: `entered` (the tiles themselves, which
  the game's step touches read), `walked`, `path`, `time`, `total` and
  `walk_start`, so a game's own walk clip (`UnitClips::gait`) and its
  tests can use it.
- As the game's: `walking()` stays true once the piece has arrived, and
  the mark's window is from the pan's end up to, not at, the walk's start.
- A clock within 0.1 ms of the end is at the end, so frames whose `f32`
  seconds add up a little short still finish the move.
- An empty path has no tile (`tile()` is `None`): a screen passes the
  piece's tile alone for a piece that stays.
- No guide changed: the ticket adds no direction, module or move of a
  genre switch.
- The game's `ai_phase.rs` was read on its default branch (230080d is its
  engine pin, not a commit of the game's).

Follow-ups: none
Game: game#1417
Coordinated: no peers told (the conductor's instruction)
