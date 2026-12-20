---
id: "2431"
title: "A held pointer press repeats, a double click is reported, and the sideways wheel is read"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-20
---

# 2431 — A held pointer press repeats, a double click is reported, and the sideways wheel is read

## Context

1. **The request:** a request from the game Wurmvor Idle
   (https://github.com/ibasho-corp/wurmvor-idle), an idle game played
   with the pointer alone, on the desktop and the web, with long
   lists and "+1 / −1" amount buttons. The request is this engine
   ticket.
2. **The job:** holding the mouse on a "+1" button keeps adding, a
   double click on a row opens it, and a trackpad's sideways swipe
   scrolls a wide panel.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** `PointerInput` (`crates/ui/src/input/pointer.rs`)
   has one `wheel: i32` (line 84), the vertical notches;
   `crates/app/src/pointer.rs` reads `mouse_wheel().1` (line 554) and
   drops `.0`, the sideways part. A key's hold repeats at the keymap's
   `RepeatDef` (`crates/assets/src/keymap.rs`, 300 ms then every 55 ms),
   but a pointer press never repeats. There is no double click: 2416's
   double tap and long press are touch gestures. A screen may not time
   presses itself (the input-state rule: input timing is the reader's,
   so a replay sees the same thing), so each of these belongs in the
   reader.
5. **An example from another genre:** a strategy game's "+" buttons on a
   build queue, a file list in an editor opened by double click, a wide
   timeline scrolled sideways.

## Nick input

None.

## Open questions

- Q1 [fact] Where does the pointer reader get `RepeatDef`? | default: from the loaded keymap, as the key reader | settled by agent: Scope, *Settled by the cold read*
- Q2 [technical] (needs Q1) How do the milliseconds become frames? | default: round up to whole steps | settled by agent: Scope, *Settled while working*: they don't; the reader counts each frame's time in microseconds, as the key reader does (`crates/ui/src/input/state.rs`, `InputState::update`)
- Q3 [technical] What are the double click's thresholds? | default: 24 frames and 4 pixels, profile fields | settled by agent: Scope, *Settled while working*: 400 ms (24 frames at 60 a second) and 4 pixels, the profile's `input.double_click_ms` and `input.double_click_px`
- Q4 [technical] What is "the same hit" under a scrolling list? | default: the same `Hit` id | settled by agent: Scope, *Settled by the cold read*
- Q5 [fact] What are the record's version rules for a new event? | default: an additive variant needs no bump | settled by agent: Scope, *Settled by the cold read*
- Q6 [fact] Is the Harness's `hold` free? | default: yes | settled by doc: `crates/platform/src/harness.rs`, `Harness::hold(chord, seconds)` holds a key; the pointer's is `hold_at(x, y, seconds)`
- Q7 [technical] Which way is `wheel_x` positive? | default: to the right | settled by agent: Scope, *Settled while working*

## Scope

**In:**
- `PointerInput::repeats: u8`: while the primary button is held over
  the hit it was pressed on, it counts 1 in the frame at the
  keymap's `RepeatDef` (first after `delay_ms`, then every
  `interval_ms`), counted from each frame's time as the key reader counts
  a held key's, so a replay repeats the same frames. Leaving the hit stops
  it.
- `PointerInput::double_clicked: Option<Hit>`: a second press on the same hit
  within a threshold of time and a few pixels of the first. The
  thresholds come from the target profile (ADR-0008), with a default.
- `RawInputEvent::WheelX(i32)` (`crates/ui/src/game.rs`) and
  `PointerInput::wheel_x: i32`, read from `mouse_wheel().0` in
  `shuyi-app`, in the same notch unit as `wheel`.
- Session records keep the new event, and old records still play (the
  record's version rules).
- The Harness gains `hold_at(x, y, seconds)`, `double_click(x, y)` and
  `wheel_x(notches)`.
- New fields are additive on the `#[non_exhaustive]` types (ADR-0039).
- **With 2416, 4136 and 4135, all three open when this landed:** nothing
  of theirs is done here. Each says, as *From 2431 (done)*, what it takes
  up: 2416's double tap reports through `double_clicked` and the same
  threshold, 4136's text field selects a word on a double click, and
  4135's scroll bar repeats its step by `repeats`.

- **Settled by the cold read:**
  - The pointer reader gets `RepeatDef` from the loaded keymap, as the key reader does; the milliseconds become whole steps by rounding up (`ceil(ms × STEPS_PER_SECOND / 1000)`), and the test writes that arithmetic.
  - The double click's defaults are 24 frames and 4 pixels, as profile fields `double_click_frames` and `double_click_px`.
  - "The same hit" is the same `Hit` id, not the same position, so a list scrolling under a held press stops the repeat.
  - `RawInputEvent::WheelX` is an additive variant: records made before it have none and play as before, with no version bump (the session record's rules, `crates/app/src/sessions*`).

- **Settled while working:**
  - The timings count time, not frames: the reader adds each frame's time in whole microseconds, as the key reader does for a held key (`InputState::update`), and a record keeps each frame's time, so a replay repeats the same frames. Counted in frames, a game at 144 frames a second would repeat 2.4 times as fast and have 167 ms for a double click. This replaces the cold read's rounding to whole steps and its `double_click_frames`.
  - The double click's defaults are 400 ms (24 frames at 60 a second) and 4 pixels, the profile's `input.double_click_ms` and `input.double_click_px`; a game reads them as `PlatformFacts::double_click`.
  - The fields are `PointerInput::repeats: u8` and `PointerInput::double_clicked: Option<Hit>`, not two `bool`s: `PointerInput` has three `bool`s already, and clippy's pedantic `struct_excessive_bools`, which the gates run and no engine type is excused from, stops at three. `repeats` counts the frame's repeats, 0 or 1 in a frame on time and those a late frame missed, at most `MAX_REPEATS_PER_UPDATE` (5), as the keys give them. `double_clicked` is the hit area both presses are on, as `clicked` is a click's.
  - Off its hit a held press's count stops, and back on it the delay starts again, as a key handed the repeat back waits a full delay.
  - The second press of a double click is reported on its own frame, and a third press starts again.
  - `wheel_x` is positive to the right. miniquad gives the sideways wheel positive to the right on Windows and positive to the left on the web, macOS and X11, so `shuyi-app` turns those three around (read from miniquad 0.4.11's code and the systems' pages; not measured on macOS or Linux).
  - The Harness's helper is `hold_at(x, y, seconds)`: `hold` is the keys', and it takes seconds as `hold` and `hold_pad` do.

**Out (do not do):**
- Touch gestures (2416).
- Dragging (3233).

**Estimated size:** about 700 lines (code 300, tests 300, docs 100).

## Implementation steps

1. Read `crates/ui/src/input/pointer.rs`, `crates/app/src/pointer.rs`,
   `RawInputEvent` and `RepeatDef`.
2. Add `repeated` with its frame counter and tests.
3. Add `double_clicked` and the profile's thresholds.
4. Add `WheelX`, read it in `shuyi-app`, record and replay it.
5. Add the Harness helpers and a paragraph in the book's input chapter.

## Acceptance criteria

- [x] A 1 s hold over one hit at 60 frames a second gives the repeat count `RepeatDef::DEFAULT` predicts, written in the test from the timings, not from the output.
- [x] Moving off the hit while held stops the repeats.
- [x] Two clicks within the threshold on one hit give exactly one `double_clicked`; two clicks one frame past it give none.
- [x] A sideways wheel event moves `wheel_x` and leaves `wheel` at 0.
- [x] A session record made before this ticket still plays to the same hash.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the repeat counter at its edges (the press frame, `delay_ms`,
  each interval); the double-click window's last frame and the one
  after.
- Integration: Harness `hold_at`, `double_click` and `wheel_x`; an old
  session record's replay.

## Completion notes

A held pointer press repeats, a double click is reported and the
sideways wheel is read, each in the pointer's reader, so no screen times
a press:

- `PointerInput::repeats`, `PointerInput::double_clicked` and
  `PointerInput::wheel_x` (`crates/ui/src/input/pointer.rs`), with
  `Pointer::frame_after` (a frame's fold after a time), `Pointer::set_timing`,
  `PointerTiming` and `DoubleClick`. `Game` gives the pointer its keymap's
  `RepeatDef` and its target's double click each frame.
- `RawInputEvent::WheelX(i32)`, sent by `shuyi-app` from `mouse_wheel().0`
  in the wheel's own notch unit, with its own rest.
- The target profile's `input.double_click_ms` and `input.double_click_px`
  (400 and 4 left out), read by a game as `PlatformFacts::double_click`.
- The Harness's `hold_at(x, y, seconds)`, `double_click(x, y)` and
  `wheel_x(notches)`.
- The book's chapter 4 (*The mouse and taps*, *Tests*) and the
  `shuyi-input` skill (rule 9, *Tests*).

Deviations, each settled in the ticket before its code (Scope, *Settled
while working*):

- The timings count each frame's time in microseconds, as the key reader
  does, not frames: frames would run 2.4 times as fast at 144 frames a
  second. So the profile's fields are `double_click_ms` and
  `double_click_px`, not `double_click_frames`.
- `repeats` is a count (`u8`) and `double_clicked` the hit area
  (`Option<Hit>`), not two `bool`s: `PointerInput` would have had five,
  and clippy's `struct_excessive_bools` stops at three. Found at the
  gates, after the first version was written with `bool`s: a technical
  question settled after its code, not before.
- The Harness's helper is `hold_at`, taking seconds: `hold` is the keys'.
- The target profile is a baked kind, so its two fields raise the pack's
  version, which the ticket's cold read did not see (the `Breaking:` lines).
- The step that hands the pointer its time is `Game::pointer_frame`, split
  out of `Game::step` for clippy's line limit.

The acceptance's old record: `examples/hello-grid/tests/sessions/stage.session.ron`,
made before this ticket, plays to the same hashes (hello-grid's `golden`
and `it` tests, run here), and
`a_record_from_before_the_sideways_wheel_reads_and_writes_as_it_was` holds
a record without the new event and fact to the same text.

Not measured: the sideways wheel's direction on macOS and Linux, read
from miniquad 0.4.11's code and the systems' pages
(`crates/app/src/pointer.rs`, `RIGHT`); Windows and the web follow their
documentation. No ticket: nothing is known to be wrong, and a wrong sign
there is a report from a player with that device.

The PR is about 1,000 counted lines against the 700 estimated: the
tests are over half of it. It would split cleanly at the sideways wheel
(`WheelX`, `shuyi-app`'s read and the Harness's `wheel_x`), which shares
no code with the two timings; it stayed one PR as all of it was written
and tested before the count passed 1,000.

Guides: none, this adds no direction, module or move.

Breaking: shuyi-assets: pack format `VERSION` 33 (the target profile's binary form holds its double click's time and distance): a game re-bakes its packs; a version 32 pack is refused.
Breaking: shuyi-assets: golden value `target profile: target-ron`: a game whose golden table holds a target profile blesses it again (`cargo xtask golden --bless`).

Coordinated: 2430 (both edit `crates/ui/src/input/pointer.rs`, `crates/ui/src/game.rs`, the book's chapter 4 and the `shuyi-input` skill, in different lines; whichever lands second merges `main`)
Coordinated: 2429 (both edit `crates/ui/src/game.rs`, the book's chapter 4 and the `shuyi-input` skill; this ticket's PR is open first, and 2429 was told what it changes there)
Coordinated: 2893 (its search test needs the `shuyi-input` skill to keep its rebinding words; this ticket only adds lines to the skill)
Coordinated: 2894 and 4239 were told before the first edit; no file overlaps.

Follow-ups: none
