---
id: "4339"
title: "A save still loads after an update renames or removes a row it names: a table's row lists its old ids, and a save can keep an id no row has"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: in-progress
blocked_by: ["3848"]
nick_input: none
completed:
---

# 4339 — A save loads after a row it names is renamed or removed

## Context

Found by the audit of 2026-12-22, by reading 3848 beside the game that asked
for it.

3848 gives a game tables of rows, and a `RowId<T>` that a RON or JSON save
writes as the row's text id. It promises that such a save reloads after rows
are **reordered or added**. It says nothing of a row that was **renamed or
removed**. Read by serde, an id that no row has can only be an error, and
one error fails the whole save. For a game played for months, one renamed
item would cost every player their save.

2110's `SaveFormat::upgrade` can fix a rename: the game raises `VERSION`, reads the old
ids as strings and maps them. That is a version, a frozen type and a step
for each content change, and it can't keep a row that was removed.

Wurmvor Idle wrote its own answer
(https://github.com/ibasho-corp/wurmvor-idle, read 2026-12-22):

- `Loader` and `find` (`crates/rules/src/save/dto.rs:60-196`): an id that no
  row has is looked up in a table of renames, and what was renamed is noted
  for the player;
- `Loader::orphan` and a `None` arm in each collection (`:696-747`,
  `:809-846`): a row the content lacks is kept as text, and written back at
  the next save. `WorldDto::adopt` (`:551-637`) puts it back when a later
  content has it again;
- `renames` (`crates/rules/src/content/mod.rs:299-331`) checks that a rename
  leads to a row that exists, from an id no row uses.

That generic part is about 250 to 350 lines (counted from those ranges). The
rest of the game's save types stay: they clamp values, build dense vectors
and check equipped items, which this ticket doesn't do.

**Another genre:** a card game patches a card's id, or withdraws a card that
players hold in saved decks. An RPG drops a quest item.

## Nick input

None.

## Scope

**In** (`shuyi_assets::table`, 3848's module):
- **Old ids.** `Row` gains `fn was(&self) -> &[String]`, provided, empty by
  default: the ids this row had before. `Table` refuses, with the file and
  line, an old id that a row uses now and an old id two rows claim.
- **A renamed row is found.** A `RowId` read by name, inside 3848's scoped
  `TableSet` context, from an old id is the row's id now. A `RowRef` in a
  data file is **not**: there an old id stays an error, and its message names
  the new id.
- **A removed row can be kept.** `SavedRow<T>`, an enum `Known(RowId<T>)` or
  `Lost(Box<str>)`, reads and writes the same text a `RowId` does. A lost id
  is written back unchanged. It is for a save's own types, not the rules'
  state: it isn't `Copy`, and in a binary format it is an error that says
  so.
- **What changed.** The context collects each id read through an old id and
  each lost one, without repeats, so a game can tell its player.
- A bare `RowId` from an id nothing knows still fails, and the error has the
  id and the table's file.
- New public types follow ADR-0039: the collected notes may grow
  (`#[non_exhaustive]`); `SavedRow` is closed and goes in
  `tools/exhaustive.ron`.
- The book's section that 3848 writes gains "Renaming and removing a row",
  with the rule: rename with `was`, never reuse an old id.

**Out (do not do):**
- A map type that reads into known entries and a lost rest, and a rule for
  merging two stacks whose ids became one row: a game writes that loop over
  `SavedRow`. Write a ticket if a second game writes it too.
- A change of the save's shape (2110 does it).
- Pack, asset-path and mod ids.
- Moving Wurmvor Idle: its own ticket, at its pin bump.

**Estimated size:** about 600 lines (code 230, tests 290, docs 80).

## Implementation steps

1. Read 3848's module as merged and the game's three pieces above. The
   scoped context is `table::with_names` (`table/names.rs`), a `RowId` is
   read by name in its `Deserialize` (`table.rs`), whose error names the id
   and not yet the table's file, and `Table::find` searches the ids by
   their hash.
2. `Row::was`, and its two checks in the table's load.
3. Names to ids: 3848's lookup gains the old ids. Keep them in a map of
   their own, so the bijection of ids and places stays as it was.
4. `SavedRow` and the collected notes in the scoped context.
5. The fixtures, the property and the book's section.

## Acceptance criteria

- [ ] One save fixture loads against three contents: the same, one row
      renamed with `was`, and one row removed (held as a `SavedRow`). Saved
      from the third and loaded against the first, it equals the original.
- [ ] The renamed load reports the pair of ids once, though the save names
      the row twice; the removed one reports the lost id.
- [ ] An old id in use, and one two rows claim, each fail the table's load
      with the file and line.
- [ ] A data file that names an old id fails, and the message has the new id.
- [ ] A bare `RowId` over an unknown id fails with the id in the message.
- [ ] `SavedRow` inside `state_hash` fails with an error that says it is for
      saves.
- [ ] The notes say which lines of Wurmvor Idle's loader this lets it delete.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the two checks of old ids; the notes without repeats; `SavedRow`
  both ways in RON and JSON.
- Property: over random tables and random removals and renames, loading a
  save and writing it again keeps every id's meaning: a known one by its new
  name, a lost one byte for byte.
- Golden: the error texts.

## Progress

- Steps 1 to 4 done with their tests (`crates/assets/src/table/`, `tests/it/saved_rows.rs`). Next: ADR-0297, the book, `docs/formats.md`, `tools/exhaustive.ron`, gates, PR.

## Completion notes

*(Filled in by the session that completes the ticket.)*
