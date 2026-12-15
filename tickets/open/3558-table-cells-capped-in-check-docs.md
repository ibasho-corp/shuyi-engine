---
id: "3558"
title: "check-docs fails a Markdown table cell of more than 60 words of prose, and the 17 cells over it outside contract.md are cut"
type: infra
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2873"]
nick_input: none
completed:
---

# 3558 — check-docs caps a table cell at 60 words of prose

## Context

The outside review of 2026-11-28 (2873's *Context*) found the docs
"too dense for agents", with contract.md packing whole specs into table
cells. 2873 fixed contract.md's operations table. Nothing stops the
next long cell, there or anywhere else. A table row is one line: an
agent reading one row reads all of it, and one too long to scan belongs
in a list or a section.

Measured on `origin/main` at `049b8cf6` (2026-11-28), over every
tracked `*.md` outside `tickets/`, counting a cell's words with code
spans and link targets left out (so a cell that lists names in
backticks isn't penalised for them):

- 41 cells are over 60 words: 24 in `docs/contract.md` (2873's),
  17 in ten other files.
- Those 17, by prose words: `docs/README.md` lines 34 (164), 33 (112)
  and 137 (74); `site/README.md` lines 90 (115), 80 (99), 72 (85) and 73
  (69); `templates/shuyi-default/base/AGENTS.md` lines 87 (84) and 98
  (81); `docs/ROADMAP.md` lines 1342 (82), 1339 (69) and 1319 (64);
  `docs/templates.md` line 419 (79); `README.md` line 154 (79, the
  `shuyi-cli` row); `docs/research/2912-game-cloning-threat-paths.md`
  line 108 (74); `docs/platform-backends.md` line 296 (64);
  `docs/change-feed.md` line 62 (63).
- Line numbers drift: the session recounts before cutting.

`cargo xtask check-docs` (`crates/xtask/src/docs.rs`, ticket 2810)
already walks every Markdown file for the docs map, and both
`cargo xtask gates` (`gates.rs`, about line 329) and CI (`ci.yml`, about
lines 608 and 1556) run it, so the cap goes there.

## Nick input

None.

## Scope

**In:**
- In `docs.rs` (or a `docs/cells.rs` beside it): each table row of each
  checked Markdown file is split into cells on unescaped `|`; a cell's
  prose words are its whitespace-separated words once code spans and
  link targets (`](…)`) are removed. Over 60 fails, naming the file, the
  line, the column's header and the count.
- Left unchecked: `tickets/` (as now), `docs/decisions.md` (Nick's words
  verbatim), `docs/adr/` and `docs/research/` (records, not reference).
  The research file in the list above is then left as it is.
- The other 16 cells cut to 60 words or fewer: the detail moves to a
  list or a paragraph under the table, or to the page the cell links to.
  `README.md`'s `shuyi-cli` row keeps every op's name
  (`the_readme_names_every_operation`, `crates/cli/tests/it/docs.rs`).
- `docs/README.md`'s row for `check-docs` says it also caps cells.

**Out (do not do):**
- contract.md's operations table (2873, done: its own test caps each
  `Does` cell at 30 words).
- A cap on anything but table cells: paragraphs, headings, list items.
- Changing a fact while moving it.

## Implementation steps

1. Read `docs.rs` and `links.rs`'s `markdown_files`.
2. Write the cell splitter and the counter as pure functions with unit
   tests, then the check over the files.
3. Run it on the tree and fix what it reports.
4. Run the gates.

## Acceptance criteria

- [ ] `cargo xtask check-docs` fails a cell of 61 prose words, naming
      file, line, column and count, and passes one of 60.
- [ ] Code spans, link targets and escaped `\|` aren't counted or split
      on (unit tests).
- [ ] `tickets/`, `docs/decisions.md`, `docs/adr/` and `docs/research/`
      are not checked.
- [ ] `cargo xtask check-docs` passes on the tree, with no cell
      exempted by name.
- [ ] `the_readme_names_every_operation` passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the splitter (escaped bars, code spans holding `|`, a row with
  no trailing bar); the counter (code spans, links, 60 and 61 words);
  the unchecked folders.
- Snapshot / integration: `check-docs` on a temporary tree with one long
  cell fails with the expected message.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
