---
id: "3848"
title: "Tables of rows keyed by id: a row names a row of another table, checked with file and line, and the rules get dense ids"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-30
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

- Q1 [technical] How are references collected and resolved? | default: a scoped context and a `TableSet` | settled by agent: ADR-0270 §2, a `TableSet` that serializes its rows
- Q2 [technical] (needs Q1) How does `RowId` find its name at save time? | default: a scoped `TableSet` context | settled by agent: Scope, *Settled by the cold read*
- Q3 [technical] (needs Q1) What is the load API? | default: `TableSet`, from the game's data load | settled by agent: Scope, *Settled by the cold read*
- Q4 [fact] Does `Csv` keep a cell's row and column? | default: read it in `crates/assets/src/csv.rs` | settled by doc: `crates/assets/src/csv.rs`
- Q5 [technical] (needs Q1) What is a resolved `RowRef`? | default: its `RowId`, read through `set.get` | settled by agent: Scope, *Settled by the cold read*
- Q6 [fact] (needs Q3) How does `shuyi check` reach the tables? | default: the game's data load | settled by agent: Scope, *Settled by the cold read*
- Q7 [technical] (needs Q1) How are references found without `std` (the Playdate reads baked tables), where a scoped list needs a lock or `unsafe`? | default: serialize each row into a `Finder` that writes nothing and is told of each `RowRef` | settled by agent: ADR-0270 §2
- Q8 [technical] What order do the dense ids take? | default: the order the rows are read, file by file | settled by agent: ADR-0270 §3
- Q9 [technical] What measures "10,000 rows in under 50 ms", as `shuyi bench` counts instructions and never reads wall time (`docs/targets/README.md`)? | default: a bench fixture of the toy, whose load runs in one measured frame under the desktop's 20,000,000 instructions | settled by agent: ADR-0270 §6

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
- **Beside other tickets:** 2516's references name files, so it keeps a
  pass of its own (ADR-0270). A table's RON rows take 3853's templates
  when that ticket gives `Ron` them. The rows' lines are kept in
  `Lines<T>` (`crates/assets/src/lines.rs`), which 3836 uses for its own
  kinds.

- **Settled by the cold read:**
  - References are found once every file of the set is read: `TableLoader::finish` serializes each row into a `Finder` that writes nothing, and each `RowRef` finds its row on the way (ADR-0270 §2). A short-path game loads its set from its data load.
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

- [x] An unknown id in a CSV cell is reported at its row and column, and a second unknown id in the same load is reported in the same run.
- [x] Two tables whose rows name each other's rows resolve.
- [x] A table filled from two files reports an id written in both, naming
      each file and line, in the same run as an unknown id.
- [x] A check run after the load reads a row's file and line from its `Table`, for RON, JSON and CSV rows.
- [x] The completion notes say which lines of Wurmvor Idle's three files this lets it delete, and which it can't.
- [x] A save written with `RowId`s reloads to the same rows after the table's rows are reordered.
- [x] `state_hash` of a state that holds `RowId`s succeeds with no context, and a `LockstepSession` over such rules plays a turn.
- [x] The three linked tables bake with `Bake::asset`, pass `Bake::check`, and resolve when read from the pack.
- [x] `set.get` of an id past the table's end is `None`.
- [x] 10,000 rows with references resolve in under 50 ms: `shuyi bench` holds the frame that does it to the desktop's 20,000,000 instructions (ADR-0270 §6).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: duplicate, empty and unknown ids; a cycle of references.
- Property: the id and index form a bijection for any table.
- Golden: the error text of a fixture.
- Bench: the 10,000-row scenario.

## Completion notes

`shuyi_assets::table` ships ([ADR-0270](../../docs/adr/0270-tables-of-rows-keyed-by-id.md)):
`Row`, `Table<T>`, `RowRef<T>`, `RowId<T>`, `TableSet` with its
`TableLoader`, `Place` and `with_names`. RON, JSON and CSV note where each
row is (`crates/assets/src/lines.rs`), so every problem of a load comes at
once with its file and line, and its column in RON and JSON; a CSV cell's
names its column's header, as every error of a cell does (ADR-0180 §4). A
wrong id that its field holds more often than it is wrong (a name that is
the same word), or for two kinds, is at its row's line alone: the text
doesn't tell which one it is.

**Deviations.**

- References are found by serializing the rows once every file is read, not
  collected while files decode (ADR-0270 §2). 2516 keeps its own pass.
- The dense ids count in the order read, not sorted by id (ADR-0270 §3).
- The 50 ms is held as instructions in one frame, by the bench fixture
  `resolves-10000-rows` in CI's `bench` job (ADR-0270 §6). By hand, in
  release on Nick's machine: 25 to 30 ms to read 10,000 rows of RON, 5 to
  9 ms to check and resolve them.
- `shuyi check` needed no line of its own: the short path's `own` function
  returns the set, and its errors are the check's. Nothing was split off.
- The book's page stays at its cap of 4,400 words: older passages of the
  chapter that repeated themselves or the formats page went.

**Wurmvor Idle** (`crates/rules/src` at 541365d, 2026-12-27; it has grown
since *Context* was written). Its files hold rows of several kinds each, so
it moves once 3888 is done, or by cutting its files up. Then:

- `ids.rs` (285 lines): `MAX_ROWS`, `Names`, `Table` and their tests go
  (lines 111 to 285), and `dense_id!` with it (12 to 91) once 3889 gives its
  tags, tool kinds and slots their numbers. `InstanceId` and `AnimalId` stay:
  they number things the game makes, not rows.
- `content/cx.rs` (266): `Row`, `AllNames`, `lookups!`, `missing` and `opt`
  go. `Origin`, `Source` and `problem` stay for the copies of a row for each
  material, until 3853. `or`, `range`, `reqs`, `mods` and the warnings stay:
  they are the game's.
- `content/scan.rs` (249): `row_lines` and its test go. `tokens` and
  `elements` stay until 3853, as `content/expand.rs` writes its templates'
  copies with them.
- Its ids are `u16` and sorted by text; ours are `u32` in the order read, so
  a list it shows in id order is sorted by the game.

**Landed second, after 2247 (#1192) and 3852 (#1216).** The tables use 2247's
`all_ok` and `line_u32`; its `Bundle::source`, `near` and `Entries` are for
one RON file's entries, and the tables' places span files and formats.

**A workbook's sheet as a table** loads, resolves and checks as a CSV does
(`crates/assets/tests/it/tables.rs`), but for where a problem is: a sheet's
rows give no places, so a wrong reference, an empty id, a repeated id and
`Table::place` name the file alone, with no sheet, row or column (3890).
What `Workbook` itself refuses (a bad cell) names all three.

**Also, a failure of `main`:** `saves-and-settings.md` was 5 words over its cap
after the merges (`check-book`), so 5 words went from it here (claimed with
`cargo xtask fix`, `check-book-37da5158ad34`).

Size: 3,476 counted lines: the types, the load, the walk and the places can't
land apart, as a table without its checks promises what it doesn't do, and a
third is their tests; all of it was written and tested when it was measured.

Coordinated: 2247 (its helpers are used by whoever lands second, above)
Coordinated: 3393 (no shared file but `Cargo.lock`; either order)
Coordinated: 3852 (shares `csv.rs`, `format.rs`, `lib.rs`, `docs/formats.md`, the book's page and three registries; whoever lands second keeps both)
Coordinated: 2323, 2152, 3230 (`tools/exhaustive.ron`, a line each)
Coordinated: 3811 (`crates/cli/src/basic/tests.rs`, the book's assets page)
Coordinated: 4163 (`docs/formats.md`, other sections)

No break: a new module, and a private field of `DecodeCx`, which no game
builds by literal.
Game: nothing to adopt, no ticket of Visions of Shuyi asks for it.
Nick input: None.
Follow-ups: 3888, 3889, 3890
