---
id: "2886"
title: llms-full.txt leaves out the glossary's rows for a newcomer to programming, to making games or to Rust, and fits its budget again
type: bug
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-15
---

# 2886 — llms-full.txt leaves out the glossary's rows for a newcomer to programming, to making games or to Rust, and fits its budget again

## Context

CI's `site` job fails on every PR since 2026-12-15: its step *Check the
docs for agents* (`cargo xtask llms` after `zola build`) says
`llms-full.txt is 400396 bytes, over its budget of 400000`. First seen
on #954 (ticket 3945, run 49443455591, job 152198657543), which changes
nothing under `site/`, `docs/guides/`, `crates/cli/` or `skills/`: the
overrun is `main`'s.

**The merge that crossed it.** Measured in this worktree with Learn's
sources (`site/content/learn`, `docs/guides`, `site/llms-header.md`,
`site/data`) taken from each of `main`'s merges, after `site/errors.sh`,
`cargo xtask site-data` and `site/copy-playground.sh`, as the `site` job
runs them (`--commit HEAD`, so 36 bytes under CI's figure, whose commit
line differs):

| Merge | `llms-full.txt` |
| ----- | --------------- |
| d1b79f726, #943 (3795) | 398 844 |
| 0055624f6, #951 (3796) | 399 151 |
| b2b13fba5, #962 (3818) | 399 262 |
| 731ae82a4, #949 (3792) | 399 842 |
| aa2cd5f09, #961 (3783) | **400 360** |

#961 (`shuyi patch` on `.map` and `.dlg` files, +518 bytes to the
chapters) crossed it; no merge was large. Learn's sources grew on nearly
every merge of the last three days, by 90 to 2 400 bytes each, about
24 000 bytes since 2026-12-11.

**It came back.** Ticket 2876 fixed the same failure on 2026-12-04
(401 167 bytes): it listed the problem codes instead of holding them,
leaving 38 981 bytes of room, and added `FULL_MARGIN_BYTES` (20 000), a
warning annotated on the PR within that margin of the budget. That was
its guard, and it didn't hold: the file entered the margin around
2026-12-13 (ticket 3475's merge, 723e1f12f, by Learn's sources) and the
warning then showed on every PR, all of them, whatever they changed,
for about two days, and no PR acted on it. A warning every PR carries is
noise to each one; the room 2876 made lasted ten days at this rate.

**Why `main` didn't show it.** `main`'s recent `ci.yml` runs were all
cancelled by newer pushes (ticket 3905 covers that), so the failure
first showed on PRs, as it did for 2876.

**What can go.** The glossary (appendix C,
`site/content/learn/book/glossary.md`) is the third largest twin, 34 020
bytes. Each row says in its *New to* column which newcomer needs the
word; of its 153 rows, 98 are for a newcomer to programming, to making
games or to Rust, each a word a chapter explains where its *Where*
column links. ADR-0090 §5 leaves the pages and passages for those
newcomers out of `llms-full.txt` ("an agent has the chapters, the API
docs and the steps' sources") and keeps those for a newcomer to Shuyi.
The glossary's rows were left in only because a table row can't carry a
`newcomer` mark. Leaving them out applies §5's rule; it needs no new ADR.

## Nick input

None.

## Scope

**In:**
- In `llms-full.txt` only, a Markdown table with a `New to` column
  drops each row whose cell names only newcomers in `NOT_FOR_AGENTS`
  (`Programming`, `Making games`, `Rust`; a cell may list several,
  comma-separated). A table left with no row goes, and so does the
  heading whose section it emptied. A cell naming a word that is none of
  `Programming`, `Making games`, `Rust` or `Shuyi` is an error naming
  the page and the word.
- The glossary's own twin (`learn/book/glossary/index.md`) and the page
  keep every row.
- `site/README.md`'s paragraph on `llms-full.txt`.

**Out (do not do):**
- Raising `FULL_BUDGET_BYTES` or changing `FULL_MARGIN_BYTES`.
- Editing the glossary's or the chapters' text.
- Making the margin's warning fail anything, or a ratchet on the PRs
  that grow the file: ticket 3989.
- `main`'s cancelled runs: ticket 3905.

## Implementation steps

1. `crates/xtask/src/llms.rs`: `twin` passes its expanded text, when
   `leave_out` isn't empty, through a new `without_rows_for(shown, text,
   leave_out)`, which finds each table whose header row has a `New to`
   cell (outside code fences), splits rows on `|` not preceded by `\`,
   maps the cell's words to audiences (`Programming` → `programming`,
   `Making games` → `games`, `Rust` → `rust`, `Shuyi` → `shuyi`) and
   drops a row whose audiences are all in `leave_out`; then drops an
   emptied table's heading section.
2. Tests in `crates/xtask/src/llms/tests.rs`.
3. `site/README.md`.

## Acceptance criteria

- [x] On `main` with this change (after `site/errors.sh`, `cargo xtask
      site-data` and the copy scripts), `llms-full.txt` is under its
      budget by more than `FULL_MARGIN_BYTES`, so the margin's warning
      is gone.
- [x] The glossary's twin in `llms-full.txt` holds its *Shuyi* rows and
      none of its *Making games* or *Rust* sections; its own twin holds
      every row.
- [x] A row naming `Programming, Rust` goes; a row naming `Rust, Shuyi`
      stays.
- [x] An unknown word in a `New to` cell is an error.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally, and the PR's `site` job passes.

## Tests required

- Unit: a fixture page with a `New to` table: its rows in the full file
  and in its twin, an emptied section's heading gone, a mixed cell, an
  unknown word.

## Completion notes

Done on 2026-12-15.

- **Measured** at dbf20cb26 plus this branch, after `site/errors.sh`,
  `cargo xtask site-data` and the three copy scripts: `llms-full.txt`
  400 360 bytes before (CI: 400 396, its commit line longer), 379 478
  after, 20 522 under the budget: just outside the 20 000 margin, so no
  warning, with 522 bytes of room before it shows again. The glossary's
  part went from 34 020 bytes to 13 138; its *Making games* and *Rust*
  sections go whole, and its *Shuyi* section keeps its 55 rows for a
  newcomer to Shuyi.
- **`crates/xtask/src/llms/new_to.rs`**, called from `twin` for every
  twin: with an empty `leave_out` (a page's own twin) it keeps every row
  and only names an unknown word, so the error is given once, at the
  twin, as the other twin errors are.
- **Cause, by merge:** #961 (3783) crossed the budget, +518 bytes on
  399 842; the table in Context. No merge was large: Learn grows on most
  merges.
- **Why 2876's guard didn't hold:** the margin's warning was annotated
  on every PR once `main` was inside it, from about 2026-12-13, and no
  PR acted on a warning it didn't cause. 3989 makes the PR that grows
  the file inside the margin fail instead.
- **Why `main` didn't show it:** its `ci.yml` runs were cancelled by
  newer pushes (3905), as on 2026-12-04.
- **Local build:** this worktree's seeded `target/` (3982) linked an
  `xtask.exe` that wouldn't start (`0xC0000139`, entry point not found)
  while the machine was short of commit memory; a build in a fresh
  target folder ran. No ticket: not reproduced, and a machine out of
  memory may explain it.
- **Deviation:** none from the steps.

Guard: `the_full_file_leaves_out_the_rows_new_to_programming_games_or_rust` and `a_new_to_cell_naming_no_newcomer_fails` hold the rule, and the budget's error in CI's `site` job holds the size; the margin's warning that 2876 left didn't stop the creep, and 3989 turns it into a failure for the PR that grows the file.
Book: none, the glossary page is unchanged; only what `llms-full.txt` copies of it changed, which `site/README.md` says.
Skills: none, no schema, template, format or problem code changed.
Follow-ups: 3989
Coordinated: 3502 (both edit `site/README.md`: 3502 at about lines 148 and 360, this ticket the `llms-full.txt` bullet; no overlap, neither waits)
