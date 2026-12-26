---
id: "4196"
title: "The engine's question, key-choice and name boxes hold their text: a long question wraps, a translated choice stays inside its box, and a refused name says why"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4196 — The engine's boxes hold their text

## Context

Found by the audit of 2026-12-22, worked out from the code by counting
cells, not run. Three boxes lose text.

1. **A question wider than the console.** `ask::glyph::rect`
   (`crates/ui/src/widgets/ask/glyph.rs:52`) makes the box as wide as its
   widest line plus 4, always 6 rows tall. `Rect::centered_in` lets a
   larger box hang out on both sides. So the border goes first, then the
   first and last letters. Counts on a 48-cell console (the short path's
   default size):
   - The German question before a reset of every setting, 45 cells: a 49-cell
     box;
   - Hello, Grid's delete question with a 12-letter name is exactly 48. A
     name in full-width letters goes past it, since the name limit counts
     characters.

   With the shipped English nothing is cut. A translation, or a game's own
   longer question, is.
2. **A key's choices.** The box is a fixed 12 cells (`CHOICE_W`,
   `crates/ui/src/screens/key_bindings/glyph.rs:77`), and the line in
   focus is padded with `format!(" {choice:<inner$}")` (line 525), which
   counts characters. The Japanese `変更する` is 4 characters and 8 cells:
   the bar takes 14 cells where 10 fit, over the border and 3 cells past
   it. Any label over 9 cells runs into the border. `text::pad_cells`
   exists for this. The only test of the fit counts the letters of the
   English words.
3. **A refused name.** When a name is taken, or there are too many
   profiles, the name box stays open and the screen sets a message
   (`refused`, `crates/ui/src/screens/profiles.rs:528`). The painter puts
   it under the profiles' panel and then paints the box over it
   (`screens/profiles/glyph.rs:93-107`). On a 100 by 32 console the typing
   box covers it with 1 to 6 profiles, and the letter grid always does.
   The player hears a refusal and never reads why. The tests read
   `s.message()`, not the frame.

Earlier fixes of this class (3210, 3212, 3225 and 3813, done) were each
for one panel at one size, so none of them reached these boxes.

## Nick input

None.

## Scope

**In:**
- **The question wraps** (`text::word_wrap`) to the console's width less
  the border and margins. A question of one line gives the box it has
  today. The answers stay on one line if they fit, else each has a row of
  its own. The hit areas and the focus bar follow them.
- **Too tall for the console:** the answers always show. The question
  keeps the lines that fit, and its last one is cut with `…`.
- **A yes/no's line of keys** stays on one line: styled text can't wrap
  yet.
- **The choices box** is as wide as its widest label in cells needs, never
  under today's 12, and stays inside the panel. A label wider than the
  panel is cut (`draw::cut`). The bar is padded in cells.
- **The name boxes say the refusal.** `TypingView` and `GridView` gain an
  optional message (both are `#[non_exhaustive]`). `ProfilesScreen::view`
  puts it there while a name box is open, and leaves
  `ProfilesView::message` for the list. The typing box shows it in place
  of its hint, the grid on the blank row between the name and the letters,
  each cut to the box. Neither box grows. Changing the name clears it, and
  the hint comes back.
- **A game's own painter** of the profiles screen has to read the new
  field: a `Behaviour:` line says so.

**Out (do not do):**
- Yes/no answers to click (4134 does it).
- The letter grid on a 15-row console, whose last row lies under the help
  line (2371 does it).
- Moving the choices box onto the `Menu` widget: its place under the slot
  and its sounds differ, and it saves few lines.
- Wrapping the options rows (4109 does it).

**Estimated size:** about 550 lines (code 200, tests 330, docs 20).

## Implementation steps

1. In `ask/glyph.rs`, one private function works out the layout: the
   question's lines, each answer's place, and the box. `rect` and
   `paint_looking` both use it. `HEIGHT` stays the height of a question of
   one line.
2. In `key_bindings/glyph.rs`, take the width from the labels, and use
   `pad_cells` and `cut`.
3. The message in the two views, their painters in
   `widgets/name_entry/glyph.rs`, and `ProfilesScreen`.
4. Search `crates/ui/src` for a `format!` that pads with `:<` or `:>`
   text a player sees, and mend each one found.

## Acceptance criteria

- [ ] The 45-cell question on 48 by 24 shows every word inside a whole
      border, and both answers can be clicked.
- [ ] The key choices with `変更する` and with a 14-cell label stay inside
      the box, at each side of the panel.
- [ ] A taken name on 100 by 32, 48 by 24 and 50 by 15, in the typing box
      and in the grid: the painted cells hold the message. Typing another
      letter brings the hint back.
- [ ] Every existing snapshot of a question, of the English choices and of
      a name box with no message is unchanged.
- [ ] **Guard:** a property test over random questions and answers
      (narrow, wide and long) and consoles of 20 to 100 by 10 to 40: the
      box is inside the console, every answer has a hit area inside the
      box, and every word of the question is painted unless the box is as
      tall as the console. And a source scan that fails on a width given
      by `format!` in a painter (`*/glyph.rs`), with a short list of the
      ones that pad a number.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-ui`'s clippy and tests pass locally.

## Tests required

- Unit: answers on one line and stacked; a question too tall; the choices
  at the panel's right and bottom edges.
- Property: the guard.
- Snapshot: a two-line question at 48 columns; the typing box and the grid
  with a message.

## Completion notes
