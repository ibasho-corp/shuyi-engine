---
id: "3797"
title: "A module answer's status agrees with its tickets: the adr-index bot writes it from tickets/, and a PR never sets it by hand"
type: bug
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3797 — A module answer's status agrees with its tickets

## Context

`shuyi new` and `shuyi modules` show each answer of `docs/modules.ron`
with its `status` (`crates/cli/src/catalog.rs`, `Status`; the wizard's
list, `crates/cli/src/contract/new/prompts.rs` `list`). Nothing holds a
status to the tickets it names. The file's own header says "one that
finishes an answer sets it `ready`", in prose, and
`crates/cli/src/catalog.rs` (about lines 130–146) only parses the word.
The retro of PRs #838–#941 found two answers wrong. Checked here against
`tickets/` on 2026-12-21, 22 of the 35 answers disagree with their
tickets:

- `online/lockstep` (`docs/modules.ron:82`) is `ready`, with tickets
  1140 (done) and 1141 (open: the relay, two machines). 1140's own notes
  (`tickets/done/1140-…md`, *Notes for Nick*) say "no link between two
  players' machines exists yet". 1140's PR (#909) set it `ready` by hand,
  with a `Behaviour:` line saying so.
- `online/server` (`:81`) is `planned`, though its tickets 2614, 2615 and
  2616 are all done. The example that plays against a server, 2790
  (trails online, open), isn't listed.
- `online/rollback` and `online/referee` (`:83`, `:84`) are `parked` and
  name only 1140, which is done. Their work is 2604 and 1147 (rollback)
  and 1146 (the referee), all open.
- `scripts/rhai` is `planned`, though 2101 (the `shuyi-script` crate)
  is done and 2102 is open.
- 17 answers are `parked` with at least one ticket open and no `Parked:`
  in its title: `isometric`, `side-view`, `hex-grid`,
  `first-person-grid`, `first-person`, `third-person`, `top-down-3d`,
  `rigid-body`, `procedural`, `diorama`, `full-3d`, `rts`,
  `visual-novel`, `mystery`, `dungeon-crawler`, `party-rpg`,
  `action-rpg`. Nick unparked their tickets to tier 2 on 2026-11-28
  (`docs/decisions.md`, *the tiers*; 2924), and no PR touched the
  statuses. (`top-down` and `movers` are rightly `parked`: Nick parked
  their tickets again, D-2026-12-16.6.)

`docs/modules.md`'s rows have the same drift: the module rows from
`shuyi-physics` to `shuyi-action` say `parked` for unparked work,
`shuyi-script` says `planned`, and the `shuyi-net` row's
*Serves* cell carries its own statuses in prose ("lockstep … (ready);
rollback and a referee (parked)").

**The last time:** no ticket fixed a status before; the rule lived only
in the header comment of `docs/modules.ron`, so 2924's unparking and
1140's hand-set `ready` went past it. A check that fails a PR would not
be enough either: a ticket-only PR that parks or unparks a ticket may
change only `tickets/`, `docs/ROADMAP.md` and `docs/decisions.md`
(`tickets/README.md`, *Pull requests*), so it could never fix the status
it made stale.

So a status becomes what the roadmap's `(done)` marks already are
(ticket 3906, ADR-0200, which amends ADR-0182): written from `tickets/` by the adr-index bot on
`main` after each merge (`.github/workflows/adr-index.yml`, which runs
`cargo xtask roadmap`), never by a PR.

## Nick input

None.

## Scope

**In:**
- **One rule**, a pure function over the states of an answer's tickets
  (done; open; open with a `Parked:` title):
  - no ticket: `ready`;
  - every ticket done: `ready`;
  - at least one done and at least one open: `building`;
  - none done, at least one open without `Parked:`: `planned`;
  - none done, every one open with `Parked:`: `parked`.
  A ticket named that is in neither folder fails the ticket lint, as a
  roadmap row's unknown id does (`marks::unknown_rows`).
- **The bot writes it.** `cargo xtask roadmap` also rewrites the
  `status:` of each answer in `docs/modules.ron` and the *Status* cell of
  each table row of `docs/modules.md` from that rule; `cargo xtask
  roadmap --check` fails a stale one. `.github/workflows/adr-index.yml`
  adds both files to the `files=(…)` it commits and to its `paths:`
  (with the new source file), and its header comment says so.
- **Either order with 2887:** if 2887 is done, the README's *What it
  makes today* block reads the statuses from `docs/modules.ron`: make
  this ticket's rewrite of them run before that block is written, in
  the same `cargo xtask roadmap` run; if not, nothing to do (2887 reads
  whatever statuses the file holds).
- **A PR never sets one.** `check-docs`' `roadmap --untouched <base>`
  (`crates/xtask/src/tickets/roadmap_guard.rs`) fails a PR that changes
  the status of an answer or a row its base has, naming the bot, as it
  does a `(done)` mark. A new answer or row passes with any status.
- **The ticket lint warns** on a stale status, and never fails a PR for
  it, as it does a stale mark (`marks::stale_marks`).
- **The ticket lists fixed** (this PR may change them; the guard reads
  only the status):
  - `online/server`: `["2614", "2615", "2616", "2790"]`;
  - `online/lockstep`: unchanged, `["1140", "1141"]`;
  - `online/rollback`: `["2604", "1147"]`;
  - `online/referee`: `["1146"]`;
  - `docs/modules.md`'s `shuyi-net` row: *Serves* without the statuses
    in parentheses (the answers' statuses live in `modules.ron`).
- **Docs:** the header of `docs/modules.ron` and the *Status* bullet of
  `docs/modules.md` define the statuses by the rule above and say the
  bot writes them; `Status`'s doc comments in `crates/cli/src/catalog.rs`
  the same; `docs/README.md`'s row for the modules (line 24, "changes
  one's status") says the bot writes it. An ADR (the `write-adr` skill)
  that extends ADR-0200 (the marks written by the bot) with the
  statuses, and amends ADR-0009 §6's catalog row ("its status: planned,
  parked, or ready", which also lacks `building`), by its forward lines
  only (the bot writes the older ADRs' changed-by blocks, ADR-0205).
- Every open ticket counts as open, whatever its `status:` field; only a
  `Parked:` title makes it parked. A row of `docs/modules.md` whose
  *Tickets* cell is `—` is `ready` by the rule; the completion notes name
  any such row the bot flips.

**Out (do not do):**
- Writing the statuses in this PR: its own guard refuses it. The bot
  writes them on `main` after the merge (its `paths:` include the new
  source), and the completion notes list what it changed.
- The guides' `Status:` (`docs/guides/*.md`): `guides.rs` rule 5 already
  fails a planned guide with no open ticket, and a ready guide may name a
  ticket that extends it (`top-down-grid.md` names 2787).
- Which concerns `shuyi new` asks: `wizard.rs`' "nothing to pick
  between" counts `ready` and `planned` answers and stays as it is.
- The roadmap's *Parked* table (2883).

**Estimated size:** about 1,100 lines (code 450, tests 450, docs and ADR 200).

**Split:** past 900 lines, split off `docs/modules.md`'s *Status* cells
(the rewriter, the guard and the lint for the catalog's rows) into a new
ticket; `docs/modules.ron`, which `shuyi` reads, stays here.

## Implementation steps

1. In `crates/xtask/src/modules.rs` (or a new `modules/status.rs`), the
   rule as `fn status_of(states: &[TicketState]) -> Status`, and a
   reader of each answer line of `docs/modules.ron` (one answer a line:
   `(id: …, status: …, tickets: […])`) that rewrites only the word after
   `status: `, leaving every other byte. Ticket states come from the
   ticket lint's `Ticket`s (`crates/xtask/src/tickets.rs`; a `Parked:`
   title as `tickets/README.md` *Parked tickets* says).
2. The same for `docs/modules.md`: each table row whose header has
   *Status* and *Tickets* columns; *Tickets* holds ids, ranges
   (`2701–2704`, an en dash or `-`) and `—` for none. Every id a range
   spans must exist; rewrite a range with a hole into its parts.
3. `cargo xtask roadmap` (`crates/xtask/src/tickets/release.rs` `run`,
   `check_fresh`) writes and checks both files beside the marks.
4. `roadmap_guard::compare`'s sibling for the two files, run by
   `check-docs` with the base it already reads. An answer is keyed by
   `concern/answer` (several concerns have a `none`), a row by its
   table's heading and its first cell.
5. The ticket lint's warning, beside `marks::stale_marks`.
6. The workflow, the ticket lists, the *Serves* cell and the docs, as
   *In* says. Run the rewriter locally to see the answers and the rows
   change; commit none of it.

## Acceptance criteria

- [ ] `cargo xtask roadmap` on the branch rewrites `docs/modules.ron` so
      that `online/lockstep` is `building`, `online/server` `building`
      (2790 open), `online/rollback` and `online/referee` `planned`,
      `scripts/rhai` `building`, and the 17 answers *Context* lists
      `planned` (as `tickets/` stands then), and changes nothing else in the file.
- [ ] A ticket named by an answer or a row that is in neither folder
      fails the ticket lint.
- [ ] `check-docs` fails a PR that changes an existing answer's status
      or row's *Status* from its base, and passes a new answer.
- [ ] The ticket lint warns on a stale status and doesn't fail.
- [ ] `adr-index.yml` commits `docs/modules.ron` and `docs/modules.md`,
      and runs on a change to the rewriter's source.
- [ ] The ADR is written; `docs/modules.ron`'s header, `docs/modules.md`,
      `catalog.rs`' `Status` docs and `docs/README.md` say the bot writes
      the status.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `status_of` for each of the five cases, a `Parked:` ticket beside
  an open one (`planned`), a done one beside a `Parked:` one
  (`building`), and an unknown id.
- Unit: the `modules.ron` rewriter keeps comments, spacing and every
  field but `status`; the `modules.md` rewriter keeps every cell but
  *Status* and expands `2701–2704` and `2613–2617, 1140–1150`.
- Unit: the guard passes an unchanged status and a new answer, and fails
  a changed one, on fixture texts as `roadmap_guard/tests.rs` does.
- A test that reads the repository's `docs/modules.ron` and
  `docs/modules.md` with the real `tickets/` and holds every id they
  name to exist (staleness itself is the bot's `--check` on `main` and
  the lint's warning elsewhere, as for the marks).

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
The `Behaviour:` lines: `shuyi new` and `shuyi modules` show
`online/lockstep` as building, no longer ready, so a new game can't pick
it while its relay ticket is open; and the answers that were parked show as planned.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
