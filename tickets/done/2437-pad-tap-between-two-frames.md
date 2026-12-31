---
id: "2437"
title: "A controller button pressed and let go between two frames is still heard, as a press and a release"
type: bug
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-30
---

# 2437 — A controller button pressed and let go between two frames is still heard, as a press and a release

## Context

A request from a game on the engine.

1. **The game ticket:** game#1623 (its second half). It is not a blocker
   of this one.
2. **The job in one sentence:** a quick tap of a controller button does
   what it should even when the frame it fell in was long.
3. **No friction review:** a bug, found by reading. The game has no way
   round it, since only the backend sees the pad.
4. **The generic shape:** `Source::read`
   (`crates/app/src/pads/native.rs`) drains gilrs's events
   (`while gilrs.next_event().is_some() {}`) and then asks each pad which
   buttons are down now (`pad.is_pressed`). So between two reads:
   - a button pressed and let go gives nothing;
   - a held button let go and pressed again gives nothing, so a second
     tap is lost.

   The longer the frame, the more taps are lost: a load, a slow draw, a
   laptop on battery.
5. **An example from another genre:** a platformer's jump, tapped during
   a hitch, does nothing and the player falls.

**Looked for an earlier fix:** none in `tickets/done` for a lost pad
press. 2412 (pad events carry their pad) and 3042 (focus) shaped
`pad_events`, and neither read gilrs's events.

**The class.** A lost press in a slow frame has three sources: keys,
buttons of the mouse and the Playdate's buttons, which 4603 does, and
gilrs's pads, which this ticket does. The browser's pads are the fourth:
the Gamepad API gives a state and no events, so nothing can be recovered
there, and the doc comment says so.

## Nick input

None.

## Scope

**In:**
- `Source::read` keeps the press and release events it drains, for each
  pad and in their order, translated through `BUTTONS`.
- A **pure function** over a list of such events and the buttons held at
  the last read answers the states to go through this frame, so it is
  tested with no controller:
  - pressed and let go: down, then up;
  - held, let go, pressed again and still down: up, then down;
  - several taps of one button in one frame count as one tap, as the
    input counts one press a frame.
- `crates/app/src/pads.rs` hands those states to `RawInputEvent::from_pads`
  one after the other, so the game hears the events in the order they
  happened, in this frame.
- **The focus rule holds** (`pad_events`, ADR-0076 §4): without the focus,
  and on the frame the focus comes back, no press is heard, a tap
  included.
- The browser's reader hands over no taps.
- **Either order with 3368:** if 3368 is done, `read` may make a new
  `Gilrs` after a caught panic: drop the events taken before it, and count
  a button from the new one's state; if not, nothing to do (3368 drops the
  collected events when it makes a new `Gilrs`).
- Private to `shuyi-app`: no change to the public API, no dependency. A
  `Behaviour:` line. The game needs only its pin moved.

**Out (do not do):**
- Keys, mouse buttons and the Playdate in a slow frame: 4603 does them.
- A stick flicked and back between two reads.
- When exactly in the frame the button went down.

## Implementation steps

1. Write the pure function and its tests, from a small enum of our own
   (pad, button, down or up), not gilrs's types.
2. Collect the events in `Source::read`, and give them beside the states.
3. Feed `pad_events` once for each state in between, then with the
   state now.
4. Say in the module's doc comment what each platform's reader hears.

## Acceptance criteria

- [x] A press and a release of one button in one read give `PadDown` then `PadUp` in that frame.
- [x] A button held at the last read, let go and pressed again, gives `PadUp` then `PadDown`, and stays held.
- [x] Two pads tapped in one read each give their own events, under their own ids.
- [x] The same taps without the focus, and on the frame it comes back, give no `PadDown`.
- [x] A button held through several reads gives one `PadDown`.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each case above, on the pure function and on `pad_events`.
- Property: for any list of events, the last state handed over is the
  state gilrs reports, and presses and releases of a button alternate.
- **Guard:** the property test, run over every button of `BUTTONS`.

## Completion notes

`Source::read` now keeps each button's press and release from the events it
drains. A pure function, `states` (`crates/app/src/pads/taps.rs`), turns them
and what each pad held at the last read into the states to go through, and
`PadInput` feeds `pad_events` each of them and then the state now. A button
gives at most one press a frame. Without the focus at both this frame and
the last, the states in between are not heard at all, so a tap then gives
neither a press nor a release.

`tools/platform-facts.ron` said the engine never reads gilrs' events: it now
says what they are read for, with what Windows and Linux document. macOS has
no new fact: the guard is the same property test, and the state heard last is
gilrs' own, as before. `proptest` is a new dev-dependency of `shuyi-app`; no
game gets it.

Deviations: the unit tests of each case are in `taps.rs`, beside the pure
function, and run it through `pad_events`. Not tried with a real controller.

The game's code was searched for `PadInput` and `pads::`: both are private to
`shuyi-app`, so only its pin moves.

Behaviour: shuyi-app: a controller button tapped between two frames now gives a press and a release, and a held one let go and pressed again a release and a press (desktop only; the browser's pads give no events)

Guard: `what_is_heard_ends_in_the_state_now`, a property over every button of `BUTTONS`: whatever happened between two reads, a tap on a button that was up is heard

Book: none, the book says what a button does, not how often the pads are read

Skills: none, no schema, template, format or problem code changed

Game: game#1623

Coordinated: told 2152, 2247, 2314, 2329, 2436, 3393, 4174 and 4630 before the first edit; 2323, 3811 and 3848 have no live worker and were not told. No overlap on `crates/app/src/pads*`.

Follow-ups: none
