# ADR-0279: A cut list trims what an edition embeds, applied by `shuyi-embed` as it writes the table

- **Status:** Accepted
- **Date:** 2026-12-30
- **Related tickets:** 3444; 3881 (one scanner of RON's tokens)
- **Extends:** ADR-0138 §1 (a table is cut by a list); ADR-0100 (what an
  edition's content root may hold)
- **Governs:** `crates/embed/src/cut.rs`, `crates/embed/src/cut/`

## Context

An edition names a content root (ADR-0100), a folder its build embeds. A
demo made that way is a second copy of the game's files, which drifts from
the first. Its shared data files (names, characters) must be trimmed too,
as anyone can read what a package holds.

## Decision

1. **The list** is a small text file, one rule a line: `folder/` or a
   pattern leaves out, `+ path` keeps back, `keep file.ron [field]: keys`
   keeps entries, `swap file: A => B` replaces text there once. It is a
   build's input, not an asset, so it is no `Format` (ADR-0007). Its
   syntax is in `shuyi_embed::cut`'s documentation.
2. **`cut::Plan` reads no file.** `Table::cut` hands it the texts, writes
   each changed file to `OUT_DIR`, and embeds that copy.
3. **A line that matches nothing fails the build**, by its number. A plan
   marks the lines it used, and `Plan::unused` gives the rest.
4. **Every `.ron` file loses its comments**, named by the list or not. The
   order is comments, `keep`, rules, `swap`.
5. **A game's own rules** implement `cut::Rule`. The plan a rule is handed
   is the list with no rules, so a rule may ask it about another file
   without recursion, and no line counts as used by a rule's question.
   `cut::keep_entries` and `Plan::keeps_entry` are public for one (ticket
   4905).
6. **The text is cut, not parsed and written again.** What stays is byte
   for byte the file's, so `shuyi-embed` has its own small RON scanner:
   it has no dependency (ADR-0138), and `shuyi-assets` depends on it.

## Consequences

- A demo is a list of a few lines beside the full game's files.
- RON's comments and strings are scanned in one more place. A property
  test holds the scanner to the `ron` crate's reading.
- An entry's key is compared as the file writes it: an escape in it isn't
  read.

## Alternatives considered

- **Flags of `shuyi export`.** A plain `cargo build` and the pack's bake
  would then embed something else.
- **Parse to `ron::Value` and write it back.** It needs `ron` in every
  build script, and loses structs' names and the file's layout.
- **Skip patterns only.** They can't trim a shared data file.
