---
id: "3889"
title: "An id space with no table: tags collected from rows, each with a dense number"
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

# 3889 — An id space with no table: tags collected from rows, each with a dense number

## Context

Left by 3848 ([ADR-0270](../../docs/adr/0270-tables-of-rows-keyed-by-id.md)).
A `RowRef<T>` names a row of a table. Some ids have no row: an item says
`tags: ["wood", "fuel"]`, and a recipe asks for any item tagged `"fuel"`.
The tag exists because some row carries it. Wurmvor Idle
(https://github.com/ibasho-corp/wurmvor-idle, read 2026-12-30) has three
such spaces (item tags, tool kinds, equipment slots) and collects them by
hand in `crates/rules/src/content/load.rs`; a recipe that asks for a tag on
no item is an error at its line.

**Another genre:** a card game's keywords, which cards carry and other
cards ask for.

No friction review: a missing feature.

## Nick input

None.

## Scope

**In** (`shuyi_assets::table`):
- A kind of tag: a type of the game's with a `NAME` for messages, and no
  row. `Tag<K>` in a row's field *gives* the id, and `TagRef<K>` *asks*
  for it (names to taste).
- `TableLoader::finish` collects the given tags in its walk, numbers each
  id once, then resolves those asked for. An id asked for that no row
  gives is an error (`SH2008`) at its place, as a wrong `RowRef` is. The
  walk goes over the rows twice, or keeps the asked ones: decide by the
  bench.
- `TagId<K>`: dense, `Copy`, its number in a binary format and its text
  inside `with_names`, as `RowId` is.
- The set gives the rows of a kind that carry a tag, in order.
- An empty tag is an error, as an empty id is.
- ADR-0270 is extended by a new ADR.
- New public types follow ADR-0039: `Tag` and `TagRef` may grow
  (`#[non_exhaustive]`, as `RowRef` is), and `TagId` is a closed newtype in
  `tools/exhaustive.ron`, as `RowId` is.

**Out (do not do):**
- A tag with data of its own: that is a row, in a table.
- Moving Wurmvor Idle: its own ticket, at its pin bump.

## Implementation steps

1. Read `crates/assets/src/table/`, ADR-0270 and the game's `load.rs`.
2. Tell the `Finder` (`table/walk.rs`) of a given tag, and number them.
3. Resolve the asked ones, with every error reported at once.
4. `TagId` and its serde.
5. The book's *Tables of rows* and `docs/formats.md`.

## Acceptance criteria

- [ ] A tag two rows give has one number, and the set lists both rows.
- [ ] A tag asked for that no row gives is reported at its line and
      column, in the same run as a wrong `RowRef`.
- [ ] A file that gives tags and didn't read hides the tags it may give,
      as one hides its rows.
- [ ] A save with a `TagId` reads the same tag after the rows are
      reordered, and a state that holds one hashes with no context.
- [ ] The bench `resolves-10000-rows` still passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit and golden: each acceptance line above that names an error's text.
- Integration: a case beside `crates/assets/tests/it/rows.rs`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
