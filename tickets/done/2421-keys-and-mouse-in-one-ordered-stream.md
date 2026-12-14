---
id: "2421"
title: "shuyi-app reads the keys and the mouse in one stream in the order they happened, so a click keeps a modifier let go after it in the same frame"
type: feature
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: ["2415"]
nick_input: none
completed: 2026-12-13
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

- [x] Shift down, the primary button down, Shift up in one frame give
  `Down(Shift)`, `PointerDown`, `Up(Shift)` in that order (a unit test
  of the merge), and the click's `held` has Shift's action.
- [x] A key A pressed and then a key B let go in one frame give A's
  `Down` before B's `Up` (a unit test of the merge), and a tap still
  gives its `Down` before its `Up`.
- [x] `keys::ordered`'s tests and the pointer reader's still pass, as the
  fallback's.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the merge of replayed events, on native and as the web's
  bundle orders them.

## Completion notes

- `crates/app/src/keys.rs`, the one file the engine lint lets read
  macroquad's keyboard: `InputStream` registers its own
  macroquad input subscriber and replays the frame's key downs (with
  Shift as each went down, repeats left out) and ups and mouse button
  downs and ups into `keys::Replay`, in order. `merge`, pure, builds the
  frame's events from them one by one, then what macroquad's per-frame
  sets know that the replay didn't hold, then the wheel; the characters
  typed follow. `poll_input` in `backend.rs` calls it in place of
  `keys::poll` and `PointerReader::events`.
- `pointer.rs`: `PointerReader::events` is split into `begin` (the
  place), a `PointerFrame` whose `press` and `release` take one button
  event by the reader's rules (a press outside the frame dropped, every
  press sent getting its release, a press of a button held releasing it
  first), its `buttons` (the old per-frame rules, from the sets) and
  `end` (the wheel, a lifted finger's `PointerLeft`). `events` stays,
  test-only, as the sets-alone path its tests read; they all pass
  unchanged. `keys::poll` and `keys::ordered` stay public and unchanged
  in what they give, over the new `keys::from_sets`.
- Deviation: the fallback to the sets is per event, not per frame. A
  frame with nothing replayed reads the sets alone, as the ticket says,
  but macroquad also lets go of every key and button with no event when
  the window loses focus (`window_minimized_event`) or the mouse leaves
  it, so whatever the replay missed in any frame comes from the sets
  after the replayed events. The back and forward buttons, which
  macroquad doesn't know, stay read from the frame's reading.
- Deviation: the pointer's place (`PointerMoved` or `PointerLeft`) now
  comes before the frame's key events, not after: the press needs it to
  know whether it is inside the frame.
- After review (CodeRabbit on the PR): the replay ignores miniquad's raw
  touch, which its default handler pressed a second time (macroquad has
  already queued the finger as the left button); the keys down are kept
  as the replay goes, so a modifier is let go with its last side at that
  event; a key the replay left down that macroquad let go with no event
  (a focus loss) is let go after it. Then the replay records the focus
  loss too (miniquad's minimize, where macroquad lets go of every key and
  button with no event of their own), and the frame starts from the keys
  down at the last frame's end, so those let go come where the focus
  loss came, before a click after the focus is back. The controllers'
  events go just before the frame's first mouse button press, so a
  click keeps what a controller holds, and after the keys otherwise, as
  before the stream (the last press of a key and a button held together
  owns the repeat). A primary press sent in a frame that a focus loss
  cuts short is taken back, so it is no click (a finger's place leaves
  too), and a new press after the focus came back holds only what is
  held then; the other buttons are let go as keys are; and a button macroquad restores
  as the mouse comes back into the window with it held (X11, which
  queues a release as it does) takes back the release sent and stays
  held.
- Tests: 21 of the merge in `keys/merge_tests.rs` (the shift-click's order
  and, through `Game::frame` with the toy game, its `held` holding the
  action Shift is bound to; a key pressed then another let go; a tap; a
  modifier let go with its last side; nothing replayed; what the replay
  missed; a press outside the frame; before the first game frame; the
  web bundle's order: repeats, Shift's own `shiftKey`, a touch as the
  left button, the side buttons `Unknown` to macroquad), and 2 in
  `keys.rs` (the replay's order and repeats; the sets' path).
- ADR-0213 point 5 still says `shuyi-app` gives the keys before the
  pointer, and names this ticket: an accepted ADR isn't edited, and the
  sentence names the ticket that changed it.
- Past the 1,000 lines planned with the review's fixes and their tests,
  under 1,500. It would split cleanly at the pointer reader's
  `begin`/`PointerFrame`/`end` refactor, landed first with its tests,
  then the replay and the merge.

Book: `site/content/learn/book/actions.md` says a Shift let go just after
the click, before the next frame, still makes a shift-click.
Skills: none, no schema, template, format or problem code changed.
Behaviour: shuyi-app: a frame's key and mouse button events come in the
order they happened (a click then a key let go keeps that order; a key
pressed then another let go too); the pointer's place comes before the
frame's key events.
No break: `keys::poll` and `keys::ordered` keep their signatures and
results; the game names neither (`gh search code --repo
ibasho-corp/visions-of-shuyi 'keys::poll'` and `'keys::ordered'` find
only its done tickets).
Follow-ups: 2422 (a press the frame pacer still keeps at a focus loss)
