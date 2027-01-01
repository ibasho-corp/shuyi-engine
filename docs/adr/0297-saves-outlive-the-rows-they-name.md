# ADR-0297: Saves outlive the rows they name: a row lists its old ids, and a save may keep an id no row has

- **Status:** Accepted
- **Date:** 2026-12-31
- **Related tickets:** 4339 (this); 3848 (tables of rows), 2110 (save
  migrations)
- **Extends:** ADR-0270 §3 (an id no row has: the row that had it before is
  found, and a `SavedRow` keeps the others); ADR-0287 (a renamed or removed
  row is no new version of the save)
- **Governs:** `crates/assets/src/table/changes.rs`,
  `crates/assets/src/table/saved.rs`

## Context

ADR-0270 writes a `RowId` in a RON or JSON save as its row's text id, so a
save outlives rows added or reordered. An id that no row has was an error,
and one error refuses the whole save: a game updated for months would lose
each player's save to one renamed item. ADR-0287's `upgrade` can map ids, at
the price of a version, a frozen type and a step for each change of content,
and it can't keep a row that is gone.

Three facts bound the design:

- serde reads a value with no context, so what a save named that has
  changed has to be gathered beside the read.
- A build without `std` has one thread, no lock, and no `unsafe` of ours.
- Two rows can't share an id over time: a save names a row by its id
  alone, so an id used again silently turns one row into another.

## Decision

1. **`Row::was(&self) -> &[String]`**, empty unless a row type gives it, are
   the ids the row had. The renames are in the row, not in a file of their
   own: they move with it, need no check that their target exists, and a row
   renamed twice lists both. `TableSet`'s load refuses an old id that a row
   has now, one that two rows list (`SH2009` both) and an empty one
   (`SH2008`).
2. **A save finds a row by its old id, a data file doesn't.** A row that has
   the id now is always looked for first, so a save that read before reads
   the same. `RowRef` and `Table::find` know only the ids of now, and a wrong
   `RowRef`'s error gives the new id.
3. **`SavedRow<T>` is `Known(RowId<T>)` or `Lost(Box<str>)`**, and its text
   is a `RowId`'s, so a save's type changes from one to the other with no new
   version. A lost id is written back as it was. In a binary format it is an
   error: a state that held text would hash and send it. An id of a kind
   with no table is lost too, never an error.
4. **`with_changes(&set, f) -> (R, RowChanges)`** is `with_names` that also
   gives the rows renamed and the ids lost, each once, sorted by kind and
   id. `with_names` inside it adds to its changes.
5. **The changes are kept in a tree of `OnceBox`es**, two bits of the id's
   hash a level: it is filled through shared access with no lock, works with
   and without `std`, and doesn't grow deep on a long save. Without `std` it
   stays in memory for good, as the scope's tables do (ADR-0270 §3).

## Consequences

- Renaming a row is one word in its row. A game that removes rows holds
  `SavedRow`s in its save's type, and decides what the player is told.
- `was` lists only grow: an old id leaves the list only when no player's
  save can name it.
- Two rows made one may both be in a save. A map keyed by the row keeps the
  last of the two, so such a save's entries are read one by one and added up
  by the game.
- A bare `RowId` still refuses a save that names a removed row, with the id
  and the table's files in the error.

## Alternatives considered

- **A file of renames, old id to new.** What one game wrote. It needs a kind
  field, a check that each target exists, and chains followed.
- **Keep a lost id inside `RowId`.** It is `Copy`, dense and hashed, and the
  rules would meet rows that aren't there.
- **`Option<RowId<T>>` for a removed row.** The id is lost at the next save,
  and the item with it when the row comes back.
- **`with_names` returning the changes.** It breaks each call that writes.
