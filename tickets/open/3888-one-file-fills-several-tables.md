---
id: "3888"
title: "One file fills several tables of rows: a list for each kind"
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

# 3888 — One file fills several tables of rows: a list for each kind

## Context

Left by 3848 ([ADR-0270](../../docs/adr/0270-tables-of-rows-keyed-by-id.md)),
whose `TableSet` fills one `Table<T>` from a file that is one list of rows.
Wurmvor Idle (https://github.com/ibasho-corp/wurmvor-idle, read
2026-12-30) writes a file by theme: `(items: [...], actions: [...])`, any
kind left out, and its `content/load.rs` spreads the lists over its kinds.
It can't move to a `TableSet` without cutting its files up by kind.

**Another genre:** an RPG keeps a dungeon in one file: its monsters, its
chests and its quests.

No friction review: a missing feature.

## Nick input

None.

## Scope

**In** (`shuyi_assets::table`):
- `TableLoader` reads a RON or JSON file whose top level is a struct of
  lists, each list the rows of one kind, and adds each to its table. The
  game says which field is which kind, once (a builder of `(field, kind)`
  pairs; names to taste). A field may be left out of a file.
- A field no kind was named for is an error (`SH2008`) at its line, with
  the names that are.
- Each row keeps its file and line, and a wrong reference its line and
  column, as in a file of one list. `Rows::in_tree`
  (`crates/assets/src/lines.rs`) and `Texts::places`
  (`crates/assets/src/table/places.rs`) count the items of the root: both
  take the list's field.
- A bad list leaves its own table not whole (`Filled::whole`), and the
  file's other lists are still read and checked.
- It bakes: decide how a file of several kinds is one asset of the pack,
  or is one baked asset a list, and write it in an ADR that extends
  ADR-0270.

**Out (do not do):**
- CSV: a file of cells is one table.
- Templates in such a file. **From 3853 (done):** `Ron::templated` is
  there (`ron_template::expand`, then `Rows::in_expanded` in `lines.rs`,
  and `Texts::places` looks through the expanded text); a file of several
  lists would expand before the lists are read, and its rows' places go
  through `Expanded`.
- Moving Wurmvor Idle: its own ticket, at its pin bump.

## Implementation steps

1. Read `crates/assets/src/table/set.rs`, `lines.rs`, `table/places.rs`,
   ADR-0270 and the game's `crates/rules/src/content/load.rs`.
2. Read the lists out of the file's tree, each typed on its own.
3. Give the rows their places.
4. The baked form, and the ADR.
5. The book's *Tables of rows* and `docs/formats.md`.

## Acceptance criteria

- [ ] Two files, each with rows of the same two kinds, fill both tables,
      and rows of one kind name rows of the other across the files.
- [ ] An id written in both files is reported naming each file and line.
- [ ] A wrong reference in the second list of a file is at its line and
      column, in RON and in JSON.
- [ ] A misspelled field is an error at its line.
- [ ] One list that doesn't read leaves the other's problems reported.
- [ ] The tables bake, pass `Bake::check`, and resolve from the pack.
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
