---
id: "4292"
title: "The docs map's *Where to start* has a row for every ticket block and names a section, not a 2,700-line file, and `outline` reads workflows"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4292 — *Where to start* covers every block and names sections

## Context

From the audit of 2026-12-22. `docs/README.md`'s *Where to start* table is
where a session new to an area looks up its ticket's block. Read on that
day, it has three faults:

- **Eight blocks have no row.** The table stops at `35xx`.
  `tickets/README.md` has `36xx` to `43xx` too, where every new ticket of
  their areas goes. The `retro` skill says why such a row is needed and that
  `35xx` was forgotten the same way, but nothing checks it.
- **Continuation rows are copies.** The `32xx`, `33xx`, `34xx` and `35xx`
  rows repeat the lists of `23xx`, `30xx`, `25xx` and `20xx` word for word,
  with full ADR slugs. The map is capped at 43,000 bytes as a file read
  whole (`tools/context-budget.ron`). Eight more copies would not fit.
- **Two cells send a session to a very large file.** `25xx` and `34xx` name
  `docs/contract.md`, 2,752 lines, which already opens with an index that
  links a section per operation (2873, done). `20xx` and `35xx` name
  `.github/workflows/ci.yml`, over 2,600 lines. `cargo xtask outline` gives
  a Markdown file's headings with their line ranges, but answers `(no
  outline)` for a `.yml` (`crates/xtask/src/outline.rs`, `file`).

The `document` skill also says "read the map", though a change needs three
to six of its rows.

**What it saves** (estimates): a contract ticket that reads the index and
one operation's section reads about 10,000 tokens. The whole file is about
75,000, by proportion from a measured part. Nobody measured how many
sessions read it whole, so this is the most it can save, not the average.

## Nick input

None.

## Scope

**In:**
- **One row an area.** The table's first column lists every block of the
  area (`` `20xx`, `35xx`, `39xx`, `42xx` ``), from
  `tickets/README.md`'s *Numbering*. The four copies go.
- **`check-docs` holds it** (`crates/xtask/src/docs.rs`): each two-digit
  block of the *Numbering* table is in exactly one row of *Where to start*,
  and the table names no block *Numbering* lacks. Rows of *Numbering* that
  aren't `NNxx` are skipped. The failure names the block and both files.
- **The cells name sections:**
  - tools and AI support: "`contract.md`'s *The operations* and *The
    answer*, then the section of the operation you change; *The MCP server*
    for the server";
  - assets and formats: the same shape for `docs/formats.md` (2,069 lines),
    by its own headings;
  - repository: "`cargo xtask outline .github/workflows/ci.yml`, then the
    job you change".
- **`outline` reads `.yml` and `.yaml`:** each top-level key, and under
  `jobs:` each job indented, with its line range:

  ```text
  ## .github/workflows/ci.yml
  on  L9-L14
  jobs  L60-L2681
    changes  L62-L70
  ```

  A line scanner is enough, as the Markdown reader is: a key at column 0,
  and in `jobs:` a key at the first indentation seen. A block scalar's
  lines (`run: |`) are deeper, so they are never keys. A comment block right
  above a job belongs to that job's range.
- **A folder's outline** lists its `.yml` files too, so
  `outline .github/workflows` works.
- `contract.md`, `formats.md` and `ci.yml` as `report` rows of
  `tools/context-budget.ron`: printed, never failed, as files read in part.
- The `document` skill's opening says "find the change's rows" in place of
  "read the map". The `retro` skill's reminder about a new block's row
  names the check.
- `usage.txt` and `docs/ticket-commands.md`'s *outline* section.

**Out (do not do):**
- Splitting `contract.md` into a page an operation. It moves about 1,900
  lines, `check-links` checks no anchor, and about 120 open tickets name the
  file. The index already does the job.
- A command that looks the map up by path: `cargo xtask docs-rules` holds
  the rows a path can show, and a search of the map finds the rest.
- `docs/architecture.md` in the cells: 2844 writes that page and adds it.
- The map's long cells: 3558 caps them.
- The line in `work-ticket` that tells a session to use `outline`: 3972.

## Implementation steps

1. `outline.rs`: a `yaml` reader beside `markdown`, its arm in `file`, and
   the extensions in `folder`. Update the module's doc.
2. `docs.rs`: read both tables, and compare the blocks.
3. Rewrite the table. Check each cell against the text it replaces, so no
   ADR or skill is lost.
4. The budget's rows, the skills, `usage.txt`, `docs/ticket-commands.md`,
   then `pwsh -File scripts/sync-agent-skills.ps1`.
5. Lower the map's cap to what `cargo xtask check-context` prints.

## Acceptance criteria

- [ ] `check-docs` fails when a block of *Numbering* has no row in *Where to
      start*, when one is in two rows, and when the table names an unknown
      block (tests).
- [ ] Every block of `tickets/README.md`, `20xx` to `43xx`, is in the table.
- [ ] `cargo xtask outline .github/workflows/ci.yml` lists every job of the
      file once, each range holding that job's last step (a test compares
      the jobs with those `serde_norway` reads).
- [ ] A `run: |` block with a line that looks like a key adds nothing (a
      test).
- [ ] The map's cap in `tools/context-budget.ron` is lower than 43,000.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`outline.rs`): a small workflow with comments above jobs, a block
  scalar and CRLF; a `.yml` with no `jobs:`; the repository's `ci.yml`.
- Unit (`docs.rs`): the block check over made-up tables.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
