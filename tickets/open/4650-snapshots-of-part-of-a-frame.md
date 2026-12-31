---
id: "4650"
title: "A snapshot of part of a frame, and one of its sprites alone"
type: feature
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/ui/src/frame/snapshot.rs"]
---

# 4650 — A snapshot of part of a frame, and one of its sprites alone

## Context

Found by an audit of the game's code on 2026-12-31, read at the game's `main`
`d3f0d2e92`, which builds on engine 0.1.0. Line counts leave out blank lines
and comments.

1. **The game ticket:** none yet. The game's follow-up deletes its two
   functions once its pin has this.
2. **The job in one sentence:** a test keeps a picture of the one panel it is
   about, so a change elsewhere on the screen doesn't rewrite its file.
3. **The friction numbers:** no friction review. The game wrote both parts
   itself in `crates/ui/src/harness.rs` (`snapshot_of` and `sprites_of`,
   about 80 lines with their helpers, and their tests). A search for the two
   names finds 51 and 25 lines. One change of the game's screen shape
   rewrote about 26,000 snapshot lines, because most snapshots hold the
   whole frame.
4. **The generic shape:** `GlyphBuffer::to_snapshot`
   (`crates/ui/src/frame/snapshot.rs:136`) for a rectangle of the frame, and
   for the frame's sprites with no cells.
5. **An example from a game that isn't tactics:** a platformer keeps a
   snapshot of its score panel, and a list of the sprites of one jump.

## Nick input

None.

## Scope

**In:**
- **`GlyphBuffer::to_snapshot_of(&self, area: Rect, palette: &Palette) ->
  String`**: the cells and the items that `area` covers, in `to_snapshot`'s
  format, the area's top left at `(0, 0)`. Items are clipped and moved. A wide
  character that an edge cuts is a space. The part of `area` off the frame is
  blank, and `area` is first cut to 1,000 cells a side, so that a wrong one
  can't ask for gigabytes. `blit` leaves the backdrop, the veil, the
  transition note and the shake behind: this copies them. The backdrop's
  window is cut to `area`; its scene is printed whole, as `to_snapshot` does.
- **`GlyphBuffer::to_sprite_snapshot(&self, palette: &Palette) -> String`**:
  one line for each sprite in drawing order, written by the function that
  writes the overlays section (`sprite_line`), so there is one form of the
  line. Text runs are left out. With a backdrop, a header line and the
  scene's sprites that its window shows.
- **On the `Harness`:** `snapshot_of(area)` and `sprite_snapshot()`, beside
  `snapshot()`.
- Additive only. The game's sprite lines have another form today, so its
  snapshots are recorded again when it moves; say so in the notes.

**Out (do not do):**
- Reading rows, text and items in code: 3204.
- Changing what `to_snapshot` prints.

**Estimated size:** about 350 lines (code 120, tests 180, docs 50).

## Implementation steps

1. Write the area's snapshot over `blit`, with its tests.
2. Write the sprites' snapshot over `sprite_line`.
3. Add the two `Harness` methods and the docs (the book's testing chapter,
   `skills/shuyi-test/SKILL.md`).

## Acceptance criteria

- [ ] `to_snapshot_of` of the whole frame equals `to_snapshot`.
- [ ] A change to a cell or an item outside the area changes nothing in its snapshot (a backdrop's scene is printed whole, so it may).
- [ ] A changed picture that no cell shows changes a line of the sprite snapshot.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: an area at each edge and off the frame; a cut wide character; a
  sprite cut by the area; a frame with a backdrop; one with a veil, a
  transition note and a shake.
- Property: `to_snapshot_of` never panics for any area.
- Snapshot / integration: one of each over the toy game.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
