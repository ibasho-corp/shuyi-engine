---
id: "2437"
title: "A controller button pressed and let go between two frames is still heard, as a press and a release"
type: bug
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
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

- [ ] A press and a release of one button in one read give `PadDown` then `PadUp` in that frame.
- [ ] A button held at the last read, let go and pressed again, gives `PadUp` then `PadDown`, and stays held.
- [ ] Two pads tapped in one read each give their own events, under their own ids.
- [ ] The same taps without the focus, and on the frame it comes back, give no `PadDown`.
- [ ] A button held through several reads gives one `PadDown`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each case above, on the pure function and on `pad_events`.
- Property: for any list of events, the last state handed over is the
  state gilrs reports, and presses and releases of a button alternate.
- **Guard:** the property test, run over every button of `BUTTONS`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
