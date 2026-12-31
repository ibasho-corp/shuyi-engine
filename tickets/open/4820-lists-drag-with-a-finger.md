---
id: "4820"
title: "A list follows the finger that drags it and runs on after a flick, and a long press shows what a mouse sees by resting"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2416"]
nick_input: none
completed:
---

# 4820 — A list follows the finger that drags it and runs on after a flick, and a long press shows what a mouse sees by resting

> **For 0.3.0** (Nick, 2026-12-30, `docs/decisions.md`, D-2026-12-30.7): phones are in this release.

## Context

1. **The request:** a request from the game Tarrowby Idle
   (https://github.com/ibasho-corp/tarrowby-idle), played with the pointer
   alone on the desktop and the web, which wants to ship on iPhone first
   and Android second. The request is this engine ticket, one of the seven
   that split 3015 (parked): 4817, 4818, 4819, 4820, 4821, 4822 and 4823.
2. **The job:** a player with a finger scrolls any long list as they do in
   every other app, and reads the hints a mouse gives by resting on a thing.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** lists scroll by keys and by the wheel
   (`ListCursor::scroll_by`, `crates/ui/src/widgets/list.rs`), and a finger
   has no wheel. A finger on a thing presses it, so on a touch screen a
   player can't rest on it to read its hint.
5. **An example from another genre:** a strategy game's list of cities, a
   shop's stock and a credits page, on a tablet or a laptop with a touch
   screen.

2416 (open) gives the touches and `LongPress`, and leaves out what a list or
a hint does with them. 4135 (open) draws a scroll bar to drag, which a list
may show as well.

## Nick input

None.

## Scope

**In:**
- **`DragScroll`** in `shuyi-ui`, integers only and `no_std`: fed each
  frame's `PointerInput` and its time, it gives how far the list has moved,
  in whole console pixels, and in whole rows for a list that moves by rows,
  keeping what is left over. The same input gives the same answer on every
  target.
- **When a press becomes a drag:** once the finger moves past a distance
  that the target's profile holds. From then on the press is over: nothing
  is clicked on release, and nothing repeats.
- **The run after a flick:** the list goes on at the finger's last speed and
  slows to a stop. A touch stops it and presses nothing. At either end it
  stops, with no bounce. The player's setting for reduced motion turns the
  run off.
- **Nested lists:** the innermost list under the finger that can move that
  way takes the drag.
- **`ListCursor`, the menus and the engine's own long screens** (Options, Key
  bindings, the level select) use it. The focus stays where it is.
- **Long press as rest:** after `LongPress`, and until the finger lifts, the
  place under it is reported as a resting mouse's is, so a screen's hints
  show with no code of their own. The lift clicks nothing.
- **A mouse is as before:** it drags no list by its body.
- **The harness** has steps for a drag, a flick and a long press.

**Out (do not do):**
- pinch and two fingers (2416);
- the scroll bar (4135), and rows the mouse can't reach today (4198);
- dragging a thing from one place to another.

**Estimated size:** about 900 lines (code 400, tests 400, docs 100).

## Implementation steps

1. `DragScroll` and its tests, then the profile's distance.
2. `ListCursor`, the menus and the long screens.
3. Long press as rest.
4. The harness's steps, and a page in the book.

## Acceptance criteria

- [ ] In the harness a tap clicks once; a drag scrolls and clicks nothing; a flick runs on and stops; a long press shows the hint and clicks nothing. No script gives two of these at once.
- [ ] The first and the last row are reached by dragging alone, on every engine screen that scrolls.
- [ ] A touch on a running list stops it and presses nothing.
- [ ] With reduced motion on, a list stops as the finger lifts.
- [ ] A session recorded with drags plays back to the same frames.
- [ ] A mouse and a wheel behave as before.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the distance at its edge; what is left over between rows; the slowing, to its end.
- Property: a list's offset stays inside its ends for any touches.
- Integration: harness scripts for each case above.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line.)*
