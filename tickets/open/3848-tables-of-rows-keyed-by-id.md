---
id: "3848"
title: "Tables of rows keyed by id: a row names a row of another table, checked with file and line, and the rules get dense ids"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3848 — Tables of rows keyed by id, with references between rows checked

## Context

1. **The request:** a request from the game Wurmvor Idle
   (https://github.com/ibasho-corp/wurmvor-idle), an idle game built on
   thousands of rows of data whose rows name rows of other tables (an
   output names its inputs, a place names what can be found there). The
   request is this engine ticket.
2. **The job:** a designer types an id in a cell; a typo is an error at
   that row and column before the game runs, and the rules work with a
   small integer, while saves still name rows by their text id.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** 2516 checks references between asset files by
   bundle path (`Ref<K>`), collecting them while a file decodes
   (`format::decode_with`, `crates/assets/src/format.rs:475`) and
   resolving them after. 2746 (items) and 2142 (stats and containers)
   resolve names per kind. No generic piece checks a row naming a row
   of a table (one file of many rows), or gives the rules a dense
   `u32` for a row with saves that survive reordering. ADR-0180 lets a
   game keep its own tables in JSON and CSV (`Csv<T, R>`,
   `crates/assets/src/csv.rs`).
5. **An example from another genre:** a card game's cards naming
   keywords and tokens; an RPG's quests naming monsters and rewards; a
   tycoon's recipes naming goods.

## Nick input

None.

## Open questions

- Q1 [technical] How are references collected and resolved? | default: a scoped context and a `TableSet` | settled by agent: Scope, *Settled by the cold read*
- Q2 [technical] (needs Q1) How does `RowId` find its name at save time? | default: a scoped `TableSet` context | settled by agent: Scope, *Settled by the cold read*
- Q3 [technical] (needs Q1) What is the load API? | default: `TableSet`, from the game's data load | settled by agent: Scope, *Settled by the cold read*
- Q4 [fact] Does `Csv` keep a cell's row and column? | default: read it in `crates/assets/src/csv.rs` | settled by doc: `crates/assets/src/csv.rs`
- Q5 [technical] (needs Q1) What is a resolved `RowRef`? | default: its `RowId`, read through `set.get` | settled by agent: Scope, *Settled by the cold read*
- Q6 [fact] (needs Q3) How does `shuyi check` reach the tables? | default: the game's data load | settled by agent: Scope, *Settled by the cold read*

## Scope

**In:**
- `shuyi_assets::table::Table<T: Row>`, where `Row` has `fn id(&self)
  -> &str`, read from RON, JSON or `Csv<T, R>`. Duplicate and empty
  ids are errors with file and line.
- `RowRef<T>` deserializes from a string and is resolved after every
  table of the load has been read. An unknown id is an error with file,
  line and column (a CSV cell's row and column), and every error of a
  load is reported at once, not the first only.
- `RowId<T>(u32)`: dense, stable for one build of the tables, and
  `Copy`. It serializes as the row's string id, so a save written with
  it reloads after rows are reordered or added.
- A `shuyi check` line that loads the game's tables and reports the
  errors above.
- A docs page "Tables of rows" in the book's data chapter.
- New public types follow ADR-0039 (`Table` and `RowRef` may grow:
  `#[non_exhaustive]`; `RowId` is a closed newtype in
  `tools/exhaustive.ron`).
- **Either order with 2516:** if 2516 is done, `RowRef` shares its
  collect-then-resolve pass (`refs::collecting`) and reports through
  the same error list; if not, write the pass inside `table` so 2516
  can lift it, and 2516 moves `RowRef` onto its pass when it lands.

- **Either order with 3853:** if 3853 is done, `Table<T>` reads its
  RON rows through `Ron::templated`, so a row written once over a list
  makes its copies, and a duplicate id made by two copies is reported
  on the template's line with both entries; if not, nothing to do (3853
  makes `Table<T>`'s RON rows take templates when it lands).

- **Settled by the cold read:**
  - References are collected in a scoped context during decode (`table::collecting`, shaped like 2516's `refs::collecting`) and resolved by a `TableSet` once every table of the set is read; a short-path game loads its set from its data load.
  - `RowId` serializes by name inside a scoped `TableSet` context (`table::with_names(&set, …)`); outside one, serializing a `RowId` is an error that names the fix.
  - A resolved `RowRef<T>` holds its `RowId<T>`; the rules read a row as `set.get(id)`, an index into the table's rows.
  - `shuyi check` reaches the tables through the same data load the game runs, beside the existing data checks.

**Out (do not do):**
- Any kind of row the engine names (items, stats, recipes): the game's.
- Hot reload of rows.
- Moving 2746 or 2142 onto tables (their tickets decide).

**Estimated size:** about 1,400 lines (code 600, tests 600, docs 200).

**Split:** past 1,000 lines, split off the `shuyi check` line (step 5)
into a new ticket.

## Implementation steps

1. Read 2516's plan, `crates/assets/src/csv.rs` and
   `format::decode_with`.
2. Write `Row`, `Table` and their duplicate checks.
3. Write `RowRef` and the resolve pass, with every error reported at
   once.
4. Write `RowId` and its serde by string.
5. Add the `shuyi check` line, a fixture of three linked tables (one
   CSV), and the docs page.

## Acceptance criteria

- [ ] An unknown id in a CSV cell is reported at its row and column, and a second unknown id in the same load is reported in the same run.
- [ ] Two tables whose rows name each other's rows resolve.
- [ ] A save written with `RowId`s reloads to the same rows after the table's rows are reordered.
- [ ] 10,000 rows with references resolve in under 50 ms on the bench runner (`shuyi bench`).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: duplicate, empty and unknown ids; a cycle of references.
- Property: the id and index form a bijection for any table.
- Golden: the error text of a fixture.
- Bench: the 10,000-row scenario.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
