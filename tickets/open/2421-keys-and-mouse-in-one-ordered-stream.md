---
id: "2421"
title: "shuyi-app reads the keys and the mouse in one stream in the order they happened, so a click keeps a modifier let go after it in the same frame"
type: feature
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2415"]
nick_input: none
completed:
---

# 2421 — The keys and the mouse in one ordered stream

## Context

2415 made a click keep the actions held as it went down
(`PointerInput::held`,
[ADR-0213](../../docs/adr/0213-the-mouses-other-buttons-and-the-modifiers-are-keys.md)
point 5). `Game::frame` takes them where each `PointerDown` comes among
the frame's events, so the order of the events decides it. But
`shuyi-app`'s backend (`crates/app/src/backend.rs`, `poll_input`)
appends the frame's key events (`keys::poll`) before its pointer events
(`PointerReader::events`): macroquad gives each device's state per
frame, not one stream. So Shift held, the primary button pressed, then
Shift let go before the next frame reads as `Up(Shift)` then
`PointerDown`: a plain click. CodeRabbit found it on PR #902.

macroquad keeps miniquad's events in order for a subscriber
(`macroquad::input::utils::register_input_subscriber` and
`repeat_all_miniquad_input`), which `crates/app/src/focus.rs` already
replays into `keys::WindowHeard`.

## Nick input

None.

## Scope

**In:**
- A subscriber that replays the frame's key downs and ups and mouse
  button downs and ups in order, from which `poll_input` builds one
  list of `RawInputEvent`s in the order they happened, event by event:
  a key A pressed and then a key B let go in one frame give A's `Down`
  before B's `Up`, and a key tapped within the frame gives its `Down`
  before its `Up`. The pointer's events keep `PointerReader`'s rules (a
  press outside the frame dropped, every press sent getting its
  release), each where its button event came.
- `keys::ordered`, which works from the frame's sets of keys pressed and
  let go, puts every release before every press, so it can't give that
  order across keys: it stays only as the fallback for a frame whose
  events the subscriber didn't replay (none came, as on a frame after a
  lost focus), and the replayed stream replaces it otherwise.
- A pure function from the replayed events to the ordered list, tested
  without a window: a release after a press in one frame stays after
  it, for a key and a button alike.

**Out (do not do):**
- Text input (`get_char_pressed`), which stays after the keys.
- Pads, whose state is read per frame (`crates/app/src/pads.rs`).

**Estimated size:** about 400 lines (code 200, tests 150, docs 50).

## Implementation steps

1. Read ADR-0213, `crates/app/src/backend.rs` (`poll_input`),
   `keys.rs` (`poll`, `ordered`, `WindowHeard`), `pointer.rs`
   (`PointerReader::events`) and `focus.rs` (its subscriber).
2. Replay the key and mouse button events in order through one
   subscriber; keep the place and the wheel from the per-frame reading.
3. Build the list in `poll_input` from the replayed events, one by one,
   keeping the pointer reader's rules (a press outside the frame
   dropped, every press sent getting its release); fall back to
   `keys::ordered` and the per-frame pointer reading only for a frame
   with nothing replayed.

## Acceptance criteria

- [ ] Shift down, the primary button down, Shift up in one frame give
  `Down(Shift)`, `PointerDown`, `Up(Shift)` in that order (a unit test
  of the merge), and the click's `held` has Shift's action.
- [ ] A key A pressed and then a key B let go in one frame give A's
  `Down` before B's `Up` (a unit test of the merge), and a tap still
  gives its `Down` before its `Up`.
- [ ] `keys::ordered`'s tests and the pointer reader's still pass, as the
  fallback's.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the merge of replayed events, on native and as the web's
  bundle orders them.

## Completion notes

*(Filled in by the session that completes the ticket.)*
