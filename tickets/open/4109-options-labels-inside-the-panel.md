---
id: "4109"
title: "The options skin paints every label whole with its arrows inside the panel, held by a property over generated views, fixing the overflow at labels of 38 cells or more"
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

# 4109 — The options skin keeps every label and its arrows inside the panel

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (turn every bug we have ever fixed into a property test).

The Options panel is a fixed `Rect(20, 3, 60, 20)`
(`crates/ui/src/screens/options/glyph.rs:32`), labels start at
`LABEL_DX = 4` (line 34), and `value_dx` (lines 145-153) is
`max(30, 4 + longest + 2)`. The right arrow `►` sits at
`value_x + text_cells(value) + 1` (lines 256-258), and a volume value is
about 14 cells. So `►` reaches the panel's right border at a label of
about 38 cells: 19 Japanese characters. Nothing clamps it, and a
translation reaches it.

3226 made the value column leave room for the longest label, and 2257
made the text checks count cells; both were tested by example (labels of
24, 25 and 32 cells; 2257's 82-cell case). No proptest exists under
`crates/ui/src/screens`.

## Nick input

None.

## Scope

**In:**
- A property over generated Options views on the PC and small consoles.
- A fix: a label too long is cut with an ellipsis so the value and its
  arrows fit inside the panel (the technical choice: widening the panel
  would not fit the small console and would move every snapshot).
- A property that `GlyphBuffer::print` advances by `text_cells(s)`
  (2257's class).
- **Either order with 3293:** if 3293 is done, generate its title plate
  over the panel too; if not, nothing to do (3293 adds the plate to
  this generator).
- **Either order with 4108:** if 4108 is done, put this generator into
  its `layout_props.rs` Options case; if not, nothing to do (4108 adds
  this generator to its module when it lands).

**Out (do not do):**
- The panel's place and scrolling across console sizes (4108).
- Other screens' rows.

## Implementation steps

1. In `crates/ui/src/screens/options/glyph.rs`'s tests, write a proptest.
   Generator: 1..12 rows; labels of 0..45 cells mixing ASCII and wide
   characters; every value kind the Options view holds; the focus on
   any row; the PC console and the tests' `SMALL` (48 by 24, line 273).
2. Property: each label is painted from `LABEL_DX`, whole or ending in
   the ellipsis; a focused row's `◄` comes after its label; all values
   start at one column; every painted cell is inside the panel's inner
   rect.
3. Fix: cut a label at `inner width - value room` cells with `…`, where
   the value room is the widest value plus its two arrows.
4. Add a property in `crates/ui/src/frame/glyph_buffer.rs`'s tests:
   `GlyphBuffer::print` (line 1308) returns `text_cells(s)` and
   touches exactly that many cells, for generated mixed-width strings
   that fit the row.
5. Keep as fixed cases: labels of 24, 25 and 32 cells (3226); 2257's
   82-cell case; a 38-cell label with a volume value.

## Acceptance criteria

- [ ] A 38-cell label with a volume value paints `►` inside the panel.
- [ ] Both properties hold over 512 cases, and the options property
      fails on today's code (checked before the fix).
- [ ] The fixed cases pass, and the existing Options snapshots are
      unchanged for labels that fit.
- [ ] Guard (AGENTS.md rule 14): the proptest in `options/glyph.rs`.
- [ ] The completion notes have a `Behaviour:` line (a long label is cut
      with an ellipsis).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the options row property; the `print` advance property.
- Unit: the fixed cases in step 5.
- Snapshot: a 38-cell label, cut.

## Completion notes

*(Filled in by the session that completes the ticket.)*
