---
id: "3516"
title: ADRs say what they amend, supersede and govern, and their changed-by links and index rows are generated
type: infra
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["3034", "3565"]
nick_input: none
completed: 2026-12-05
---

# 3516 — ADRs say what they amend, supersede and govern, and their changed-by links and index rows are generated

## Context

An accepted ADR is never edited to change its meaning
(`docs/adr/README.md`). So a rule changes section by section in later
ADRs. ADR-0008 is extended by 0012, 0024, 0057, 0058, 0062, 0081 and
0128. ADR-0003 is changed by 0011, 0015 and 0134. Agents and code
comments link straight to an ADR's file, so the file has to say what
changed it. Today two hand-written places say so, the old ADR's
`Status:` line and its row in the index, and the `write-adr` skill
(step 5) asks for both. They drift.

A blind-spot audit of the engine (2026-11) found this. It said "87 of
136 ADR files" disagree with the index. That count compared every ADR
id in the Status line with every id in the row, and the row also holds
"extends ADR-NNNN", which the files keep on a separate `Extends:` line.
So it overcounts. A script over `docs/adr/` on this branch (137 ADRs,
0001–0138 without 0136, which open PR 532 adds) counts this instead:

- 40 ADRs are said, by their Status line or their index row, to be
  extended, amended, narrowed or superseded by a later one. For 19 of
  them the two name different ADRs. Some examples:
  - ADR-0008's Status names 0057, 0058, 0062, 0081 and 0128. Its row
    names 0012, 0024, 0057, 0081 and 0128.
  - ADR-0020's Status says amended by ADR-0127, and 0127's `Amends:`
    line agrees. Its row says ADR-0129, and 0129 never names 0020. The
    row is wrong.
  - ADR-0024's Status names 0056 and 0128. Its row names 0076, 0079 and
    0128.
- Those 40 ADRs have 68 such links. About 21 of them have no `Extends:`,
  `Amends:` or `Supersedes:` line in the newer ADR to say so. Examples:
  0057 for 0008, 0084 for 0005, 0089 and 0107 for 0026.
- The forward lines exist but are not used: 54 ADRs have `Extends:`, 12
  have `Amends:` and 4 have `Supersedes:`. Nothing reads them.
- Nothing says which ADRs govern a crate or a path. To learn the rule
  for a file, an agent reads the index and every amendment.
- `cargo xtask check-docs` checks ADRs only for two files sharing one
  number (`ids::duplicate_adrs`, `crates/xtask/src/ids.rs`).

Nick's decisions have the same problem. `docs/decisions.md` is 98,019
bytes in 50 dated parts. Each part has his words verbatim and the rules
that follow from them: 4 parts have one `**Rule:**` line, and 46 have a
`**Rules:**` list, about 188 bullets in all, each opening with a bold
phrase ("- **The MVP is parity.** …"). No rule has an id,
and nothing marks one as revised (only one line in the file says
a rule is superseded). The `work-ticket` skill tells a session to stop when
`decisions.md` doesn't hold an answer, and the only way to know is to
read the whole file.

Builds on: [ADR-0001](../../docs/adr/0001-record-architecture-decisions.md),
the `write-adr` and `ask-nick` skills, and the docs map
(`docs/README.md`).

**ADR-0136 (3034, done):** this ticket rewrites the Status line of every
ADR that something amends, and regenerates the index. The macroquad
research added ADR-0136 and amended ADR-0021 and ADR-0068; they get
their lines like the rest.

3705 and 3706 (parked, the north star in `docs/ROADMAP.md`) are
blocked by this ticket: they read `docs/standing-rules.md` as the
charter and the `Governs:` lines to choose which ADRs a context pack
carries. Nothing here changes for them.

## Nick input

None. Nick's words in `docs/decisions.md` stay exactly as they are. This
ticket adds ids and links only to the rules (the `**Rule:**` lines and
the `**Rules:**` bullets), which the agent writes.

## Scope

**Split (done):** the decisions (steps 7–9 below, the bullets *Decision
ids*, *`docs/standing-rules.md`* and *The ticket lint*, the decisions'
part of *The migration*, and the `ask-nick` and `work-ticket` reading
changes) moved to 3917 at its split point, below.

**In:**
- **Forward lines are the source.** A newer ADR says what it changes, in
  its own bullet lines, which it may always edit:
  `- **Extends:**`, `- **Amends:**`, `- **Narrows:**`,
  `- **Supersedes:**`. Each names `ADR-NNNN`, an optional `§N`, and a
  short note in brackets: `ADR-0008 §4 (an image's sidecar is its import
  settings file)`. A whole-ADR `Supersedes:` (no `§`) makes the old one
  `Superseded`.
- **A `- **Governs:**` line** on each ADR not superseded whole: the
  repository paths it rules, as files or folders (a folder covers what
  is under it). No glob syntax, so no new dependency. A process ADR names
  its files (`tickets/`, `.claude/skills/write-ticket/`).
- **Generated backlinks.** `cargo xtask adrs --write` writes, in each
  ADR that a later one changes, a block under its bullet lines, between
  `<!-- changed-by: generated by cargo xtask adrs -->` and
  `<!-- /changed-by -->`: one line per later ADR, with its verb, section
  and note. The `Status:` line keeps only the state and the hand-written
  notes ("Accepted; its tickets are parked"). A generated block is
  navigation, not a change of meaning, so ADR-0001's rule holds.
- **A generated index.** The same command writes the index rows of
  `docs/adr/README.md`: number, title (the file's heading), and Status
  (the file's Status line, then the changed-by list in short form). The
  text above the table stays hand-written.
- **Only the bot on `main` writes generated text** (3565). A PR never
  runs `--write` on an old ADR's changed-by block or the index: it adds
  its own ADR with its forward lines, and 3565's workflow runs
  `adrs --write` after the merge. Two PRs that each extend ADR-0008 then
  touch only their own new files, so they don't conflict in ADR-0008.
- **The check.** `cargo xtask check-docs` runs `adrs` in check mode,
  with 3565's modes: on a PR, and by hand on any branch but `main`, it
  fails a generated block or index row that differs from the base's (in
  CI the PR's base branch, by hand the merge base with `origin/main`: a
  PR edited it); the bot's run on `main` fails one that differs from
  what `--write` would make. In every mode it fails a forward line naming an
  ADR that doesn't exist; a
  `Governs:` path that no tracked file is under; an ADR, not superseded
  whole, with no `Governs:` line.
- **`cargo xtask adrs-for <path>...`:** prints each ADR whose `Governs:`
  covers the path, oldest first, each with the ADRs that change it, and
  "no ADR governs this path" when none does.
- **Decision ids.** Each rule gets an id and topics in a code span after
  its bold lead: ``**Rule:** `D-YYYY-MM-DD.N` (topic, topic) …`` for a
  single rule, and ``- **The MVP is parity.** `D-2026-10-14.1` (scope)
  …`` for a bullet of a `**Rules:**` list. The id is the part's date and
  the rule's number within that day. Topics come from a list at the top
  of the file (about 15: `scope`, `licenses`, `parking`,
  `contributions`, `targets`, `networking` …). A rule a later decision
  replaces gets, at its end, `**Revised by:** D-YYYY-MM-DD.N.`
  The headings don't change, so links to
  `docs/decisions.md#2026-11-10-no-prs-or-issues-on-other-projects`
  keep working.
- **`docs/standing-rules.md`**, written by `cargo xtask adrs --write`:
  for each topic, the rules no later one revises, each a line with its
  id and a link to its part. A page or two. `check-docs` fails it when
  stale, and fails a duplicate id, a rule without an id, an
  unknown topic, and a `Revised by:` naming an unknown id.
- **The ticket lint** fails a `D-YYYY-MM-DD.N` in a ticket that
  `docs/decisions.md` doesn't hold.
- **The migration**, in this PR: forward lines added where they are
  missing (the about 21 above), each old Status line's changed-by text
  moved into forward lines and dropped, a `Governs:` line on every ADR,
  ids and topics on all the rules (about 192), and `Revised by:` on each rule a later
  part replaces. Where Status and the index disagree, read both ADRs and
  write the forward line that is true (0020's is 0127, not 0129).
- **The skills and the map.** `write-adr` step 4 and 5: write the
  forward line and `Governs:` in the new ADR, and touch neither the old
  ADR's block nor the index rows: the bot writes them after the merge. `ask-nick`:
  a new part's rule gets its id and topics, and a rule it replaces gets
  `Revised by:`. `work-ticket`: read `docs/standing-rules.md` first and
  the decision parts it links, and run `adrs-for` on the files the
  ticket edits. The docs map gets rows for `docs/standing-rules.md`
  (generated) and the ADR lines.
- An ADR (the `write-adr` skill): ADRs' changes are recorded on the newer
  ADR, backlinks and the index are generated, `Governs:` says where an
  ADR applies, and decisions have ids. It amends ADR-0001 and uses its
  own format.
- No public type of an engine crate changes. `xtask` is not published.

**From 3565 (done):** only its bot on `main` writes generated text
(ADR-0182). Its generator is `cargo xtask adr-index`
(`crates/xtask/src/adr_index.rs`: `--write`, `--check`, `--untouched`,
and `guard_base`, which `check-docs` runs), its workflow
`.github/workflows/adr-index.yml`. `adrs --write` replaces that
generator (keep the command as an alias or update the workflow), and the
workflow also runs on forward-line changes and writes the changed-by
blocks. Its migration copied every row's extra clauses into the ADR
files' `Status:` lines, so the changed-by lists start from those lines.

**From 3906 (done):** `adr-index.yml` also runs `cargo xtask roadmap`
and commits `docs/ROADMAP.md` with the index in one commit (`Indexes:
refresh after <sha>`), and checks it with `roadmap --check`: keep that
step after `adrs --write`'s steps. `check-docs` runs the roadmap's
`--untouched` through `adr_index::guard_with` beside the index's (ADR-0200
amends ADR-0182): keep it when `adrs` replaces `adr_index.rs`.

**Out (do not do):**
- Editing Nick's words in `docs/decisions.md`, or any heading there.
- Consolidating ADRs (one new ADR that supersedes a long chain, such as
  0008's). This ticket makes the chains visible; writing one is its own
  ticket.
- An MCP tool for `adrs-for`. ADRs are the engine's developers' facts,
  and the engine binary doesn't embed them. The docs search is 3412's.
- The parked orderings in `docs/ROADMAP.md` and a generated roadmap:
  3514's. The shape of parked tickets: 3515's.
- A byte budget on the agents' required reading: 3513's
  `tools/context-budget.ron`, where `docs/decisions.md` is a report-only
  row. This ticket only gives `work-ticket` a shorter page to read
  first. **Either order with 3513:** if 3513 is done,
  `docs/standing-rules.md` is required reading (the `work-ticket` change
  above), so add it to `tools/context-budget.ron` as a capped row; if
  not, nothing to do (3513 adds the row when it lands).
- Any edit to `docs/ROADMAP.md`.
- The short list of ADRs to read first, part 5 of
  `docs/architecture.md` ("Read these ADRs first"), is 2844's.
  **Either order with 2844:** if 2844 is done, the header that
  `adrs --write` puts on `docs/standing-rules.md` links that list, and
  part 5 links `docs/standing-rules.md` and `cargo xtask adrs-for`; if
  not, nothing to do (2844 adds both links when it lands).

**Estimated size:** about 1,900 lines (code 650, tests 450, docs 200,
hand-written data 600), doubled from the steps. The data is the
migration: forward and `Governs:` lines in about 137 ADRs, and ids on 50
rules. The generated blocks, index rows and `standing-rules.md` are
generated files and not counted.

**Split:** past 1,000 lines, split off the decisions (steps 7–9: the
rule ids, `standing-rules.md`, the ticket lint's id check and the
`ask-nick` change) into a new ticket, blocked by this one.

**From 2099 (done):** the read, compare and rewrite of a block between
two marker comments (CRLF read as LF, the file's line endings kept) are
in `crates/xtask/src/tickets/release.rs` (`block_span`, `check_roadmap`,
`rewrite`), and 3513 moves them to `crates/xtask/src/generated.rs`.
**Either order with 3513 and 2844** (the redundancy sweep of
2026-11-28): if 3513 or 2844 is done, use the `generated.rs` it wrote;
if not, write `generated.rs` as 3513's Scope says, moving 2099's
functions into it, and 3513 and 2844 use it.

## Implementation steps

1. `crates/xtask/src/adrs.rs` (new): parse each `docs/adr/NNNN-*.md`
   (not `0000-template.md`): number, heading title, the bullet lines
   (`Status`, `Extends`, `Amends`, `Narrows`, `Supersedes`, `Governs`;
   a line may wrap, as 0008's does), and the generated block. Parse a
   reference as `ADR-NNNN` or a link `[ADR-NNNN](NNNN-….md)` (0135
   writes the link form), with optional `§`s and a bracketed note. Skip
   `game ADR-NNNN`.
2. Build the graph: for each ADR, the list of later ADRs that change it,
   with verb, sections and note, in number order. A whole-ADR
   supersede sets the state.
3. Render: the changed-by block of each changed ADR, the index rows
   (Status line + `; ` + the short list, as today's rows read:
   "extended by ADR-0057 (§4: …)"), and `--write` / check modes. Keep
   the files' line endings LF.
4. `cargo xtask adrs [--write]` and `cargo xtask adrs-for <path>...` in
   `crates/xtask/src/main.rs`, with usage text. Call the check from the
   `check-docs` arm, beside `ids::duplicate_adrs`. Walk tracked files
   with `git ls-files` for the `Governs:` check, as `paths.rs` does.
5. Migrate the ADRs: for every link the old Status lines and the index
   rows hold today, make sure the newer ADR has the forward line (read
   both where they disagree). Then drop the changed-by text from the old
   Status lines, add `Governs:` to every ADR, and run `--write`. Diff the
   new index against the old one and check each changed row by hand.
6. ADR for the format; update `docs/adr/README.md`'s text above the
   table, `docs/adr/0000-template.md` (the new lines), and the
   `write-adr` skill.
7. Decisions: parse `docs/decisions.md`'s rules (the `**Rule:**` lines
   and each bullet of a `**Rules:**` list), their ids and topics, the
   topic list, and `**Revised by:**`. Add ids and topics to every rule. Read the file through once, oldest first, and mark each rule a
   later part replaces (for example a parked area that a later part
   unparks).
8. Render `docs/standing-rules.md` from step 7 in `adrs --write`, and
   check it, the ids, topics and `Revised by:` in `check-docs`. Add the
   page to the docs map.
9. In `crates/xtask/src/tickets.rs`, fail a ticket that names a
   `D-YYYY-MM-DD.N` that `docs/decisions.md` doesn't hold. Update the
   `ask-nick` and `work-ticket` skills, then run
   `pwsh -File scripts/sync-agent-skills.ps1`.

## Acceptance criteria

- [x] Every link from an old ADR to a newer one that changes it is a
      forward line in the newer ADR, and the old ADR's changed-by block
      and index row are generated from those lines.
- [x] ADR-0008's block and row name the same ADRs (0012, 0024, 0057,
      0058, 0062, 0081 and 0128, or what reading them shows is true), and
      ADR-0020's name 0127, not 0129.
- [x] Editing a generated block or index row by hand fails
      `cargo xtask check-docs`, and `cargo xtask adrs --write` restores
      it.
- [x] A forward line naming a missing ADR, a `Governs:` path with no
      tracked file under it, and an ADR with no `Governs:` line each fail
      `check-docs` with the file and line.
- [x] `cargo xtask adrs-for crates/xtask/src/ids.rs` lists at least one
      ADR, and a path no ADR governs says so.
- [ ] ~~Every rule in `docs/decisions.md` (each `**Rule:**` line and each
      `**Rules:**` bullet) has a unique id and known topics, and Nick's
      quoted words and the headings are byte-for-byte unchanged (a diff
      of the file adds only ids, topics, `**Revised by:**` and the topic
      list).~~ (not done: moved to 3917)
- [ ] ~~`docs/standing-rules.md` lists each topic's unrevised rules, and
      `check-docs` fails it when stale.~~ (not done: moved to 3917)
- [ ] ~~A ticket naming an unknown `D-…` id fails `cargo xtask ticket-lint`.~~ (not done: moved to 3917)
- [x] The `write-adr` and `work-ticket` skills say the new steps (the
      `ask-nick` part moved to 3917), and
      `scripts/sync-agent-skills.ps1 -Check` passes.
- [x] The ADR is in `docs/adr/` and in the generated index (the bot adds its row after the merge).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] All gates in the `run-gates` skill pass (locally `gates --fast` and xtask's clippy and tests; CI runs the rest).

## Tests required

- Unit (`adrs.rs`): parsing a wrapped bullet line, a link-form
  reference, a `§` list and a note; `game ADR-NNNN` skipped; a whole
  supersede sets the state; the block and row rendered for a fixture of
  three ADRs; check mode finds a hand-edited block, a missing ADR and a
  stale `Governs:` path.
- Unit: `adrs-for` on a file under a governed folder, on the folder
  itself, and on an ungoverned path.
- Unit (decisions): a rule's id and topics parsed; a duplicate id, an
  unknown topic and a `Revised by:` to a missing id each found; a
  revised rule left out of `standing-rules.md`.
- Unit (`tickets.rs`): a known and an unknown `D-…` id in a ticket.
- Integration: `check-docs` passes on the repository after the
  migration, and `adrs --write` then changes nothing.

## Completion notes

**What was done.** `crates/xtask/src/adrs.rs` reads each ADR's forward
lines (`Extends:`, `Amends:`, `Narrows:`, `Supersedes:`; wrapped lines,
link-form references, `§` lists, notes, `game ADR-NNNN` skipped) and its
`Governs:` line, builds who changes whom, and renders each changed ADR's
changed-by block and its index row (`crates/xtask/src/adr_index.rs`
now takes its rows from it). `cargo xtask adrs [--write | --check |
--untouched <base>]` (`adr-index` stays as its other name) and
`cargo xtask adrs-for <path>...` are in `main.rs`; `check-docs` runs the
lint in every mode and the base guard on a branch, which now also holds
each changed ADR file's block to the base's. `check-links` leaves the
blocks' links to the bot. `crates/xtask/src/generated.rs` holds the
marker-block helpers (`block`, `replace_block`, `same`, `block_lines`).
The bot's workflow runs `adrs --write`, commits `docs/adr` with the
roadmap, and runs on the new files. ADR-0205 records the format; the
template, `docs/adr/README.md`'s text, the docs map, and the `write-adr`
(steps 4 and 5) and `work-ticket` (§0, `adrs-for`) skills say it.

**The migration.** All 202 ADRs: every link the old Status lines held
(148, of which 26 had no forward line in the newer ADR) is now a forward
line in the newer ADR; 19 forward lines were rewritten into the item
form (words moved into the note); `Lifts:` (0011), `Resolves:` (0066,
0147) and the hand-written `Amended by [ADR-0155]` bullets (0006, 0008)
became forward lines; the Status lines keep only their state and
hand-written notes; every ADR has a `Governs:` line, each path checked
tracked by the lint. `adrs --write`, run on the branch and diffed: every
ADR number each old row named is on the new row of the ADR it links
(the newer ADR's own "extends ADR-X" now shows on X's row), and no link
was lost. ADR-0008's row names 0011, 0012, 0013, 0015, 0021, 0024, 0025,
0026, 0027, 0032, 0052, 0057, 0058, 0060, 0062, 0081 (extended and
narrowed), 0128, 0140 and 0155; ADR-0020's names 0127.

**Deviations.**
- Split at the ticket's split point: the decisions (steps 7–9, their
  criteria and tests, the `ask-nick` change and `work-ticket`'s reading
  of `docs/standing-rules.md`) are 3917, blocked by this one. The PR was
  past 2,000 counted lines without them.
- No generated text is in this PR. `check-docs` fails a PR whose index
  rows differ from its base's (3565), so the index, and with it the
  blocks, are written by the bot's first run after the merge. The
  integration test checks instead that the repository passes the lint
  and that writing the blocks is a fixed point, in memory.
- A Status line's own "extends ADR-X" is dropped too, not only "extended
  by": the forward line holds it, and the index shows each link once, on
  the older ADR's row.
- `generated.rs` has no `check_block` (unused here; 3513 adds it), and
  2099's functions stay in `tickets/release.rs` for 3513 to move, as its
  clause now says.
- The ticket's counts were from 137 ADRs; there are 202, and the counts
  above are today's.
- A row of an ADR superseded whole reads `Superseded` in place of its
  leading `Accepted` or `Proposed`. No ADR is superseded whole today.

**After CodeRabbit's review.** Where an old Status line's note said
more than the newer ADR's forward note, the forward item now carries it
(49 ADRs; a script compared every link's old note with the generated
row's), since the generated line would otherwise have lost it (ADR-0097's
from ADR-0128 was the one found). Forward lines added that the Status
lines never named: ADR-0067 and ADR-0068 extend ADR-0066, ADR-0100
extends ADR-0096, ADR-0178 amends ADR-0163. 91 `Governs:` lines gained
the implementing files the review named. `adrs-for` on a folder also
lists the ADRs that govern a path under it. A marker counts only at the
start of a line, as ADR-0205 quotes the markers in its text.

**For Nick.** Nothing to decide. The `Governs:` lines were drafted per
ADR from what each decides and the files it names; a parked ADR whose
crate doesn't exist yet governs the nearest existing files (its guide,
`docs/modules.ron`, or the core module it would build on). A wrong path
is fixed by editing the ADR's own line.

Follow-ups: 3917
Book: none, no public item changes: `xtask` is not published, and the change is to how ADRs are written
Size: 2,793 counted lines, finished and tested before the split point was reached past the decisions; the generator, the Status lines' migration and the `Governs:` lint can't land apart (the bot would drop the links the Status lines hold, and the lint fails every ADR without its line)
Coordinated: no peers
