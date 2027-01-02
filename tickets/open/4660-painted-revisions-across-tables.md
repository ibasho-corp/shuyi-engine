---
id: "4660"
title: A painted picture's revision never names two pictures when the frame is made anew or the picture is assigned whole
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["4183"]
nick_input: none
completed:
---

# 4660 — A painted picture's revision never names two pictures when the frame is made anew or the picture is assigned whole

## Context

Found while working 4183, by reading the code; not run in a window.
`PaintedTextures::texture` (`crates/app/src/painted.rs`) uploads a
painted picture (ADR-0078) only when its revision or its size differs
from the texture's. 4183 gave `PaintedTable` a floor, so a picture taken
out and put in again has a revision past the old one. Two ways are left
for a revision to come back with other pixels, and the window then shows
the old ones:

1. **A new table.** When the player picks another text size,
   `Game::sync_text_size` (`crates/ui/src/game.rs`) makes a new
   `GlyphBuffer`, whose table is empty and whose floor is 0. The renderer
   and its textures live on. A skin that puts a picture of the same id
   and size in the new table, painted as many times as the old one, has
   the old revision. 2376 makes a new buffer on a window's resize too.
2. **A picture assigned whole.** `*table.get_mut(id)? = Painted::rgba(..)`
   brings the new picture's own revision. So does `clone_from` on it.
   `get_or_insert_with`, `insert`, `update` and `tagged_or_insert_with`
   lend the same `&mut Painted`. The test
   `another_picture_at_the_same_revision_doesnt_repeat`
   (`crates/platform/src/app/rest/tests.rs`) does it.

No engine code does the second.

**From 4620 (done):** the window drops every painted texture when it draws a
buffer of another size or glyph scale (`PaintedTextures::start_frame`), so
it no longer shows old pixels after the first way's text size change; the
revision still comes back for any other reader of it. A revision now also
says which part to upload (`Painted::written_since`): a picture assigned
whole brings its own record of what was written, so the second way can
leave old pixels around an uploaded rectangle too, not only at an equal
revision.

## Nick input

None.

## Scope

**In:**
- A new buffer `Game` makes in place of its own starts its table's floor
  past every revision the old table had, its floor included.
- A picture can't be put in the table with a revision of its own through
  a borrow: the table lends one that reads and writes its pixels, palette,
  mask and tag, and can't be assigned.

**Out (do not do):**
- A global counter for revisions (ADR-0078 rejected it: no atomics on
  some targets).
- How much of a picture is uploaded, and for how long its texture is kept
  (4620).

## Implementation steps

1. Write the failing tests: a text size changed between two drawings of a
   picture painted once each, over the fake window of
   `crates/ui/src/game/transition_tests/pictures.rs`.
2. `PaintedTable`: a crate-private way to start a table past another's
   revisions, used wherever `Game` replaces its buffer.
3. The borrow: a `PaintedMut<'_>` that derefs to `Painted` for reading and
   has the writing methods, in place of `&mut Painted` in the table's
   public methods. It is a break: a `Breaking:` line with its migration.
   If it costs games more than it guards, say so in the notes, and
   document on `get_mut` that a whole picture goes in with `insert`.
4. ADR-0078 §2's promise then holds for the frame's whole life, not only
   its table's: say so there.

## Acceptance criteria

- [ ] After a text size change, a picture of the same id, size and count
      of writes as the old table's has another revision.
- [ ] Assigning a picture through a borrow of the table doesn't compile,
      or the notes say why it was left and where it is documented.
- [ ] No existing snapshot changes, but those of a text size changed in
      play that show a painted picture.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: `a_window_never_shows_a_pictures_old_pixels`
  (`crates/ui/src/game/transition_tests/pictures.rs`) with text size
  changes among its steps.
- Unit: the floor of a table that follows another.

## Completion notes

*(Filled in by the session that completes the ticket.)*
