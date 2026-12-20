---
id: "2431"
title: "A held pointer press repeats, a double click is reported, and the sideways wheel is read"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: in-progress
blocked_by: []
nick_input: none
completed:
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
- **Either order with 2416:** if 2416 is done, its double tap reports
  through the same `double_clicked` field and threshold; if not,
  nothing to do (2416 reuses this field and threshold when it lands).
- **Either order with 4136:** if 4136 is done, a double click on its
  text field selects the word under the pointer; if not, nothing to do
  (4136 adds the word selection when it lands).
- **Either order with 4135:** if 4135 is done, a held press on its
  scroll bar's arrows or track repeats its step by this repeat; if not,
  nothing to do (4135 uses the repeat when it lands).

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

- [ ] A 1 s hold over one hit at 60 frames a second gives the repeat count `RepeatDef::DEFAULT` predicts, written in the test from the timings, not from the output.
- [ ] Moving off the hit while held stops the repeats.
- [ ] Two clicks within the threshold on one hit give exactly one `double_clicked`; two clicks one frame past it give none.
- [ ] A sideways wheel event moves `wheel_x` and leaves `wheel` at 0.
- [ ] A session record made before this ticket still plays to the same hash.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the repeat counter at its edges (the press frame, `delay_ms`,
  each interval); the double-click window's last frame and the one
  after.
- Integration: Harness `hold_at`, `double_click` and `wheel_x`; an old
  session record's replay.

## Progress

- Steps 1 to 4 and the Harness helpers: done, with their unit and Harness tests (`crates/ui/src/input/pointer.rs`, `crates/app/src/pointer.rs`, `crates/platform/tests/it/pointer_timing.rs`). Next: the profile's tests, the book's chapter, the skill, the gates.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
