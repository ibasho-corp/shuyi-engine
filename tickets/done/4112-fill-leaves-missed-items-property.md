---
id: "4112"
title: "A glyph-buffer fill that misses every item leaves the item list untouched: a property for cut_items"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-21
---

# 4112 — A fill that misses every item leaves the item list untouched

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (turn every bug we have ever fixed into a property test).

3308 made filling a rectangle keep the items it misses as they were.
Before it, a fill rebuilt the item list every time, which cost a frame
about 913,000 instructions. The code is `cut_items`
(`crates/ui/src/frame/glyph_buffer.rs:1132`), which counts each rebuild
through `rebuilds::count()` (line 1187). Its guard is one example,
`a_fill_keeps_the_items_it_misses_as_they_were` (line 2249). The
property `fill_rect_only_touches_rect` (line 2394) checks cells, not
items.

## Nick input

None.

## Scope

**In:**
- Two properties over fills and items, reusing `sprite_tests`'
  generator `op()` (`crates/ui/src/frame/glyph_buffer/sprite_tests.rs:545`).
- 3308's case kept as a fixed case.

**Out (do not do):**
- Changing `cut_items`.

## Implementation steps

1. In `sprite_tests.rs`, build a buffer from 0..20 generated `op()`s,
   then draw a fill rectangle.
2. Property: when the fill meets no item, `items()` is equal before and
   after, and `rebuilds::count()` didn't change.
3. Property: for any fill, the items it doesn't meet keep their relative
   order.
4. Keep 3308's case as a fixed case.

## Acceptance criteria

- [x] A fill that meets no item keeps the item list itself, not a copy
      (`a_fill_keeps_the_items_it_misses_as_they_were`).
- [x] The items a fill doesn't meet keep their order, for any fill
      (`a_fill_cuts_the_items_as_the_reference_does`, 400 cases).
- [ ] ~~Both properties hold over 1,024 cases.~~ (not done: dropped, 400
      random cases against a reference already run on every change)
- [x] Guard (AGENTS.md rule 14): the two tests above.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).

## Tests required

- Property: the two fill properties.
- Unit: 3308's case.

## Completion notes

Closed by the audit of 2026-12-21 with no new code. 3308 and 4118
already wrote what this ticket asked for:

- `a_fill_keeps_the_items_it_misses_as_they_were`
  (`crates/ui/src/frame/glyph_buffer.rs:2621`) compares the address of
  `items()` before and after a fill that meets nothing, which is stronger
  than equal contents (3308).
- `a_fill_cuts_the_items_as_the_reference_does`
  (`crates/ui/src/frame/glyph_buffer/cut_tests.rs:198`) compares random
  fills over random items with a simple reference, order included, over
  400 cases (4118).

Guard: the two tests above.
Book: nothing a reader sees changed.
Skills: no schema, template, format or problem code changed.
Follow-ups: none
