---
id: "3848"
title: "Tables of rows keyed by id: a row names a row of another table, checked with file and line, and the rules get dense ids"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: in-progress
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
   request is this engine ticket. The game has since built its own:
   `crates/rules/src/ids.rs` (269 lines, sorted text ids to dense ids),
   `content/cx.rs` (251, each kind's references resolved, every miss a
   problem) and `content/scan.rs` (249, a scan of the RON text for the
   line each row starts on).
2. **The job:** a designer types an id in a cell; a typo is an error at
   that row and column before the game runs, and the rules work with a
   small integer, while saves still name rows by their text id.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** 2516 checks references between asset files by
   bundle path (`Ref<K>`), collecting them while a file decodes
   (`format::decode_with`, `crates/assets/src/format.rs:475`) and
   resolving them after. 2746 (items) and 2142 (stats and containers)
   resolve names per kind. No generic piece checks a row naming a row
   of a table (rows from one file or several), or gives the rules a dense
   `u32` for a row with saves that survive reordering. ADR-0180 lets a
   game keep its own tables in JSON and CSV (`Csv<T, R>`,
   `crates/assets/src/csv.rs`).
5. **An example from another genre:** a card game's cards naming
   keywords and tokens; an RPG's quests naming monsters and rewards; a
   tycoon's recipes naming goods.

The rows of one kind are often spread over several files: the game's items
are in four (`files/content/items/`), and its `content/load.rs:152-187`
merges them and names both places of a repeated id.

Amended 2026-12-22 (audit): a `RowId` writes its number in a binary format, so a state that holds one can be hashed and played in lockstep, a table's rows bake, and one table is filled from several files.

## Nick input

None.

## Open questions

- Q1 [technical] How are references collected and resolved? | default: a scoped context and a `TableSet` | settled by agent: Scope, *Settled by the cold read*
- Q2 [technical] (needs Q1) How does `RowId` find its name at save time? | default: a scoped `TableSet` context | settled by agent: Scope, *Settled by the cold read*
- Q3 [technical] (needs Q1) What is the load API? | default: `TableSet`, from the game's data load | settled by agent: Scope, *Settled by the cold read*
- Q4 [fact] Does `Csv` keep a cell's row and column? | default: read it in `crates/assets/src/csv.rs` | settled by doc: `crates/assets/src/csv.rs`
- Q5 [technical] (needs Q1) What is a resolved `RowRef`? | default: its `RowId`, read through `set.get` | settled by agent: Scope, *Settled by the cold read*
- Q6 [fact] (needs Q3) How does `shuyi check` reach the tables? | default: the game's data load | settled by agent: Scope, *Settled by the cold read*
- Q7 [technical] (needs Q1) How are references found without `std` (the Playdate reads baked tables), where a scoped list needs a lock or `unsafe`? | default: serialize each row into a `Finder` that writes nothing and is told of each `RowRef` | settled by agent: Progress, *Design*
- Q8 [technical] What order do the dense ids take? | default: the order the rows are read, file by file | settled by agent: Progress, *Design*
- Q9 [technical] What measures "10,000 rows in under 50 ms", as `shuyi bench` counts instructions and never reads wall time (`docs/targets/README.md`)? | default: a bench fixture of the toy, whose load runs in one measured frame under the desktop's 20,000,000 instructions | open

## Scope

**In:**
- `shuyi_assets::table::Table<T: Row>`, where `Row` has `fn id(&self)
  -> &str`, read from RON, JSON or `Csv<T, R>`. Duplicate and empty
  ids are errors with file and line.
- A table is filled from any number of files (a folder, or one
  `set.add_file(path)` a file; names to taste). Duplicate ids are found
  across all of them, and the error names both places.
- `Table` keeps the file and line of each row (a CSV's row too), and
  gives it after the load (`table.place(id)`; name to taste). So a
  check of the game's own, run once everything is read ("this recipe
  makes nothing"), names the row it is about.
- `RowRef<T>` deserializes from a string and is resolved after every
  table of the load has been read. An unknown id is an error with file,
  line and column (a CSV cell's row and column), and every error of a
  load is reported at once, not the first only.
- `RowId<T>(u32)`: dense, stable for one build of the tables, and
  `Copy`. In a text format it serializes as the row's string id, so a
  save written with it reloads after rows are reordered or added. In a
  binary format, a state hash included, it is its number.
- A `RowId` read by name from an id no row has is an error with that id in
  its message, and the save fails: 3848 promises nothing for a row renamed
  or removed.
- A `Table` whose rows are `Bakeable` is `Bakeable`.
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

- **Either order with 3836:** if 3836 is done, a `Table` keeps its rows'
  places in its `Lines<T>`, a newtype whose equality is always true and
  that no binary form holds; if not, write that newtype here, and 3836
  uses it for its own kinds.

- **Settled by the cold read:**
  - References are collected in a scoped context during decode (`table::collecting`, shaped like 2516's `refs::collecting`) and resolved by a `TableSet` once every table of the set is read; a short-path game loads its set from its data load.
  - In a human-readable format (a save in RON or JSON) `RowId` serializes by name inside a scoped `TableSet` context (`table::with_names(&set, …)`); outside one, serializing a `RowId` is an error that names the fix.
  - When `!is_human_readable()`, `RowId` writes and reads its `u32` with no context. The rules keep `RowId`s in their state, and `state_hash` (`crates/core/src/hash.rs:61`) and lockstep's messages serialize with no `TableSet`: the error above would stop every replay check and halt a `LockstepSession`. Both say they aren't human-readable (`hash.rs:319`, `crates/net/src/lockstep/wire/form.rs:537`), so neither changes.
  - The docs say what that number means: one build of the tables. A replay's hashes change when rows are added or reordered, lockstep's peers need the same tables, and a save in a binary format must keep names of its own.
  - A resolved `RowRef<T>` holds its `RowId<T>` beside its text id. It always writes the text, in a pack too, and a baked table's references are resolved by the `TableSet` after the load as a text table's are.
  - The rules read a row as `set.get(id)`, an `Option`: an id read from a message may be out of range.
  - A row's place is no part of a table's equality or binary form. After a baked load `table.place(id)` gives the file and no line.
  - `shuyi check` reaches the tables through the same data load the game runs, beside the existing data checks.

**Out (do not do):**
- Any kind of row the engine names (items, stats, recipes): the game's.
- Hot reload of rows.
- The hook that puts a short-path game's own tables in its pack (3849 does
  it).
- Moving 2746 or 2142 onto tables (their tickets decide).
- A save that names a row renamed or removed since (4339 does it).
- One file that holds rows of several kinds (a struct of lists, one list
  a table), and an id space with no table of its own (a tag collected from
  rows): follow-ups, filed with `write-ticket` when this one is closed.

**Estimated size:** about 1,600 lines (code 680, tests 710, docs 210).

**Split:** past 1,000 lines, split off the `shuyi check` line (step 5)
into a new ticket.

## Implementation steps

1. Read 2516's plan, `crates/assets/src/csv.rs`, `format::decode_with`,
   and Wurmvor Idle's `ids.rs`, `content/cx.rs` and `content/scan.rs`.
2. Write `Row`, `Table`, the fill from several files and the duplicate
   checks across them.
3. Write `RowRef` and the resolve pass, with every error reported at
   once.
4. Write `RowId` and its serde: by name in text, by number in binary.
5. Add the `shuyi check` line, a fixture of three linked tables (one
   CSV, one spread over two files), and the docs page.

## Acceptance criteria

- [ ] An unknown id in a CSV cell is reported at its row and column, and a second unknown id in the same load is reported in the same run.
- [ ] Two tables whose rows name each other's rows resolve.
- [ ] A table filled from two files reports an id written in both, naming
      each file and line, in the same run as an unknown id.
- [ ] A check run after the load reads a row's file and line from its `Table`, for RON, JSON and CSV rows.
- [ ] The completion notes say which lines of Wurmvor Idle's three files this lets it delete, and which it can't.
- [ ] A save written with `RowId`s reloads to the same rows after the table's rows are reordered.
- [ ] `state_hash` of a state that holds `RowId`s succeeds with no context, and a `LockstepSession` over such rules plays a turn.
- [ ] The three linked tables bake with `Bake::asset`, pass `Bake::check`, and resolve when read from the pack.
- [ ] `set.get` of an id past the table's end is `None`.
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

## Progress

**State (2026-12-28, stopped by a compaction): a draft of step 2-4's
code, never compiled, not declared in `lib.rs`, no test run.** No gate,
clippy or test has been run on this branch.

*Written:*
- `crates/assets/src/lines.rs`: `Lines<T>`, always equal (3836 uses it).
- `crates/assets/src/table.rs`: `Row`, `RowId`, `RowRef`, `Place`,
  `Table`, their serde, and a module doc whose example is the target API.
- `crates/assets/src/table/names.rs`: every table's ids, `with_names`,
  the scope the walk uses, and the scope kept without `std` (`OnceBox`,
  each set's names kept for good), with one test.
- `crates/assets/src/table/walk.rs`: the `Finder` serializer; `wrong_in`
  gives a row's references when one is wrong.

*Missing, and `table.rs` names both modules, so it can't compile yet:*
- `table/set.rs`: `TableSet::load(&formats, &bundle)` gives a
  `TableLoader`; `.file::<T>(path)`, a folder form, `.finish() ->
  Result<TableSet, Vec<ContentError>>`; `get`, the table itself, and
  `names() -> &Arc<Names>`. `finish` reports decode errors, empty ids,
  repeated ids (both places) and unknown ids together. A table with a
  file that didn't read is not `whole`: its unknown ids are not reported.
- `table/places.rs`: each row's line and a wrong reference's place.
- `table/tests.rs`, and `mod lines; pub mod table;` in `lib.rs`.

*Design:*
- **Finding references (Q7)** departs from *Settled by the cold read*,
  which collects them in a scope during decode: a `TableSet` serializes
  its rows into the `Finder` after every file is read, and each `RowRef`
  looks itself up in the current names and keeps its row. So `Row` needs
  `Serialize`. Rewrite that bullet of the Scope to match, and tell 2516's
  ticket: there is no collecting pass here for it to lift.
- **Id order (Q8):** the order read. Wurmvor Idle sorts by text id
  instead; name the difference in the notes on what it can delete.
- **Places in RON and JSON:** `ron_text::parse`, the root's item *i* is
  row *i*. A reference: with n string literals of the row equal to the id
  and m references to it, the k-th takes literal n-m+k; none found, the
  row's line. Not checked: that `ron_text` reads ordinary JSON (`\u`
  escapes included).
- **Places in CSV:** `csv.rs` knows the row's line (`record.position()`)
  and the header. ADR-0180 §4 names a cell as `file:line` and
  ``column `x`:`` in the message. How the set gets them is not written;
  `Seen::field` in `walk.rs` is meant to give the column.
- **`shuyi check`:** `crates/cli/src/contract/check.rs` already reports a
  game's data load's errors, so it needs a test and docs, no new line.

*Learned:*
- ADR numbers 0268 and 0269 are other branches' (4161, 4167). This ticket
  needs an ADR and has reserved none: `cargo xtask next-id adr`.
- `shuyi-net` has no `shuyi-assets` dev-dependency: the lockstep test's
  home is undecided (`tools/layers.ron`). `TicTacToe` in
  `shuyi_net::lockstep::testing` and `crates/net/tests/lockstep.rs` are
  its models; `crates/assets/tests/it/tables.rs` is the fixture test's.
- Bench fixtures: `crates/cli/toy/bench/`, a start option in
  `crates/cli/src/toy.rs`, and CI's `bench` job names each one.
- 2516, 3836, 3849, 3853 and 4339 were open when this was read, so each
  *if not* branch of the Scope holds. Look again before archiving.
- Not done from the skill's §0: the diff of `docs/decisions.md` since
  `docs/standing-rules.md`, and the check of a ticket over 7 days old.

*Coordinated:* told 2323, 2354, 3230, 3373, 4161, 4167, 4630 and 4740
before the first edit. 3230: `tools/exhaustive.ron`, each adds its own
lines; this ticket merges `main` after 3230 lands.

**Next:** settle Q9, then write `set.rs` and `places.rs`, declare the
modules, compile with and without `std`, and write the tests. Then the
`shuyi check` test, the three-table fixture, the bench, the docs, the
ADR, and the two follow-up tickets the **Out** list names.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
