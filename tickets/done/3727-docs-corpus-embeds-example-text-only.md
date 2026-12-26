---
id: "3727"
title: The docs corpus embeds only what its search reads of an example's Rust file, so its size guard grows with the examples' doc, not their code
type: infra
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-11-30
---

# 3727 — The docs corpus embeds only what its search reads of an example's Rust file

## Context

`shuyi docs` (ADR-0154, ticket 3412) searches a corpus `shuyi` embeds
with `shuyi_embed` tables in `crates/cli/build.rs`: the Learn pages, the
book's snippets, the tutorial's files and the examples' `.rs` and `.md`
files. `the_embedded_corpus_stays_small`
(`crates/cli/src/contract/docs/corpus/tests.rs`) holds the Learn pages,
the snippets and the examples under 1 MB.

The examples' table embeds each Rust file whole, but the search reads
only what `corpus::example_text` takes from it: its `//!` lines and the
names after `pub fn`, `pub struct`, `pub enum` and `impl`. Most of the
bytes are code nobody searches. With Hello, Grid and Snake the three
tables were at about 987 KB; trails (2788) took them to 1.10 MB, and
2788 left the examples' `tests/` folders out of the table
(`*/tests/**`, which leaves `//!` lines only) to come back to about
890 KB. The next example, delve (3605), and any after it will meet the
guard again for code the search never reads.

## Nick input

None.

## Scope

**In:**
- The examples' table embeds, for each `.rs` file, the text
  `example_text` gives of it, not the file: `example_text` moves to a
  file of its own that both `crates/cli/build.rs` (by `#[path]`) and the
  corpus use, and the build script writes each example's extracted text
  under `$OUT_DIR` (keeping its path) and embeds that folder as the
  `examples` table. `.md` files stay whole.
- The examples' `tests/` come back into the corpus (their `//!` lines),
  as ADR-0154 planned: drop 2788's `*/tests/**` skip.
- `the_embedded_corpus_stays_small` keeps its 1 MB and 600 KB limits.

**Out (do not do):**
- Raising the guard's limits.
- Another search method, chunking, or the other tables (Learn, snippets,
  tutorial).
- A transform hook in `shuyi-embed`: the build script writes the derived
  files itself, and `shuyi_embed::Table` embeds them as any folder.

**Estimated size:** about 300 lines (code 150, tests 100, docs 50).

## Implementation steps

1. Move `example_text` from `crates/cli/src/contract/docs/corpus.rs` to
   `crates/cli/src/contract/docs/example_text.rs`, used by `corpus.rs`
   and included in `crates/cli/build.rs` with `#[path]`.
2. In `build.rs`, walk `../../examples` with the same skips as now
   (`NOT_TEXT`, `**/*.ron`; no `*/tests/**`), write each `.rs` file's
   `example_text` and each `.md` file as it is under
   `$OUT_DIR/examples-text/<path>`, print a `cargo::rerun-if-changed`
   for each source, and embed that folder as the `examples` table.
3. `example_chunks` stops calling `example_text` on what it already
   holds (the table's `.rs` entries are the text), and says so.
4. Update `build.rs`'s doc and ADR-0154's numbers in a new ADR only if
   the corpus's shape changes for a reader (it doesn't: the chunks are
   the same).

## Acceptance criteria

- [x] `the_embedded_corpus_stays_small` passes with every example's
      `tests/` in the corpus, its limits unchanged, and prints the
      examples' bytes lower than with whole files.
- [x] Each example chunk's text is what it was with whole files
      (a test compares `example_text` of a real file with its table
      entry).
- [x] A change to an example's `.rs` file rebuilds the table (the build
      script's `rerun-if-changed` covers each source).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the table's entry of `examples/snake/src/rules.rs` equals
  `example_text` of the file; a test file of an example is in the
  corpus again.
- The size guard as above.

## Completion notes
- `example_text` moved to `crates/cli/src/contract/docs/example_text.rs`
  (std only), which `corpus.rs` re-exports and `crates/cli/build.rs`
  includes by `#[path]`.
- `build.rs` walks `examples/` with `shuyi_embed::walk` (`NOT_TEXT` and
  `**/*.ron`; `*/tests/**` no longer skipped), writes each `.rs` file's
  `example_text` and each `.md` file as it is under
  `$OUT_DIR/examples-text/<path>`, and embeds that folder as `examples`
  through `Table::write_to`, which prints no `rerun-if-changed` of its
  own: a file written during the run is newer than the run, and would
  rerun the script on every build. It prints one for each source folder
  and file instead, and for `example_text.rs`. Checked: a second
  `cargo build -p shuyi-cli` is `Fresh`; touching
  `examples/snake/src/rules.rs` makes it `Dirty`.
- Only `.rs` and `.md` files go in the table now: the other files it held
  were never read by `example_chunks`.
- `example_chunks` takes each entry as its text (trimmed, CRLF made LF).
- Sizes: the examples' table is 57,246 bytes with every example's tests
  in it, against 563,960 for the same files whole; the corpus is learn
  428,008, snippets 119,160, examples 57,246 (under 1 MB) and tutorial
  487,986 (under 600 KB). The guard's limits are unchanged, and it
  prints the sizes.
- Tests: `an_examples_rust_file_is_embedded_as_its_example_text`
  (`snake/src/rules.rs`, table entry and chunk),
  `an_examples_markdown_file_is_embedded_whole`,
  `the_examples_tests_are_in_the_corpus` (`snake/tests/golden.rs`),
  `the_examples_table_is_smaller_than_their_files`.
- No new ADR: ADR-0154's chunks are the same; only how the table holds
  them changed.

Follow-ups: none
Book: none, no public API, schema or template changed; the book doesn't describe the corpus's tables
Skills: none, no schema, template, format or problem code changed
Guides: none, no new direction, module or move
No break.
Behaviour: shuyi-cli: `shuyi docs` finds the examples' tests again (their `//!` lines and public names), and no longer holds an example's files other than `.rs` and `.md` (it never searched them).
