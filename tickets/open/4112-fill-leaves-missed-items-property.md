---
id: "4112"
title: "A glyph-buffer fill that misses every item leaves the item list untouched: a property for cut_items"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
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

- [ ] Both properties hold over 1,024 cases.
- [ ] Making `cut_items` always rebuild (by hand) fails the first one.
- [ ] Guard (AGENTS.md rule 14): the proptest.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the two fill properties.
- Unit: 3308's case.

## Completion notes

*(Filled in by the session that completes the ticket.)*
