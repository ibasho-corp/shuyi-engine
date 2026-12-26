---
id: "2883"
title: "Stale homes after the Crew move and the networking work are fixed, and the roadmap's Parked rows and moved ids outside tickets are checked"
type: bug
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2883 — Stale homes after the Crew move and the networking work are fixed, and the roadmap's Parked rows are checked

## Context

The retro of PRs #838–#941 found text left behind by two moves. Each was
checked here on 2026-12-14.

**The roadmap's *Parked* table names tickets that aren't parked.** The
section says of its tickets "Each one's title starts with `Parked:`"
(`docs/ROADMAP.md`, about line 2103). On 2026-12-22, by the tickets'
titles, 17 of the table's 43 rows (the *Unparked early if* table, from
line 2329) name no parked ticket at all: 1119–1125, 1126–1128, 2106,
2205–2206, 2385–2387 and 2701–2704 are among them. Nick unparked most on
2026-11-28 (`D-2026-11-28.28`). `AGENTS.md` rule 3 sends an agent to this
section, so it can refuse work that is open, and two later tickets had
copied from it that 2119 and 2120 are parked. The section's opening is
stale too: it still calls 3D unparked, which
`D-2026-12-21.4` parked again, and it doesn't say that real time starts
after 0.1.0 (`D-2026-12-21.3`).

Four of the named tickets are even in `tickets/done/`:

- 1140 (lockstep, done in #909): row `1140–1141, 1143–1150`;
- 2118 (noise, `shuyi-procgen`): row `2118–2121, 2735–2738, 2740`;
- 2231 (animation clips, an MVP ticket): row `2231, 2359–2363, …`;
- 2807 (the custom domain): row `2807 (done)`, which the bot marks
  `(done)` like any ticket row and leaves in the table.

No check reads that table: the `(done)` marks (`crates/xtask/src/tickets/marks.rs`)
cover only rows whose first cell is one id, and say nothing of a done
ticket under *Parked*.

**Ids that moved to Shuyi Crew are written bare outside tickets.** The
lint that fails a bare moved id (`crates/xtask/src/tickets/moved.rs`,
`check_bare_ids`, ticket 3756) reads open tickets only. The ids in
`tools/moved-tickets.ron` are written bare (below they are written with
their prefix, as this ticket must) in:

- `.claude/skills/work-ticket/SKILL.md:260`, `:335`, `:351`: the
  worked examples of the messages between sessions (`[shuyi-intent]`,
  `[shuyi-reply]`, the `Coordinated:` line) use crew#3708 and crew#3709,
  bare, as their two tickets;
- `crates/xtask/src/tickets/conflicts.rs:28`: "the planner" with
  crew#3701 bare in parentheses;
- `crates/xtask/src/tickets/peers.rs:29` ("the journal's addressing",
  crew#3730 bare), `:458` (crew#3717 and crew#3718, bare, joined by `-`
  and by `/`, as examples of a title's ids) and `:462` (crew#3730 bare
  after `Minigame`);
- `crates/xtask/src/tickets/questions.rs:280`: crew#3712 bare as an
  example of a doc ref;
- `docs/ticket-commands.md:51`: crew#3703 bare as an example of
  `next-id`'s output.

(Found with `git grep -P` over the ids of `tools/moved-tickets.ron`, an
id not right after `#`, a letter or a digit; history left out:
`docs/adr/`, `docs/research/`, `docs/decisions.md`, `tickets/done/`, and
test files and data.)

**The docs map keeps an engine home for a fact that moved.**
`docs/README.md:51` says "The studio's architecture … (moved to Shuyi
Crew, ADR-0210)" and still gives it a home here (ADR-0187 and
`research/2923-studio-architecture.md`) and a rule to update it here. Its
home is now Shuyi Crew's repository (`github.com/ibasho-corp/shuyi-crew`:
its `README.md` and `docs/`, `docs/live-state.md` among them).

**The last time:** 3756 wrote the bare-id lint for open tickets alone,
one instance of the class; 3758 moved the tickets and left the skills'
examples and the comments. No ticket checked the *Parked* table.

**Docs that say the wrong thing about what is built** (added
2026-12-21):

- `crates/net/README.md` says that `connect` answers `Unsupported` "until
  1142" (about line 182). 1142 is done, and the web has a client. It calls
  the relay (1141), LAN play (1143) and lobbies (1145) parked (lines
  36–55), and `skills/shuyi-net/SKILL.md:20` says the same of the first
  two. None of the three tickets is parked. Check the other tickets both
  pages call parked (1146, 1147, 1148) on the day.
- `docs/ROADMAP.md`'s row of 2616 marks TLS and a cost guard as done.
  `crates/server/README.md` says that neither is there: they are 2640.
- `crates/core/src/perspective.rs` says that a stage and a camera "are
  generic over `P`". Nothing takes a perspective marker yet.
- `AGENTS.md` rule 5 says that devices are touched by `shuyi-app` "and
  later `shuyi-playdate`", and doesn't name `shuyi-server`. Both are built
  (`docs/platform-backends.md`, its table).
- `docs/modules.md` (lines 3–7) lists seven default crates and calls
  everything else a module. `DEFAULT_CRATES` in
  `crates/xtask/src/modules.rs` has nine (`shuyi-embed` and
  `shuyi-embed-macros` too), and `NOT_MODULES` holds `shuyi-sound` and
  `shuyi-sound-out`, which are neither. That file's own header still says
  "seven".
- `docs/formats.md` (about line 1759) says that JPEG, WebP, QOI, JPEG XL,
  FLAC and MP3 "come as plugins in ticket 2203". 2203 is done, and the same
  page documents them (*Formats behind a feature*).
- `tools/layers.ron`, `tools/imports.ron` and `tools/platform-facts.ron`
  say that CI's `layers` job runs their check. `ci.yml` has no such job:
  `checks` runs all three.
- The `run-gates` skill's description, which every session loads, and its
  first command's comment list the fast gates as four or five. The table
  in the same file marks 13 `fast` or `fast if touched`.

Amended 2026-12-22 (audit): the *Parked* table keeps only parked tickets and the lint holds it to that, and five more wrong docs join, with a check on CI's job names.

## Nick input

None.

## Scope

**In:**
- **`docs/ROADMAP.md`'s *Parked* section names only parked tickets.** Drop
  every id that is done or whose title has no `Parked:` from the rows'
  first cells, with its words in the row's text, and delete a row with
  none left. A range that spans both kinds becomes a list.
  - The opening paragraphs say what holds today, each with its decision:
    181 tickets unparked (`D-2026-11-28.28`), new genre work after Shuyi
    Crew and Shuyi Studio are ready (`D-2026-12-16.3`), real time after
    0.1.0 (`D-2026-12-21.3`), 3D parked with no date (`D-2026-12-21.4`).
    So a row that goes doesn't read as "start now".
  - The orders below them stay. Change a sentence there only where it says
    that open work is parked or waits for Visions of Shuyi's launch.
- The bare moved ids above rewritten: a real reference as `crew#NNNN`
  (`conflicts.rs:28`, `peers.rs:29`); an example as an id that never
  moved (the work-ticket skill's messages, `peers.rs:458`/`:462`,
  `questions.rs:280`, `ticket-commands.md:51`), kept self-consistent:
  the skill's two tickets stay two ids throughout §2–§3, branch name
  included, the first still the lower (its tie rule reads it); the
  `peers.rs` examples keep their shapes (a `-` range, a `/` list, a word
  ending in `game`). Its tests' data (`peers/tests.rs`) is not changed.
- `docs/README.md:51`: the row's home becomes Shuyi Crew's repository,
  with ADR-0187 and `research/2923-studio-architecture.md` named as this
  repository's record of the decision, and its last column says a change
  is Shuyi Crew's (ADR-0210), not this repository's.
- **The docs that are wrong:** `crates/net/README.md` (`connect` works on
  the web; the relay, LAN play and lobbies are planned),
  `skills/shuyi-net/SKILL.md` (planned, not parked), and the roadmap's
  2616 row (plain WebSocket, limits and health; TLS and the cost guard are
  2640). The `perspective` docs of `shuyi-core` and `shuyi-ui` say that
  nothing takes a marker yet, and that stages, layers and cameras will.
  Whichever of 3610 and 1120 lands first makes them true. The markers stay
  public, since a 0.x release may still change them (`D-2026-12-01.1`).
  The rest of the Context's list:
  - rule 5 names `shuyi-app`, `shuyi-playdate` and `shuyi-server`, and
    keeps the GBA, the DS and the consoles as later;
  - `docs/modules.md` and `modules.rs`' header list the default crates as
    the code has them, and say what the two sound crates are;
  - the `docs/formats.md` sentence keeps only Yarn Spinner and Ink;
  - the three tool files say `checks`;
  - `run-gates` says "the gates the table marks fast", not a list.
    `AGENTS.md` and this skill stay under their caps in
    `tools/context-budget.ron` (10,900 and 8,000 bytes).
- **Guard 1, the ticket lint** (`cargo xtask ticket-lint`): it fails a
  table row in `docs/ROADMAP.md`'s `## Parked` section (to the next
  `## ` heading) whose first cell names a ticket that is in
  `tickets/done/`, or open with a title that doesn't start with `Parked:`
  (the reader's `fields.parked`): a single id, a list (`, `), or any id a
  range spans (`NNNN–MMMM`, an en dash or `-`; an id of no ticket inside a
  range is skipped). It says "drop NNNN from the row: it is done (or not
  parked), or drop the row when none is left", and that a PR which unparks
  or finishes a ticket edits this table in the same PR.
- **Guard 2, the bare moved-id lint** also reads, beside open tickets:
  `.claude/skills/**/*.md`, `skills/**/*.md`, `AGENTS.md`, and
  `docs/**/*.md` but `docs/adr/`, `docs/research/` and
  `docs/decisions.md` (history); and the comment lines (`//`, `///`,
  `//!`) of tracked `crates/**/*.rs` files but test files (`tests.rs`,
  `*_tests.rs`, anything under a `tests/` folder). `moved.rs` itself is
  left out: its comments show the rule with a moved id. So are
  `.agents/skills/` (generated from `.claude/skills/`, which the sync
  script's `-Check` holds equal), `tickets/` (read as today) and
  `tools/moved-tickets.ron`. Every key of that file counts, `retired`
  ones too. The error is `bare`'s, with the file and line.
- **Guard 3, in the same reader:** in a crate's `README.md` and in
  `skills/**/*.md`, the word "parked" in the same sentence as a ticket's
  id fails when that ticket isn't parked, naming the ticket.
- **Guard 4, `cargo xtask check-docs`:** the words "CI's `<name>` job" in a
  tracked Markdown file or a `tools/*.ron` file fail when no file of
  `.github/workflows/` has a job of that name. The words may break over
  two lines, with a comment's `//` between, as `tools/imports.ron`'s do.
  The history is left out: `docs/adr/`, `docs/research/`,
  `docs/decisions.md` (it names the old `layers` job twice) and
  `tickets/`.

**Out (do not do):**
- Parking or unparking any ticket, and changing the roadmap's orders.
- The module statuses of `docs/modules.ron` (3797).
- Rewriting history: ADRs, research, decisions and done tickets keep
  their bare ids.
- Shuyi Crew's own docs.

**Estimated size:** about 650 lines (code 230, tests 250, docs 170).

## Implementation steps

1. Guard 1: a function beside `marks::unknown_rows` that finds the
   `## Parked` section, reads each table row's first cell into ids
   (ranges expanded), and fails each one done or not parked; called where
   the ticket lint reads the roadmap (`release::lint`). Its failures on
   today's page are the list of what to drop.
2. The edits of *In*, up to the guards. Run `pwsh -File
   scripts/sync-agent-skills.ps1`, then `-Check`, after each skill's edit.
3. Guard 2: in `moved.rs`, a pure `check_bare_ids_in_files` over
   `(path, text)` pairs, reusing `bare_ids` and `bare`; for a `.rs` file
   only the lines whose trimmed text starts with `//`. The caller in
   `tickets.rs`, beside `check_bare_ids` (about line 1188), lists the
   tracked files with `git ls-files` and filters the paths above. Run it
   over the tree and read every hit before finishing (a link target such
   as `…/NNNN-foo.md` is a bare id too).
4. `moved.rs`' header and `tools/moved-tickets.ron`'s comment say what
   it now reads.
5. Guard 3 in the same reader, and Guard 4 in `crates/xtask/src/docs.rs`,
   with the jobs' names read from the workflow files.

## Acceptance criteria

- [ ] Every ticket the first cells of `docs/ROADMAP.md`'s *Parked* table
      name is open with a `Parked:` title, and the section's opening cites
      the four decisions above.
- [ ] The ticket lint fails a *Parked* row naming a done ticket, or an open
      one that isn't parked, by a single id, in a list and inside a range.
- [ ] The bare moved-id lint fails a moved id in a skill, in a doc
      outside the history, and in a comment of a `.rs` file, and passes
      `crew#NNNN`, a test file, and the history.
- [ ] `git grep` of the moved ids over the paths of Guard 2 finds none
      bare, and `cargo xtask ticket-lint` passes.
- [ ] Each doc of the Context's list says what is built, planned and parked
      today, and a crate README that calls an open, unparked ticket parked
      fails the lint.
- [ ] `check-docs` fails a doc that names a CI job no workflow has, and
      passes on the tree.
- [ ] `docs/README.md` gives the studio's architecture no home in this
      repository.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the *Parked* reader on a fixture roadmap: a done id alone, in a
  list, at a range's end and inside it; an open, unparked one alone and
  inside a range; a parked one; a row outside the section; a `(done)`
  mark.
- Unit: Guard 4 on a job of `ci.yml`, one of another workflow, one that
  doesn't exist, that one broken over two comment lines, and that one in
  a file of the history.
- Unit: `check_bare_ids_in_files` on fixture texts: a skill line, a `//!`
  line, a `.rs` code line (not read), a prefixed id (`crew#NNNN`), a
  range ending in a moved id, and a test file.
- Unit: Guard 3 on a README line naming a parked ticket, one that isn't,
  a done one, and an id with no "parked" near it.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
