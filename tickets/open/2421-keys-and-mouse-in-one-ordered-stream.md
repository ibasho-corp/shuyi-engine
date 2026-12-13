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
  ordered list of `RawInputEvent`s: the keys' as `keys::ordered` gives
  them, the pointer's by `PointerReader`'s rules, interleaved as they
  came.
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
3. Merge them in `poll_input`, so the keys' and the pointer's events
   come in the order they happened; keep each reader's own rules (a
   tap's release after its press, a press outside the frame dropped,
   every press sent getting its release).

## Acceptance criteria

- [ ] Shift down, the primary button down, Shift up in one frame give
  `Down(Shift)`, `PointerDown`, `Up(Shift)` in that order (a unit test
  of the merge), and the click's `held` has Shift's action.
- [ ] The keys' and the pointer's existing tests still pass unchanged.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the merge of replayed events, on native and as the web's
  bundle orders them.

## Completion notes

*(Filled in by the session that completes the ticket.)*
