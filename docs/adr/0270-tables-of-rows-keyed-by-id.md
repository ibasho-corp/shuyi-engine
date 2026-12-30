# ADR-0270: Tables of rows keyed by id: a `TableSet` loads them together, a serializer finds the references, and a row's number holds for one build

- **Status:** Accepted
- **Date:** 2026-12-28
- **Related tickets:** 3848 (this); 2516 (references between files), 3836
  (`Lines<T>`), 3849 (a short-path game's tables in its pack), 3853
  (templates of rows), 4339 (rows renamed)
- **Extends:** ADR-0180 (a table's rows named by id, over its three
  formats); ADR-0019 (a kind made of several files)
- **Governs:** `crates/assets/src/table.rs`, `crates/assets/src/table/`,
  `crates/assets/src/lines.rs`

## Context

A game of data (an idle game, a card game, a tycoon) has thousands of rows
whose rows name rows of other tables. ADR-0180 reads one table from RON,
JSON or CSV. Nothing checked that a row's name of another row is a row, and
nothing gave the rules a small number for a row while a save keeps its id.
The first game to need it wrote about 770 lines for it.

Four facts bound the design:

- Two tables may name each other, and one table may fill several files, so
  a reference can't be resolved as its file decodes.
- The Playdate's build has no `std`, so no `thread_local!`, and the crate
  has no `unsafe`. It reads baked tables, whose references need resolving
  too.
- `state_hash` and lockstep's messages serialize a state with no context
  of the game's.
- serde tells a value nothing about where in the text it is, and CSV's
  cells reach it through a deserializer of ours.

## Decision

### 1. The types, in `shuyi_assets::table`

- `Row`: a game's row type, `Serialize`, with a `NAME` for messages and
  `id(&self) -> &str`.
- `Table<T>`: an asset kind (`From<Vec<T>>`), so `Ron`, `Json`, `Csv` and
  the pack read it with nothing added. It finds a row by id or by number,
  and `place(id)` gives the row's file and line.
- `RowRef<T>`: a field written as another row's id. It always writes that
  text, in a pack too, and holds the row found beside it.
- `RowId<T>`: the row's number, a `Copy` `u32`.
- `TableSet`: every table of a game. `TableSet::load(&formats, &bundle)`
  gives a `TableLoader`, whose `file::<T>(id)` and `folder::<T>(dir)` fill
  the tables and whose `finish()` checks them.

`finish` gives every problem at once: the files that didn't read, the ids
that are empty (`SH2008`) or written twice (`SH2009`, at the later row,
naming both places), and the references no row answers (`SH2008`). A
reference into a table with a file that didn't read isn't reported, as
that file may have the row.

### 2. References are found by serializing the rows

Once every file is read, `finish` serializes each row into a `Finder`, a
serializer that writes nothing. `RowRef`'s `Serialize` sees that a load is
walking, looks its id up, keeps the row in an atomic, and tells the finder
when there is none. So a reference is found wherever a row can hold one (a
list, a map's key, an enum's data, a flattened struct), in a baked table as
in a text one, with no list kept while files decode.

A field that the row's `Serialize` skips, or writes as something else, is
not looked at. `RowRef`'s docs say so. A field that writes a *copy* of its
`RowRef` would leave the row's own unresolved, so once a walk found every
row, a second one checks that each reference kept its own, and that field is
an error.

### 3. Numbers count in the order read, and mean one build

A row's number is its place among the rows, file by file. In a binary
format a `RowId` is that number, with no context, so states hash and
lockstep plays. In a text format it is the row's id, inside
`table::with_names(&set, ...)`; outside, writing or reading one is an error
that names the call. An id no row has fails the save's read.

The scope is a `thread_local!` with `std`. Without `std` there is one
thread, and the tables of a set are kept for good once a scope names them,
in a list of `OnceBox`es: a game loads its set once.

### 4. A format notes its rows' lines

`DecodeCx` has a private place where `Ron`, `Json` and `Csv` note each
row's line when a `TableSet` asks. A baked file and a format of the game's
own note nothing, and `place` gives the file alone. The lines are no part
of a table's equality or of its binary form (`Lines<T>`).

A wrong reference in RON or JSON is looked for in the text only once there
is one to report: in the row's field, the text literals equal to the id are the
references, in order, when there are as many of them and all name one kind.
Otherwise the text doesn't tell which is which (a name that is the same
word, one wrong id of two kinds, an escape of JSON's), and the error is at
the row's line. In CSV it is at the row's line and names the column
(ADR-0180 §4).

### 5. Rows are searched by a hash of the id

The table keeps each id's FNV hash beside its row's number, sorted, so a
search compares numbers and reads one id. Searching the ids themselves took
two to three times as long at 10,000 rows.

### 6. What "10,000 rows in under 50 ms" is measured by

`shuyi bench` never gates on time (`docs/targets/README.md`): it counts
instructions. The bench fixture `resolves-10000-rows` runs `finish` on
10,000 rows with 20,000 references in one frame, which CI holds to the
desktop's 20,000,000 instructions a frame. That is a frame's budget, well
under 50 ms on any machine the target covers. Reading the files is left
out, as its cost is the format's.

## Consequences

- A game writes `impl Row` for its row types and one function that loads
  its set, which the short path's `with_own` takes, and `shuyi check`
  reports its problems with no line of its own.
- Rows added or reordered change a replay's hashes, and the peers of a
  lockstep game need the same tables. A save in a binary format must keep
  ids of its own.
- A `RowRef` as a map's key makes clippy's `mutable_key_type` warn, though
  its order, equality and hash read the id alone. The engine's
  `clippy.toml` names it in `ignore-interior-mutability`, and its docs say
  a game may.
- Ticket 2516 has no collecting pass here to share: its references name
  files, not rows, and it keeps its own.

## Alternatives considered

- **Collect references in a scope while files decode.** The ticket's first
  plan. A row moves after it decodes, so the scope would hold ids and not
  the fields to fill, and a second pass would still walk the rows. Without
  `std` the list needs a lock or `unsafe`.
- **A derive macro that visits a row's references.** A crate of macros for
  what `Serialize` already walks.
- **Numbers sorted by id.** Then a file's order wouldn't matter, but adding
  a row still moves every number after it, and a table's own order (a
  shop's list) would be lost to the rules.
- **A row's line kept in the row.** Every row type would need a field the
  game never reads, and its binary form would hold it.
