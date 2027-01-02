---
id: "4198"
title: "The mouse reaches every row of a scrolled list: the wheel scrolls Options, Key bindings and the level select, hover never moves the list, and a run of locked rows doesn't stop the wheel"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4198 — The mouse reaches every row of a scrolled list

## Context

Found by the audit of 2026-12-22, traced in the code and not run.

**1. Hover drags the list, and the wheel is dead.** The painters of
Options, Key bindings and the level select keep no window. Each asks
`window_for` with a first row of 0 (`screens/options/glyph.rs:137`,
`screens/key_bindings/glyph.rs:263`, `screens/levels/glyph.rs:56`). Once
the list scrolls, that puts the row in focus on the *last* row shown
(`widgets/list.rs:252` says so). But hover moves the focus.

The case: 40 levels open on a 50 by 15 console, 8 shown, focus on row 39.
Rows 32 to 39 show. The pointer moves onto the second one, row 33. Now
rows 26 to 33 show, and row 27 is under the pointer. The next pixel of
movement focuses 27, and the list jumps again, until it is at the top.
The rows below can't be reached by mouse: `OptionsScreen::point` and
`KeyBindingsScreen::point` never read the wheel, and `LevelSelect::menu`
never calls `showing`, so `Menu::wheel` returns early.

When a list scrolls: the level select from 24 rows on 100 by 32, 16 on 48
by 24 and 9 on 50 by 15; Options past 26 lines and 18 lines on the first
two; Key bindings on 50 by 15 from six actions.

**2. Locked rows stop the wheel for good.** When the window a notch asks
for holds no row the focus may stop on, `ListCursor::scroll_by`
(`widgets/list.rs:203-220`) changes nothing, so the next notch asks for
the same window. With 3 rows shown, row 0 open, 1 to 5 locked and 6 open,
one notch at a time never passes row 0, while the Down key goes to row 6
in one press. A test pins it (`list.rs:558`). The level select meets this
as soon as its wheel works: its locked levels lie between the open ones
and its Options row.

Ticket 2409 (done) gave lists the wheel and left these screens out because
they "don't scroll". They do since 3225 and later work, and nothing
failed when they began to.

A player on the keys is not hit. One with a mouse alone is.

## Nick input

None.

## Scope

**In:**
- **The screen keeps the window's first row,** and the painter starts from
  it: `first_shown` on `OptionsView` and `KeyBindingsView` (both
  `#[non_exhaustive]`). `MenuView` has one, which `levels/glyph.rs` stops
  overwriting. In Options and Key bindings it counts lines, the blank ones
  and the headings too.
- **The painter says what it showed.** Only the skin knows how many rows
  fit. It records the lines shown and how many there are beside its hits,
  under the widget's key (`GlyphBuffer::list_shown`). `Game` hands the last
  frame's to the screens in `FrameInput`, as it looks up hits in the frame
  the player saw (`game.rs:885`). They are cleared with the hits and never
  show in a snapshot.
- **The wheel** over one of the three lists scrolls it by a line a notch,
  through `ListCursor::scroll_by`.
- **Hover never moves the window,** since a row under the pointer is in
  it. The keys move it only as far as they must.
- **`scroll_by` passes a run of rows the focus may not stop on.** When the
  wanted window holds none it may, it goes on the same way to the first
  window that does, and returns `false` only when there is none that way.
  `browsing_disabled` stays the way to read the locked rows themselves.
- **A game's own painter** that records no list keeps today's behaviour.
- **Either order with 4108:** if 4108 is done, Profiles scrolls with a
  window of its own: keep its first row in the screen and record its list
  as the other three do. If not, nothing to do (4108 builds Profiles'
  scroll this way).

**Out (do not do):**
- A bar to drag (4135 does it), and scrolling these lists by a finger.
- The Back mark and the rest of the screens by pointer (4134, done).
- The Key bindings screen's focus on a grid cursor (2354 does it).
- One shared hit-to-row function for the widgets: the screens' own ones
  stay.

**From 4643 (done):** the layout picker shows only the panels that fit,
with `▲` and `▼` on their right border, and keeps no window either
(`Places` in `crates/ui/src/screens/layout_picker/glyph.rs`): on a small
console the mouse alone can't reach a hidden layout. Give it the wheel as
the other lists.

**Estimated size:** about 700 lines (code 260, tests 390, docs 50).

## Implementation steps

1. Write the property test below and see it fail on today's code.
2. `list.rs`: `scroll_by`, its doc and the pinned test.
3. `GlyphBuffer::list_shown`, cleared where hits are, and the way to
   `FrameInput`.
4. The level select: `first` in its `Place`, and a way for `Menu` to take
   a first row and a count of rows shown.
5. Options and Key bindings: the first line kept in the screen, given to
   the view, moved by the wheel.
6. The book's words on the wheel, and the module docs of the three
   painters, which say what a game's own painter records.

## Acceptance criteria

- [ ] The case above: a hover onto row 33 leaves rows 32 to 39 shown.
- [ ] On each of the three screens, at 100 by 32, 48 by 24 and 50 by 15,
      wheel notches bring the first and the last row into view, and a
      click then does what Confirm does there.
- [ ] With 3 rows shown, row 0 open, 1 to 5 locked and 6 open, one notch
      shows row 6.
- [ ] **Guard:** a Harness property over the screens that scroll, list
      lengths, console sizes and pointer paths: a hover onto a row shown
      never changes the first line shown, and enough notches show the last
      row the focus may stop on, and back the first. A source scan fails
      on a painter that calls `window_for` with a first row of 0 written
      in the call.
- [ ] A unit property: repeating `scroll_by(1)` shows the last enabled
      row, for random masks and window sizes. The property that the focus
      is in the window and enabled still holds.
- [ ] A screen opened with its focus far down shows what it shows today.
- [ ] The completion notes have a `Behaviour:` line for the window under
      the keys and one for `scroll_by`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-ui`'s clippy and tests pass locally.

## Tests required

- Unit: `scroll_by` past locked rows, both ways; a list that shrinks under
  a kept first row; a view with a first row past its end.
- Property: the two above.
- Integration: each screen by the wheel alone; a level select with 4 open
  levels of 40 and an Options row.

## Completion notes
