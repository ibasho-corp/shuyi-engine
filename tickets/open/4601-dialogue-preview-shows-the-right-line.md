---
id: "4601"
title: "The dialogue preview shows the line on screen after any reply, keeps its place when the file is saved, and its line box can be corrected with Backspace"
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

# 4601 — The dialogue preview shows the right line

## Context

Found by the audit of 2026-12-22, read in the code. The dialogue preview
(`crates/ui/src/dialogue/preview.rs`, ticket 2586, done) is the program a
writer keeps open beside a `.dlg` file. Its strip says which line of the
file is on screen. Five things go wrong.

1. **After any reply but the first, the strip names the wrong line.**
   `follow` (line 546) looks for the line on screen in the scene's text
   boxes, worked out with `&[]` for the replies taken, which means the
   first of each choice. The lines of a second reply aren't in that list,
   so the place stays at the box before the choice, and the strip prints
   that line's number beside the new line's direction. The Lines tab marks
   the wrong row. If the reply has a `@set` that a later `@if` reads, the
   rest of the scene can be wrong too.
2. **A save throws the writer out of that reply.** A change on disk or a
   switch starts the scene again from the stale place, on the first
   reply's side (`read_files`, line 367, and `switch`, line 712). 2586
   recorded the first-reply rule for the Lines tab and the reload as a
   known limit. This ticket lifts it. The wrong strip was not recorded.
3. **An edit elsewhere restarts the scene.** `read_files` compares whole
   `ParsedScene`s, which hold line numbers, so a line added to an earlier
   scene of the file restarts the one playing. A box added above the
   current one brings it back one box early, though a line's id is made to
   survive a move.
4. **Backspace closes the line box.** `type_line` (line 744) reads the
   frame's actions before its typed text. The template, every example and
   every step of the book's game bind Cancel to `Backspace` and `x`, and
   Confirm to `z` and `Space` among others. So a writer who types `12` and
   presses Backspace to mend it loses the box, and `z` jumps. The unit
   test sends keys with no actions, which a real frame never has. The
   options screen's volume box reads actions only when a pad opened it,
   and the name box reads none.
5. **The note is painted under the rows.** `paint_tabs`
   (`preview/glyph.rs:87`) prints the note one row down and then the list
   over it. On the Lines tab after a scene ends, the first text box covers
   the start of "The scene is over…" and its end sticks out.

## Nick input

None.

## Scope

**In:**
- **`DialoguePlayer` remembers the replies taken:** `replies() -> &[usize]`,
  added to in `choose`. `from_text_box_with` fills it as it goes.
- **The preview uses them everywhere.** `Showing` and `Play` (both
  `#[non_exhaustive]`) carry the replies, `Showing::of` fills them,
  `Play::player` passes them on, and every `text_boxes_with` and
  `text_box_at_with` in `preview.rs` takes them. A game's screen that
  builds `Showing` by hand gives none, and gets today's behaviour.
- **A reload compares the steps,** not the line numbers, and finds the new
  place by the shown line's id. A reworded line has a new id: then the old
  place is used, as today. A reply that is gone falls back to the first.
- **The line box** takes Confirm and Cancel from the actions only in a
  frame in which no key went down, and the cursor's steps only in a frame
  with no typed text. So a pad works as before, the arrows step, and every
  letter and Backspace is the box's. It calls `ctx.takes_text()` while it
  is open, as the name box does.
- **The note has a row of its own** above the list, and the list gets one
  row less. A tab with one row keeps the note under it.
- **From 3232 (done):** the line box is a `TextField`, and the bullet above
  on its keys and `takes_text` is built, with its Harness test
  (`keys_in_the_line_box_are_its_own_before_they_are_actions` in
  `examples/hello-grid/tests/it/preview.rs`).
- **Either order with 4335:** if 4335 is done, the replies come from its
  cursor. If not, `DialoguePlayer` keeps the list, and 4335 moves it.

**Out (do not do):**
- A log of the lines read, and jumping back in it (3252 did it).
- The words of the note when every file is broken.

**Estimated size:** about 550 lines (code 180, tests 350, docs 20).

## Implementation steps

1. Write a Harness test on a game with the template's keymap that presses
   real keys, and see it fail.
2. `type_line`, then the note.
3. `DialoguePlayer::replies`, `Showing`, `Play`, and the calls in
   `preview.rs`.
4. `read_files`: compare `scene`, find by id. A change that only moves
   lines still refreshes the strip's number.
5. `skills/shuyi-dialogue`'s part on the preview, and
   `site/snippets/src/preview.rs`.

## Acceptance criteria

- [ ] A scene with two replies: after the second is picked, the strip
      names the reaction's own line, and the Lines tab marks its row.
- [ ] Saving the file there, with a word changed further down, shows the
      same line again.
- [ ] A line added to an earlier scene of the file leaves the player as it
      was, and the strip's number moves by one.
- [ ] A box added above the current one: the same words are on screen.
- [ ] Real keys `1`, `2`, Backspace leave `1` in the box, still open. `x`
      and `z` are refused with the Denied sound. Enter jumps, Escape
      closes, and a pad's Confirm, Cancel and D-pad work as before.
- [ ] After a scene ends, the Lines tab shows the whole note and the whole
      first row.
- [ ] **Guard:** the Harness test with the template's keymap, and a
      property test over scenes with replies and `@set`: the box the
      preview says it is at is always the line the player shows.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-ui`'s clippy and tests pass locally.

## Tests required

- Unit: `replies()` after a start from a text box, after `choose`, and
  after a skip.
- Integration: the Harness flows above, over a folder that changes.
- Snapshot: the Lines tab with a note and two boxes, and the Switches tab
  with a note and two switches.

## Completion notes
