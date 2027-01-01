---
id: "4072"
title: "What shuyi docs finds, it also opens: a page or a section whole, an example's code, and a module's API"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-31
touches: ["crates/cli/src/contract/docs", "crates/cli/build.rs", "docs/contract.md"]
---

# 4072 — shuyi docs opens what it finds

## Context

Found by the audit of 2026-12-21.

- `shuyi docs` takes only `--limit`, `--kind` and `--json`. A hit prints
  a path and a few lines. No command prints the rest of the page. Over
  MCP the Learn pages and the skills can be read whole as resources; the
  examples can't.
- An example's hit has no code: `docs snake --kind example` lists the
  files with their `//!` comments. `crates/cli/build.rs` embeds only
  that text (`contract/docs/example_text.rs`).
- So an agent goes to the engine's source in cargo's checkout. The first
  release smoke test counted 23 such reads
  (`evals/smoke/91fefa9b.md`).

3745 sends an agent to `docs` first, and 3439 makes API items hits. This
ticket makes `docs` enough once it has found the page.

Amended 2026-12-22 (audit): a resource's address takes an anchor too.

## Nick input

None.

## Scope

**In:**
- **`shuyi docs --read <path>[#anchor]`**, with the path as a hit prints
  it: the section, or the whole file when no anchor is given. An unknown
  path or anchor is `SH0001`, naming the nearest ones. The MCP `docs`
  tool takes the same field.
- **`resources/read` takes the anchor too:**
  `shuyi://learn/<path>#<anchor>` answers that section, on the same reader
  as `--read`. Today `resources::text`
  (`crates/cli/src/mcp/resources.rs:169`) passes everything after
  `shuyi://learn/` to `corpus::learn_page`, so an address with an anchor
  reads as an unknown resource.
- **The examples' source files** are readable this way, each as it is in
  the repository. The completion notes say how many bytes `shuyi` grows.
  All `.rs` files under `examples/*/src` and `tests/it` are about 450 KB
  today. Leave the tests out if the growth is too much, and say so.
- **Each hit** ends with the command that opens it.
- **Either order with 3439:** if 3439 is done, add `--api <path>` here
  over its tracked copy `crates/cli/api/`: every item under a module's
  path (`shuyi::prelude`), each with its signature and first doc
  sentence; an unknown path is `SH0001` with the nearest three; the MCP
  tool takes an `api` field. If not, 3439 adds `--api` when it lands, on
  this ticket's `--read` code.

- **From 4071 (done):** the corpus has three kinds of chunk whose text
  isn't a run of a file's lines. A row of *Coming from another engine* is
  the table's two head lines and the row; a section with a table of words
  is its prose without the rows; a module (`docs/modules.ron#shuyi-ecs`)
  is made from the catalog. `--read` answers the whole section for the
  first two and the chunk itself for a module, and the test over every
  chunk compares line by line. A guide reads through `corpus::guide`, and
  `shuyi://guides/<file>#<anchor>` answers its section.

**Out (do not do):**
- The ranking and what is searched: 4071.
- API items as hits: 3439.
- Files outside the embedded corpus, or a path on disk.
- The best match's text in the answer, a `uri` on each hit, and links
  inside a page's text: 4550.

**Estimated size:** about 700 lines (code 300, tests 300, docs 100).

**Split:** if it passes 900 lines, split off `--api` into a new ticket.

## Implementation steps

1. Read `contract/docs.rs`, `docs/corpus.rs` (`learn_page`, `sections`)
   and `mcp/resources.rs`: `--read` and the resources use one reader.
2. Embed the examples' source and measure `shuyi`'s size before and
   after.
3. The flag, the MCP field, the schemas and the hit's last line.
4. `docs/contract.md` and the book's *Tools for agents*.

## Acceptance criteria

- [x] For every chunk of the corpus, `--read` with the path a hit prints
  answers text that holds the chunk's own (a test over all of them).
- [x] `docs --read examples/snake/src/rules.rs` prints the file as it is
  in the repository.
- [x] A misspelt path is `SH0001` and names the right one.
- [x] The MCP `docs` tool with the same field gives the same text.
- [x] Every Learn chunk's `shuyi://learn/<path>#<anchor>` reads through
  `resources/read`, and an unknown anchor is an error with the URI in
  `data`.
- [x] `TOOLS_LIST_BUDGET` isn't raised.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the reader on a page, a section, an example's file, an unknown
  path and an unknown anchor.
- Integration: the test over every chunk; the MCP field.

## Completion notes

**What was done.** `shuyi docs --read <path>[#anchor]` (the MCP tool's
`read`) opens what a hit names: a Learn page, a guide, a skill's file, an
example's file as it is in the repository, a problem code's page, or
`docs/modules.ron` and a module's chunk. A heading's section runs to the
next heading of its level or higher. An unknown path or anchor is
`SH0001` with the nearest three. Each hit's text ends with the command.
`resources/read` takes `#<anchor>` on a Learn page and a guide, on the
same reader.

**Size.** `shuyi` embeds 554 KB more (63,569 bytes of the examples' text
before, 617,326 now), 250 KB of it the examples' tests. The tests are
kept: they show how a game is tested, and the binary (149 MB in a debug
build) grows by under 1%.

**Deviations:**

- `build.rs` now embeds the examples' files whole, and the search makes
  `example_text` when it reads the corpus, so what is searched is the same.
- The corpus's size test counted the examples' table in its 1 MB. That cap
  now counts what is searched of them, as it did, and their files have
  their own cap of 800 KB.
- The `docs` tool's description was cut to keep the tool list in its
  budget, which isn't raised.
- `--api` isn't here: 3439 isn't done, and adds it on this reader.

Coordinated: none sent, the conductor said to send no messages
Guard: `every_chunk_opens_by_the_path_its_hit_prints` and `every_learn_chunk_reads_at_its_anchor` fail for a hit that can't be opened
Behaviour: shuyi-cli: `docs`'s text ends each hit with the command that opens it; `query` is optional in its input, and its answer has `text`
Game: nothing to adopt, the game only tells its agents to call `cargo shuyi docs`
Follow-ups: none
