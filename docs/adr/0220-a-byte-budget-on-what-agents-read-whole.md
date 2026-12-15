# ADR-0220: A byte budget on what every session reads whole, and the run-gates skill's table of gates generated from `GATES`

- **Status:** Accepted
- **Date:** 2026-12-14
- **Related tickets:** 3513 (this), 3946 (the run-gates skill's
  reference files), 3914, 3917, 2844, 3487 (each adds or lowers a row)
- **Extends:** ADR-0049 (a budget kept as data and ratcheted, applied to
  the text an agent reads, not a game's compile)
- **Governs:** `tools/context-budget.ron`, `crates/xtask/src/context.rs`,
  `crates/xtask/src/context/`, `crates/xtask/src/gates.rs`,
  `crates/xtask/src/generated.rs`, `.claude/skills/run-gates/SKILL.md`

## Context

A blind-spot audit (2026-11-23) found that nothing measured the text a
session must read before it touches code, and that each retro's fix adds
prose to the same few files. Measured with CRLF read as LF, the
`work-ticket` skill went from 16,404 bytes (2026-11-23) to 31,989
(2026-12-04) and 40,827 (2026-12-14); `AGENTS.md` from 11,055 to 18,045;
`docs/README.md` from 28,678 to 45,035. A retro of this repository
records gates claimed but not run and conventions missed, and the rules
late in a long file are the ones skimmed (ticket 3513's Context).

The repository already keeps one budget as ratcheted data:
`tools/compile-budget.ron` (ADR-0049, ADR-0120), whose crate count "a
change that adds one raises ... and one that drops some lowers".

The `run-gates` skill, read on every push, held a hand-made table from
each gate to the file of `reference/` that explains it (3946). The gates
themselves are data in `crates/xtask/src/gates.rs` (`GATES`, held to
`ci.yml` by a test); the hand table was not checked, and a gate added
there had no row.

## Decision

1. **The budget is data.** `tools/context-budget.ron` lists each file an
   agent reads whole on every ticket (`AGENTS.md`, `CLAUDE.md`,
   `docs/README.md`, `tickets/README.md`, and the `SKILL.md` of
   `work-ticket`, `run-gates`, `write-ticket` and `document`), the step
   that reads it, and its most bytes; a total for them all; report-only
   rows for files read in part or searched (`docs/decisions.md`, the
   `run-gates` skill's `reference/`), printed and never failed; and a new
   `grid` game's text: its `AGENTS.md` and `crates/rules/AGENTS.md`
   together, and the largest `SKILL.md` of its pack, measured on the
   files `shuyi-cli`'s `plan` makes (what `shuyi new --template grid`
   writes, none written), with the pack's total reported.
2. **Bytes, CRLF read as LF.** Bytes are the same on every model and
   tokenizer; the cap is about size, not price.
3. **The 5 % ratchet.** A cap is at most its file's bytes times 1.05,
   rounded up to the next 100 (`context::cap_for`). A PR that shrinks a
   file lowers the cap to the number the error prints, so a saving is
   kept. A raise carries a comment on its row saying why.
4. **`cargo xtask check-context`** (CI's `tickets` job, and the `tickets'
   checks` gate) fails a file or the total over its cap, a listed file
   that is missing, a malformed budget, and a stale table of gates; each
   error names the file, its size, its cap and the fix. It prints every
   row's bytes and cap.
5. **Merge-safe as the repository's rule asks** (`run-gates`'
   `reference/tickets.md`, *A new check over repo-wide state*). Over a
   cap is the third kind, one a person settles (cut, or raise with a
   reason): an error, which a red `main` reports when two PRs merged
   apart each added text under it. A cap more than 5 % above its file is
   an error only where the branch changed the file or the cap from its
   base (`adr_index::guard_base`; for the game's rows, `templates/` or
   `skills/`), and a warning elsewhere: two PRs that each shrink a file a
   little pass together too, and the next PR that touches the file lowers
   the cap.
6. **The `run-gates` table is generated.** Each `Gate` names its
   `reference` file under `.claude/skills/run-gates/reference/` (a gate
   whose job no file covers names `ci-fails.md`). `gates::skill_table()`
   writes one row a gate (its name, CI job, where it runs, its file)
   between `<!-- The gates: … -->` and `<!-- End of the gates. -->` in
   the skill's `SKILL.md` (`cargo xtask check-context --write`), and
   `check-context` fails a hand edit or a gate added without the table.
   A failed gate's text ends with `see <its reference file>`, so the
   detail is read when it is needed.
7. **One marker helper.** `crates/xtask/src/generated.rs` holds the read,
   the check (`check_block`), the rewrite and the whole block's span
   (`whole_span`) of a block between two marker lines, for this table,
   the ADR index, the changed-by blocks and the roadmap's list. A marker
   counts only at the start of a line.

## Consequences

- A retro's fix that grows a capped file past 5 % fails its PR, which
  then moves the detail to where it is read when needed, or says why in
  the cap's comment. Growth is a choice, written down.
- A file that shrinks has its cap lowered in the same PR. The sessions
  working the capped files (3914, 3945, 3947, 3792) write the number
  `check-context` prints.
- The `run-gates` skill is under 8,000 bytes again, with every gate in
  its table, and the hand table can't drift from `GATES`.
- Two PRs merged apart can still turn `main` red over a cap: by design,
  as only a person can choose what to cut.
- `check-context` builds a game's file list in memory on every run of
  the `tickets` job: milliseconds, no build.

## Alternatives considered

- **Count tokens.** Tokenizers differ by model and change by release; a
  cap in tokens would move under a file that didn't.
- **One cap for all the text.** A total alone lets one file grow by
  taking another's room; a cap a file shows where the growth is. gstack
  caps its always-read text by model tier
  (`docs/research/2925-skills-as-glue.md`), a cap by what is read.
- **A ratchet that always fails a loose cap.** Two PRs that each shrink
  a file under 5 % would pass apart and fail together on `main`: the
  kind of check the repository no longer adds.
- **Make a game in a temp folder** with `shuyi new`, as the `templates`
  job does. It needs a build of `shuyi-cli` and a disk; `plan` gives the
  same files from the code xtask already links.
- **A table with each gate's local rule and CI-only reason.** Those
  strings would take the skill past its own cap; `cargo xtask gates
  --list` prints them.
