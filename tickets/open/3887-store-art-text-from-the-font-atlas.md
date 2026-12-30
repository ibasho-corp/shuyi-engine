---
id: "3887"
title: "Store art can draw a line of text from the game's font atlas on an output"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: ["3493"]
nick_input: none
completed:
---

# 3887 — Store art can draw a line of text from the game's font atlas

## Context

3493's `cargo shuyi store-art` draws no text: a title is the game's logo
picture. It leaves text drawn from the font atlas to follow 2580 (done),
which made `shuyi_cli::glyph_tiles::stamp_glyphs` and `Clear` public.
This is that follow-up, for a game with a font and no logo picture yet.

## Nick input

None.

## Scope

**In:**
- In `store_art` of `shuyi.ron`, an optional `text`: the line, the font's
  folder (`atlas.ron` and `atlas.png`) and a palette color by name.
- `store-art` stamps it where the logo would go, scaled by a whole number,
  with `glyph_tiles::stamp_glyphs`, when there is no `logo`. A glyph the
  font lacks fails with `stamp_glyphs`'s message.
- `store-art.ron` records the text's place, and 3493's test that walks
  every output pixel back to its source covers a stamped pixel too.

**Out (do not do):**
- Line wrapping, more than one line, or any font that is not the game's
  atlas.
- Changing `stamp_glyphs`.

## Implementation steps

1. Read `store_art.rs` as 3493 left it and `glyph_tiles::stamp_glyphs`.
2. The `text` part, its check, and the stamp; tests first.
3. `skills/shuyi-ship/SKILL.md`, *Store art*, says it.

## Acceptance criteria

- [ ] With `text` and no `logo`, every output of 3493's sizes has the line
      on it, in the named color.
- [ ] With a `logo`, the outputs are as 3493 makes them.
- [ ] A glyph the font lacks fails and names it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, or the completion notes have a `Skills:` line saying why not.
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the line's place and color on a fixture shot; a missing glyph;
  `logo` winning over `text`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
