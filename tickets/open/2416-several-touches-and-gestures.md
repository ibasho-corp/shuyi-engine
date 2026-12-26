---
id: "2416"
title: "Several touches and touch gestures as pointer data: pinch, two-finger pan and long press, read by shuyi-app where the platform reports touches, recorded and scripted in the Harness"
type: feature
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2409"]
nick_input: none
completed:
---

# 2416 — Several touches and gestures

## Context

`shuyi-app` treats a touch as the primary mouse button
(`crates/app/src/pointer.rs`, through macroquad's touch-as-mouse), so
one finger at a time reaches a screen. 1121, 2407, 2761 and 3023 each
leave out pinch, long press and other gestures, and no ticket plans
them. The Bevy coverage audit of 2026-11-28 (`docs/ROADMAP.md`,
*Bevy's game coverage*) found the turn games that need them on
touchscreen laptops, tablets and phones' browsers: map strategy with
pinch to zoom and a two-finger pan, and puzzle and board games with a
long press for information. Bevy keeps every touch by id and reads
pinch, rotation, pan and double-tap gestures
(`crates/bevy_input/src/touch.rs`, `gestures.rs`;
`examples/input/touch_input.rs`).

Rule 8 holds: a screen maps a gesture to its own action (pinch to the
map's zoom), and the rules see only actions and commands.

What the platforms report (read from miniquad 0.4.11 and macroquad
0.4.16, 2026-12-22): miniquad sends touches, each with an id, on the web,
Android, iOS and Wayland. It sends none on Windows, X11 or macOS, where
several fingers can't be told apart today; `shuyi-app` runs Linux on X11.
So of the targets `shuyi-app` ships on today, the web alone gets several
touches from this ticket.

Amended 2026-12-22 (audit): touches travel as recorded input events, the
double tap (2431, done) is gone from the scope, and Windows and Linux
desktops keep one finger.

## Nick input

None.

## Scope

**In:**
- **The event:** `RawInputEvent` (`crates/ui/src/game.rs`) gains a touch
  event: an id, a phase (began, moved, ended, cancelled) and a place in
  console pixels. The enum is `#[non_exhaustive]`, so it is additive, and
  a session record keeps and replays it at the same `FORMAT_VERSION`, as
  `WheelX` did.
- **Touches:** `PointerInput` gains a fixed-size list of touches, folded
  from those events alone (`Pointer`, `crates/ui/src/input/pointer.rs`).
  The first touch still drives the pointer as today, so every screen
  keeps working. A focus loss cancels every touch (`Pointer::forget`).
- **Gestures,** computed in integers in `shuyi-ui` from the touches over
  frames: `Pinch { centre, scale }` (the ratio of the fingers' distance
  in whole pixels to its start), `Pan { delta }` with two fingers, and
  `LongPress { at }` after a time held still. The thresholds (time,
  distance) are data in the target profile.
- **A gesture and a press don't both act.** A finger held on a hit area
  already repeats (`PointerInput::repeats`) after the keymap's repeat
  delay. Once `LongPress` fires, `repeats` is 0 for the rest of that
  press and its release is no click. A second finger ends the first's
  press with no click. A mouse never gives a `LongPress`, so its repeat
  is as today.
- **The backend:** `shuyi-app` reads touches in the order they happened
  from macroquad's event queue (`Replay::touch_event`,
  `crates/app/src/keys.rs`, which drops them today), not from
  `touches()`: that is a map by id, where a finger down and up in one
  frame shows only its end. It turns `simulate_mouse_with_touch` off, so
  it makes the primary press, move and release of the first touch itself.
- **The Harness** scripts touches by id, so a test reads the gesture
  and the screen's response, never cells.
- **A widget path:** the grid map's camera may bind pinch and pan to its
  zoom and scroll actions, as a worked example.
- New types follow ADR-0039.
- **From 2431 (done):** a double tap already reports through
  `PointerInput::double_clicked`, by the target's
  `PlatformFacts::double_click`: add no gesture for it. The reader counts
  each frame's time (`Pointer::frame_after`), so a gesture's own timing
  counts the same way, not in frames.
- **Either order with 3327** (parked, input over winit): if 3327 is done,
  winit's touch events give the same touch events, on Windows and X11
  too; if not, nothing to do (3327 maps them).

**Out (do not do):**
- several touches on Windows and Linux desktops before winit's input: a
  finger stays the mouse there;
- swipes and on-screen controls (2407, parked);
- rotation gestures;
- mobile builds (3015, parked), which reuse this;
- touches in `TickInput` (1121, parked).

**Estimated size:** about 1,100 lines (code 500, tests 450, docs 150).

**Split:** past 900 lines, split off the gestures into a new ticket,
leaving the event and the touches here.

## Implementation steps

1. Read `crates/app/src/pointer.rs` and `keys.rs` (`Replay`, `merge`),
   `crates/ui/src/input/pointer.rs`, ADR-0134 and 3053's target facts.
2. Add the touch event to `RawInputEvent` and the touch list to
   `PointerInput`, keeping the first touch as the pointer.
3. Read touches by id in `shuyi-app` from the event queue.
4. Write the gesture recogniser with its thresholds from the profile.
5. Extend the Harness; wire the grid map's example.
6. Write the docs page.

## Acceptance criteria

- [ ] Two scripted fingers moving apart from 40 to 80 pixels give
  `Pinch` with a scale of two, centred between them.
- [ ] A touch held still past the profile's time on a hit area gives one
  `LongPress`, no `repeats` after it and no click.
- [ ] A second finger down ends the first's press with no click.
- [ ] Two taps within the profile's time and distance still give
  `double_clicked`.
- [ ] A session record with a pinch replays to the same `PointerInput`
  each frame, and an older record still plays.
- [ ] A finger down and up within one frame is a click in `shuyi-app` (a
  test over the replayed queue).
- [ ] Every existing pointer test passes unchanged with one finger.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each gesture's thresholds and edge cases.
- Property: any one-finger script with no hold past the long press's
  time gives the same pointer input as today.
- Snapshot / integration: Harness runs of each gesture on the grid map.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
