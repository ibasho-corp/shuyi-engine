---
id: "4197"
title: "A menu takes a whole frame's pointer and keys in one call, in one order, so no screen can forget the mouse"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4197 — A menu takes a whole frame in one call

## Context

Found by the audit of 2026-12-22 by two auditors on their own, read in the
code.

`Menu` (`crates/ui/src/widgets/menu.rs`) takes one action at a time
(`handle_with_sound`) and the pointer apart (`point_with_sound`). So each
screen with a menu writes the loop that joins them. Seven copies were
read, of 5 to 15 lines each, and they disagree:

| Order | Where |
| --- | --- |
| Pointer, then keys | `screens/run.rs:112`, `screens/levels.rs:309`, `screens/layout_picker.rs:264` |
| Keys, then pointer | `debug.rs:263`, the toy's lobby (`toy.rs:1184`), Hello, Grid's title and end (`examples/hello-grid/src/screens.rs:175` and `:429`) |

In a frame that has a hover onto another row and a Confirm, the engine's
pause menu picks the hovered row, and Hello, Grid's title the old one.

**Forgetting the pointer compiles and passes the tests.** The debug view
(`DebugViewScreen::update`, `crates/ui/src/debug/view.rs:203`) reads
`input.actions` alone. Its painter records its rows as hit areas, so the
cursor turns into the hand over them, and a click does nothing. The debug
menu that opens it takes clicks since 2405 (done). The template's title
and the examples' have the same fault.

`PopupMenu` (`crates/ui/src/widgets/popup.rs:138`) has the same two calls
and plays no sound, where a `Menu` with the same rows plays Move, Select
and Cancel.

The book
(`site/content/learn/book/actions.md:180`) and `shuyi-input` name the two
calls.

## Nick input

None.

## Scope

**In:**
- **`Menu::update(&mut self, input: &FrameInput<A>, audio: &mut
  AudioQueue<V>) -> Option<MenuEvent<T>>`:** the pointer first, then each
  action in turn, with the sounds. It stops at the first event, and its
  doc says so and why: a choice ends the frame.
- **`PopupMenu::update`**, the same, with the sounds of a `Menu`, giving
  `Popup`. Its existing `handle` and `point` stay silent and as they are.
- **The seven copies move onto it, and so does the debug view:** a click on
  a channel turns it on, and one on Slow motion steps the speed. Each
  screen keeps its own `match` on the event.
- **Cancel where a menu has none.** The lobby, and Hello, Grid's title and
  end, ignore `Cancelled` today and go on with the frame. Build those
  menus with `without_cancel()`, so a Cancel can't swallow a Confirm after
  it in the same frame, and plays no sound where it does nothing. If a
  screen's snapshot or sound test disagrees, say so in the notes.
- `handle_with_sound` and `point_with_sound` stay, for a screen that
  splits its input, as the profiles screen does.
- **Docs:** the book's paragraph and `shuyi-input` name the one call.
- **Either order with 4552** (the `shuyi-screen` skill's worked menu): if
  4552 is done, its `example/menu.rs` and its section *A menu* take
  `update` in place of the two calls; if not, nothing to do (4552 writes
  the menu with `update`).
- **Either order with 4588** (Hello, Grid's end is the engine's `RunOver`):
  if 4588 is done, Hello, Grid has its title's menu alone to move; if not,
  move both, and 4588 removes the end's.
- **From 3230 (done, ADR-0266):** its `Widget` trait has the provided
  method, `Widget::update(ctx, input) -> Handled`: the pointer first,
  then each action, stopping at an event that ends the widget's turn
  (`Chosen`, `Cancelled`, `Done`) and going on after a `Changed`.
  `Menu`'s and `PopupMenu`'s own `update` take the same order and agree
  with it, in the property test beside 3230's
  (`widgets/contract/tests.rs`).

**Out (do not do):**
- A whole screen with a menu in the `shuyi-screen` skill (4552 does it).
- The titles of the template, Snake, Trails and the book's box pusher
  (4083 does it, with an engine title screen).
- The debug screens' Back mark, or leaving them by the mouse.
- `Ask`: the screens that use it read other input beside it.

**Estimated size:** about 450 lines (code 120, tests 230, docs 100). The
loops give back about 40 lines. The gain is one order and one call, not
fewer lines.

## Implementation steps

1. Write `Menu::update` with its property test.
2. Move the three screens that take the pointer first. Nothing changes.
3. Move the four that take the keys first, and the debug view.
4. `PopupMenu::update`, and move whichever engine or example screen drives
   a pop-up with its two calls.
5. The book and `shuyi-input`.

## Acceptance criteria

- [ ] A property test: over random frames of actions and a pointer,
      `update` gives the event, the focus and the sounds of
      `point_with_sound` followed by `handle_with_sound` for each action
      up to the first event.
- [ ] A frame with a hover onto row 2 and a Confirm chooses row 2 in the
      pause menu, the lobby and Hello, Grid's title.
- [ ] A Harness test clicks a channel's row in the debug view and it is
      on. A click on Slow motion gives `1/2x`.
- [ ] Moving through a pop-up menu plays Move, and choosing plays Select.
- [ ] **Guard:** a source scan over `crates/ui/src` and `examples` fails on
      a file that calls `handle_with_sound` on a menu and never
      `point_with_sound` or `update`.
- [ ] The completion notes have a `Behaviour:` line for the screens that
      took the keys first, and for the pop-up's sounds. The worker first
      searches the game for `PopupMenu`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: a frame with a click and a Confirm; a Cancel then a Confirm with
  and without `without_cancel`; a click outside a pop-up.
- Property: the first criterion.
- Integration: the debug view by clicks; every existing pointer test of
  the moved screens, unchanged.

## Completion notes
