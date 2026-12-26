---
id: "3513"
title: "What an agent must read before code has a byte budget, and the run-gates skill's table of gates is generated from gates.rs"
type: infra
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-14
---

# 3513 — What an agent must read before code has a byte budget, and the run-gates skill's table of gates is generated from gates.rs

## Context

A blind-spot audit of the engine (2026-11-23) found that nothing measures
or caps the text a session must read before it touches code, and that
the cost grows with every retro, since each retro's fix adds prose to the
same files. Checked on this branch with `wc -c`:

| File | Bytes | Read by |
| ---- | ----: | ------- |
| `AGENTS.md` (`CLAUDE.md` imports it) | 11,055 | every session |
| `docs/README.md`, the docs map | 28,678 | `work-ticket` §0.1; the `document` skill |
| `tickets/README.md` | 9,627 | `work-ticket` §1 |
| `.claude/skills/work-ticket/SKILL.md` | 16,404 | every ticket |
| `.claude/skills/run-gates/SKILL.md` | 33,854 (684 lines) | every push (`work-ticket` §6) |
| `.claude/skills/write-ticket/SKILL.md` | 11,824 | any follow-up |
| `.claude/skills/document/SKILL.md` | 1,687 | any public change |
| `docs/ROADMAP.md` | 86,370 | `work-ticket` §1: "read `tickets/README.md` and `docs/ROADMAP.md`" |
| `docs/decisions.md` | 98,019 | searched before asking Nick (`work-ticket` §1) |

The first eight come to about 199 KB, about 50k tokens, before the
ticket itself; `docs/decisions.md` adds about 25k more when it is read
whole.

**Measured again on 2026-12-04** (the retro of PRs #720–#830;
`git show <rev>:<file> | tr -d '\r' | wc -c`, at `6c9d3233`, the
previous retro, and at `0839c3e5`, #830):

| File | 2026-11-23 | 2026-11-29 (`6c9d3233`) | 2026-12-04 (`0839c3e5`) |
| ---- | ---------: | ----------------------: | ----------------------: |
| `AGENTS.md` | 11,055 | 13,036 | 13,056 |
| `docs/README.md` | 28,678 | 35,867 | 40,975 |
| `tickets/README.md` | 9,627 | 11,069 | 15,526 |
| `.claude/skills/work-ticket/SKILL.md` | 16,404 | 22,000 | **31,989** |
| `.claude/skills/run-gates/SKILL.md` | 33,854 | 44,674 | 47,795 |
| `.claude/skills/write-ticket/SKILL.md` | 11,824 | 13,551 | 16,100 |
| `.claude/skills/document/SKILL.md` | 1,687 | 2,813 | 2,813 |
| `docs/ROADMAP.md` | 86,370 | 114,617 | 121,706 |
| `docs/decisions.md` | 98,019 | 145,796 | 172,939 |

The `work-ticket` skill, which every ticket reads whole, nearly doubled
in eleven days, and grew 45% in the five days of that retro's window,
in 10 commits. By section, the growth came from:
- §2 *Tell the other sessions* (new, 3,932 bytes; 3729, 3754);
- §3 *Implement*, 5,706 to 8,950 bytes (the Progress section of 3573,
  keeping the other sessions told, and `conflicts`);
- §5 *Archive*, 6,604 to 7,695 bytes.

Each was a retro's or a coordination ticket's fix, added as prose, as
this Context predicted. 3514 (done) took `docs/ROADMAP.md` and
`tickets/README.md` out of the pick (`work-ticket` §1: "Neither
`docs/ROADMAP.md` nor `tickets/README.md` needs reading whole for the
pick"). That takes about 137 KB out of the whole read, but the rest
grew. 3914 measures the coordination tools and may make some of
`work-ticket`'s steps optional.

**Either order with 3914:** if 3914 is done, cap `work-ticket` at its
size after 3914's edits, by step 2's rule (nothing special); if not,
nothing to do (3914's PR lowers the `work-ticket` cap in
`tools/context-budget.ron` by the 5 % rule when its edits shrink the
skill). Two cells of `docs/README.md`'s tables (lines 31 and 32) are 1.5
and 2.2 KB each. A retro of this repository already records gates
claimed but not run and conventions missed, and rules late in a long
file are the ones skimmed.

The largest single file is the `run-gates` skill. It has been changed in
65 commits since the repository started. Most of it is a prose manual of
CI's jobs, one `##` section per job, that repeats what the table of gates
in `crates/xtask/src/gates.rs` already holds as data: `GATES`, 35 gates,
each with its name, its `ci.yml` job, its filter, its local rule, whether
`--fast` runs it, its steps, and, for 13 of them, why CI alone runs it.
Only one gate has a `hint` (what to say after a failure). The module's
own doc comment says the skill "stays the reference for what each gate
checks and how to fix it". A test there
(`every_ci_job_is_a_gate_with_its_filter`) already holds `GATES` to
`ci.yml`, so the table is true; the prose around it is not checked.

The repository already keeps budgets as ratcheted data:
`tools/compile-budget.ron` (ticket 2009, ADR-0049, ADR-0120), whose
dependency count "a change that adds one raises ... and one that drops
some lowers". This ticket does the same for the text an agent always
reads, and makes the `run-gates` skill short: what to run, then a
generated table, with each job's long section moved to a reference file
read only when that gate fails.

Related open tickets:

- **From 3906 (done):** `cargo xtask roadmap` has `--check`
  (`release::check`) and `--untouched` (`tickets/roadmap_guard.rs`, which
  reads the list's block with `release::block_span`), and `run-gates`
  has *A new check over repo-wide state* beside *A new CI job, or a step
  of one*: move them into `generated.rs` and the `tickets` job's
  reference file with the rest.
- 2099 writes a block between two marker comments in `docs/ROADMAP.md`
  from data (`cargo xtask roadmap`), and fails the lint when the block
  differs. This ticket needs the same helper for the `run-gates` table.
- 3514 replaces "read `docs/ROADMAP.md`" in `work-ticket` §1 with a
  command that lists the ready tickets.
- 3917 (done) gave the decisions ids and a standing-rules page.
- 3517 ratchets the size of Rust files and crates.
- 2844 adds `docs/architecture.md` (300 lines or fewer) to the *Read
  first* cells of the `20xx`, `21xx`, `23xx`, `30xx`, `32xx`, `33xx` and
  `35xx` rows of the docs map, so most tickets read it whole.

- crew#3706 (parked, the north star in `docs/ROADMAP.md`) later builds a
  per-ticket context pack whose fixed part this budget caps. Nothing
  here waits for it.

## Nick input

None.

## Scope

**In:**
- `tools/context-budget.ron`: each file an agent reads whole on every
  ticket, with the step that reads it and its most bytes; a total for
  them all; and report-only rows (printed with their size, never failed)
  for the files read in part or searched.
- `cargo xtask check-context`: fails a file over its cap, a cap more than
  5 % above its file's size (the ratchet: a file that shrinks locks the
  saving in), the total over its cap, a listed file that is missing, and
  a stale generated table in the `run-gates` skill. Each error names the
  file, its size, its cap and the fix, with the number to write. Bytes
  are counted with CRLF read as LF. It runs in the `tickets' checks`
  gate and CI's `tickets` job.
- The `run-gates` skill split in two. Its long per-job sections move,
  as they are, to `.claude/skills/run-gates/reference.md` (a `git mv` of
  `SKILL.md`, so `cargo xtask pr-size`'s `-M` counts it as a rename). A
  new, short `SKILL.md` keeps the start (`cargo xtask gates`, `--list`,
  `--fast`, `--base`), the hooks in a few lines, the environment facts,
  and the generated table; its cap is 8,000 bytes.
- A new field on `Gate`, `section`: the heading in `reference.md` that
  holds the gate's detail. A failed gate prints the section's path and
  heading after its output, so the detail is read when it is needed.
- `cargo xtask check-context --write`: rewrites the table between two
  marker comments in the new `SKILL.md`, from `GATES`. Columns: gate,
  CI job, `--fast`, when a local run skips it (the `Local` rule's text),
  CI only (the reason), and the `reference.md` section.
- An ADR (`write-adr`): the text every session reads whole has a byte
  budget kept as data and ratcheted down, and the `run-gates` table is
  generated from `GATES`.
- No public API changes: everything is in `crates/xtask` and the
  repository's own docs. Nothing in the game changes; the game pins no
  file of `.claude/skills/run-gates/`.

**From 2099 (done):** move its marker-block functions (the read,
compare and rewrite of the block between two marker comments, CRLF read
as LF, the file's own line endings kept: `block_span`, `check_roadmap`
and `rewrite`) out of `crates/xtask/src/tickets/release.rs` into a new
`crates/xtask/src/generated.rs`, and use them for both blocks.

**From 3514 (done):** `work-ticket` §1 runs `cargo xtask tickets
ready` and no longer reads `docs/ROADMAP.md` whole; no other step of the
budgeted skills reads it whole either. Give `docs/ROADMAP.md` no row.

**Either order with 2844:** if 2844 is done, `docs/architecture.md` is a
capped row, read by "the *Read first* cell of most blocks", with its cap
by the 5 % rule, and the total counts it; if not, nothing to do (2844
adds that row to `tools/context-budget.ron` and raises the total by its
cap).

- **A new game's always-read text too.**
  - `check-context` also makes a game as `shuyi new --template grid` does, in memory with
    `shuyi-cli`'s `plan` (as `cargo xtask template-lines` does: the same files, none
    written), and checks two caps in `tools/context-budget.ron`:
    - the game's `AGENTS.md` plus `crates/rules/AGENTS.md`;
    - the largest `SKILL.md` of the pack.
  - It also prints the pack's total as a report-only row.
  - Why: a stranger's agent reads these before its first line of a game. The template's
    `AGENTS.md` is 210 lines. The pack's `SKILL.md` files total 189,179 bytes (measured
    2026-11-28). Arcane's 194 KB `rendering.d.ts` shows how this grows.
  - **Either order with 3487:** if 3487 is done, the cap counts its rendered *Common
    mistakes* section; if not, nothing to do (3487 adds its own cap and names this row).
- **From 2925** (`docs/research/2925-skills-as-glue.md`, rows 40 and 45), as the guidance
  for trimming a capped file: cut a line that changes nothing a model
  does, prefer a sharp test of done to a list of steps, and keep one
  source per meaning. gstack caps its always-read text by model tier,
  evidence that a cap per file is the right shape.

**Out (do not do):**
- The command that lists ready tickets, and the `work-ticket` skill's
  §1 pick that uses it: 3514.
- `docs/decisions.md`: a report-only row. Its ids and a standing-rules
  page short enough to read whole are 3917's.
- Size ratchets on Rust files and crates: 3517.
- Editing `docs/ROADMAP.md` or `docs/decisions.md` in any way.
- Shortening `AGENTS.md`, `work-ticket`, `write-ticket`,
  `tickets/README.md` or `docs/README.md` now: each gets its cap at
  today's size by the 5 % rule, and only the ratchet holds them. Rewriting
  what a section of `reference.md` says: it moves as it is, but for
  the lines that become the short `SKILL.md`.
- Changing what any gate runs, when it runs, or a `ci.yml` job, beyond
  adding the `check-context` step.
- The shipped skill pack in `skills/` (a game's skills, read by a game's
  agent): its own budget, if any, is a later question.
- Counting tokens: bytes are stable across models and tokenizers, and
  the cap is about the size, not the price.

**Estimated size:** about 1,300 lines (code 450, tests 400, docs 400,
data 50). The move of `SKILL.md` to `reference.md` counts as a rename.

**Split:** past 1,000 lines, split off steps 5 and 6 (the `section`
field, the generated table and the failure pointer) into a new ticket;
this PR then keeps the budget, the check and the split skill, with the
short `SKILL.md`'s table of gates written by hand.

**Either order with 3548:** if 3548 is done, the run-gates skill's
restated command blocks are already one-line pointers to `cargo xtask
gates --list`, so generate only what is left. If not, nothing to do:
this ticket's generated block replaces them, and 3548 trims only what
remains.

**From 3516 (done):** `crates/xtask/src/generated.rs` exists with
`block`, `replace_block`, `same` and `block_lines`; 3516's changed-by
blocks use it. Step 1 adds `check_block` there and moves 2099's
functions in `tickets/release.rs` onto it, rather than writing the
file. **Either order with
2844:** if 2844 is done, move its marker-block splice onto
`generated.rs`. If not, nothing to do (its clause says to use it).

## Implementation steps

1. **The marker helper.** Move 2099's functions, as above, into
   `crates/xtask/src/generated.rs` with
   `block(text, begin, end) -> Option<&str>`,
   `replace_block(text, begin, end, body) -> Result<String, String>`
   (keeps the file's line endings) and
   `check_block(text, begin, end, body, path, command) -> Option<String>`
   (an error naming the file and the command to run).
2. **The budget file.** `tools/context-budget.ron`, read with `ron` into
   `#[derive(Deserialize)] struct Budget { files: Vec<Row>, total: u64,
   report: Vec<Report> }`, `Row { path, read_by, max_bytes }`,
   `Report { path, read_by }`. A comment at the top says what it is, the
   5 % rule, and that a raise carries a comment saying why, as
   `tools/compile-budget.ron` does. Capped rows: `AGENTS.md`,
   `CLAUDE.md`, `docs/README.md`, `tickets/README.md`, and the
   `SKILL.md` of `work-ticket`, `run-gates`, `write-ticket` and
   `document`, and `docs/architecture.md` as the clause with 2844
   says. Each cap is the file's size after this PR times 1.05,
   rounded up to the next 100 bytes. The total is the sum of those sizes
   times 1.05, rounded the same way. Report rows: `docs/decisions.md`,
   `.claude/skills/run-gates/reference.md` ("read a section, when that
   gate fails"), and `docs/standing-rules.md` (3917, done: `work-ticket`
   reads it first, but only the bot on `main` writes it, so no PR could
   keep it under a cap). With the sizes of 2026-12-04, the caps would be:
   - `work-ticket` 33,600 (31,989 bytes);
   - `write-ticket` 17,000 (16,100);
   - `AGENTS.md` 13,800 (13,056);
   - `docs/README.md` 43,100 (40,975);
   - `tickets/README.md` 16,400 (15,526);
   - `document` 3,000 (2,813);
   - the new `run-gates` `SKILL.md` at most 8,000.

   Recompute them from the sizes when the PR runs. The completion notes
   give each file's size then beside the size here, so the next retro
   sees the growth.
3. **The check.** A new `crates/xtask/src/context.rs` with
   `run(root) -> Vec<String>` (errors) and `report(root) -> String` (a
   table of every row: path, bytes, cap, read by), and `main.rs`'s
   `check-context` and `check-context --write`, with their usage lines.
   The errors, each one line:
   - `<path>: 9,912 bytes, over its cap of 9,800 (tools/context-budget.ron). Move detail to where it is read when needed, or raise the cap with a comment saying why.`
   - `<path>: its cap of 12,000 is more than 5 % above its 10,100 bytes; write 10,700 (tools/context-budget.ron).`
   - the same two for the total;
   - `<path>: listed in tools/context-budget.ron but missing`;
   - the stale table, from `check_block`, naming `cargo xtask check-context --write`.

   The check reads every capped file, so two PRs merged one after the
   other can break it together (the `run-gates` skill's
   `reference/tickets.md`, *A new check over repo-wide state*). A file
   over its cap is the third kind there, one a person settles (cut text,
   or raise the cap with a reason), and stays an error. A cap more than
   5 % above its file is an error only for a row whose file or cap the
   branch changed from its base (`adr_index::guard_base`), and a warning
   otherwise: two PRs that each shrink a file a little, under the 5 %,
   pass apart and together, and the next PR that touches the file
   lowers the cap.
4. **The skill split: done by 3946.** `.claude/skills/run-gates/`
   already holds a short `SKILL.md` and one file a CI job under
   `reference/` (`code.md`, `tickets.md`, …), each read when its job
   fails. Nothing to move. The new `SKILL.md`'s budget is still 8,000
   bytes: what the generated table adds is taken from its paragraph on
   the hooks, which `AGENTS.md`'s *Environment* already holds, cut to the
   work-in-progress push and a pointer.
5. **The `reference` field.** `Gate.reference: &'static str` with a
   `const fn reference(...)` builder: the file under
   `.claude/skills/run-gates/reference/` that holds its job's detail
   (`"code.md"`, `"determinism.md"`); a gate whose job no file covers
   (most CI-only ones) names `ci-fails.md`. A failure's text, after any
   `hint`, ends with `see .claude/skills/run-gates/reference/<file>`,
   and `run_gate` prints it after the step's output. The hints that name
   their file by hand lose that part. Update the module's doc comment:
   the commands are this table's, the skill's table is generated from
   it, and `reference/` holds each job's detail.
6. **The generated table.** `gates::skill_table() -> String`: one row
   per gate in `GATES` order, with `|` in a cell escaped, and four
   columns, short enough for the cap: the gate, its CI job, where it
   runs (`--fast`, `--fast` when its paths changed, a full run, or CI
   only) and its reference file. The local rule's text and the CI-only
   reason stay in `cargo xtask gates --list`, which the skill names.
   `cargo xtask check-context --write` writes it between
   `<!-- The gates: written by cargo xtask check-context --write from crates/xtask/src/gates.rs; do not edit. -->`
   and `<!-- End of the gates. -->`, in place of `SKILL.md`'s hand-made
   table *Each gate's reference*. Run it and commit the block.
7. **The gate.** Add `"cargo xtask check-context"` to the `tickets'
   checks` gate's steps in `GATES`, and a `run: cargo xtask
   check-context` step to the `tickets` job in
   `.github/workflows/ci.yml`, next to `check-docs`.
8. **The ADR**, with the `write-adr` skill, and its row in
   `docs/adr/README.md`.
9. **Docs** (the `document` skill): a row in `docs/README.md`'s
   table of homes for `tools/context-budget.ron` (what agents always
   read, and its budget); the row for *The local gates* says the
   skill's table is generated from `GATES`. `work-ticket` §6 is unchanged:
   it still says to run the `run-gates` skill.
10. Run `cargo xtask check-context` and `pwsh -File
    scripts/sync-agent-skills.ps1 -Check`; fix what they find.

## Acceptance criteria

- [x] `tools/context-budget.ron` lists the capped files of step 2 (eight,
      or nine with `docs/architecture.md` if 2844 is done),
      each with the step that reads it, and the report rows of step 2.
- [x] `cargo xtask check-context` passes on the PR's tree, and prints
      each row's bytes and cap.
- [x] The `work-ticket` skill's row caps it at its size in the PR times
      1.05, rounded up to the next 100 (42,900 at its 40,827 bytes of
      2026-12-14). Text appended that takes the skill one byte past its
      cap fails the check, and the same text that stays under the cap
      passes.
- [x] One byte appended to a capped file past its cap fails it, with the
      file, its size and its cap in the error.
- [x] A cap raised to 6 % above its file fails, with the number to write
      (the size times 1.05, rounded up to the next 100); a cap 5 % above
      passes.
- [x] The total over its cap fails, though every file is under its own.
- [x] A file with CRLF endings counts the same bytes as with LF.
- [x] A report row's file, however large, never fails the check.
- [x] The new `.claude/skills/run-gates/SKILL.md` is at most 8,000 bytes
      and holds a row for every gate in `GATES`, between the markers.
- [x] A hand edit inside the markers fails `check-context`, naming
      `cargo xtask check-context --write`; running it restores the block.
- [x] A gate added to `GATES` without regenerating the table fails
      `check-context`.
- [x] Every gate's `reference` is a file of
      `.claude/skills/run-gates/reference/` (3946 made one file a job).
- [x] A failing gate's output ends with the path of its reference file.
- [ ] ~~`cargo xtask pr-size` counts the move of `SKILL.md` to
      `reference.md` as a rename, not as its whole text added and removed.~~
      (not done: dropped, 3946 split the skill before this ticket; nothing moved here)
- [x] `scripts/sync-agent-skills.ps1 -Check` passes with the loader
      unchanged.
- [x] `cargo xtask check-docs` and `cargo xtask check-links` pass with
      the new files.
- [x] The ADR is written; the adr-index bot writes its index row on
      `main` after the merge (ADR-0182: `check-docs` fails a PR that
      writes it).
- [x] The book's chapter is updated (2802), or the completion notes have
      a `Book:` line saying why not (the book is for people making games;
      this is the repository's own process).
- [x] `gates --fast` and the touched crates' clippy and tests pass
      locally.

## Tests required

- Unit (`context.rs`): over the cap; exactly at the cap; the ratchet's
  5 % edge on both sides, with the number written; the total; a missing
  file; CRLF and LF counted equal; a report row never failing; a
  malformed `tools/context-budget.ron` naming the file.
- Unit (`generated.rs`): a block found, replaced keeping CRLF or LF, a
  missing marker, an end marker before the begin marker, and an equal
  block passing.
- Unit (`gates.rs`): `skill_table()` has one row per gate in order and
  escapes `|`; every `section` names a heading that exists in
  `.claude/skills/run-gates/reference.md` (read from the repository);
  a failed gate's text ends with the section line.
- Integration: `cargo xtask check-context` on the repository passes, and
  the generated block in `SKILL.md` equals `skill_table()`.

## Completion notes

What was done:
- `tools/context-budget.ron` caps the eight files every ticket reads
  whole, their total, and a new `grid` game's `AGENTS.md` +
  `crates/rules/AGENTS.md` and its pack's largest `SKILL.md`; it reports
  `docs/decisions.md`, the `run-gates` skill's `reference/` folder and
  the game pack's total. `cargo xtask check-context`
  (`crates/xtask/src/context.rs`) holds them, with CRLF read as LF and
  the 5 % ratchet, and prints a table of every row. It runs in the
  `tickets' checks` gate and CI's `tickets` job. ADR-0220.
- `crates/xtask/src/generated.rs` gains `whole_span` and `check_block`;
  the roadmap's list (`tickets/release.rs`' `block_span`) is read through
  it.
- Each `Gate` names its `reference` file; a failure's text ends with
  `see .claude/skills/run-gates/reference/<file>`, also printed after the
  step's output. The skill's hand-made table is now generated from
  `GATES` between two markers (`check-context --write`).
- Sizes then and now (bytes, CRLF read as LF), for the next retro:

  | File | 2026-12-04 | This PR (2026-12-14) | Cap |
  | ---- | ---------: | -------------------: | --: |
  | `AGENTS.md` | 13,056 | 18,045 | 19,000 |
  | `CLAUDE.md` | | 84 | 100 |
  | `docs/README.md` | 40,975 | 45,519 | 47,800 |
  | `tickets/README.md` | 15,526 | 19,925 | 21,000 |
  | `work-ticket` | 31,989 | 40,827 | 42,900 |
  | `run-gates` | 47,795 | 7,984 | 8,000 |
  | `write-ticket` | 16,100 | 19,774 | 20,800 |
  | `document` | 2,813 | 2,813 | 3,000 |
  | the total | | 154,971 | 162,800 |
  | a new `grid` game's two `AGENTS.md` | | 16,890 | 17,800 |
  | its largest skill (`shuyi-ship`) | | 21,973 | 23,100 |

Deviations (the ticket was 21 days old; checked against `main` first):
- **The skill split was done by 3946** (`SKILL.md` and one
  `reference/<job>.md` a CI job). Step 4 had nothing to move, so each
  gate names a file (`reference`), not a heading of one `reference.md`
  (`section`), and the rename criterion is dropped. Ungrouped CI-only
  gates name `ci-fails.md`.
- **The table has four columns** (gate, CI job, where it runs, file):
  with each local rule's text and CI-only reason it was past the 8,000
  bytes; `cargo xtask gates --list` prints those. To fit, the skill's
  paragraphs on `cargo xtask gates` and the hooks were cut to what a
  push needs (`AGENTS.md`'s *Environment* holds the hooks whole).
- **Merge-safe ratchet** (the `run-gates` skill's *A new check over
  repo-wide state*, which the ticket predates): a cap more than 5 % above
  its file fails only where the branch changed the file or the cap from
  its base, and warns elsewhere. Over a cap always fails.
- **The game is composed in memory** with `shuyi-cli`'s `plan`, as
  `template-lines` does, not written to a temp folder by `shuyi new`.
- **No ADR index row:** the adr-index bot writes it on `main`
  (ADR-0182).
- **A marker counts only at the start of a line** in the roadmap's list
  too, as `generated.rs` reads every block: a ticket title holding the
  marker no longer stops `cargo xtask roadmap` (its test says so).
- `CLAUDE.md` is capped (100 bytes) as step 2 lists it.
- `tools/sound-parity/footprint.ron`: the sound gates' new lines, and
  the skill's table rows for them, are quoted for the give-up.
- **3972** (filed by the retro of 2026-12-14, after this ticket) plans a
  second budget over the same files, in words. Its text now says what
  holds: build on `check-context`, adding the `Reading:` line a raised
  cap needs and `--fast`, not a second file.

Split: none. Steps 5 and 6 (the `reference` field and the generated
table) were the planned split point; the PR stayed under 1,500 counted
lines with them.
Book: none, the book is for people making games; this is the
repository's own process, and no public API changed.
Skills: none, the skill pack is untouched.
No break.
Nick input: none.
Coordinated: 3783, 3818 told (intent sent; no overlap answered)
Coordinated: 3945 (#954 moves its new *Hooks* and *Scanners* into `run-gates/reference/` files with a pointer, so the skill stays under 8,000 bytes; the second to land keeps this PR's generated table block; it writes the caps `check-context` prints for `AGENTS.md` and `docs/README.md`)
Coordinated: 3792, 3947, 3949, 3950, 3948 (each changes a capped file within or under its cap; whichever lands second measures after the first, writing the caps `check-context` prints)
Coordinated: 3917 (#963 landed first, so this PR's merge of `main` added `docs/standing-rules.md` as a report row)
Coordinated: 3980 (its new `lld` gate takes `.reference("code.md")` and its table row from `check-context --write`, by whichever PR lands second); 3982 (its `work-ticket` and `AGENTS.md` edits write the caps `check-context` prints)
Coordinated: 3796, 3951, 3948 (separate hunks of `ci.yml`, `main.rs` and `usage.txt`; the second keeps both)
Follow-ups: none
