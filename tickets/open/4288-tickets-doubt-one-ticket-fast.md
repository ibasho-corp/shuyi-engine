---
id: "4288"
title: "`tickets doubt NNNN` reads the footprints of the tickets it needs, not of all 971, and a footprint finds a path without scanning every tracked file"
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

# 4288 — `tickets doubt NNNN` does only the work its answer needs

## Context

The `write-ticket` skill has each new ticket run `cargo xtask tickets
doubt <NNNN>` (*Check the dependency chain*). Ticket 3570 measured the
command at about 20 seconds over 683 open tickets, "most of it the
footprints". There are 971 now; if the time grows with the count, that is
about 28 seconds (an estimate: nobody has timed it since).

Read in the code on 2026-12-22, not timed:

- **All tickets are predicted, then most answers are dropped.**
  `doubt::run` (`crates/xtask/src/tickets/doubt.rs:908`) calls
  `footprint::predict` for every open ticket, and applies the ids it was
  given only at the end (`found.retain`, `:959`).
- **Each word of a ticket is looked up by a full scan.** `named_paths`
  (`footprint.rs:533`) calls `Repo::is_file` for nearly every word of the
  text, plain English included. `is_file` (`:275`) and `is_folder`
  (`:279`) walk the whole list of tracked files, over 4,200 paths, on each
  miss. xtask itself is built without optimisation.
- **A history is read and thrown away.** `read_repo` runs `git log -n 500
  --name-only`, and `doubt.rs:911` clears the result.
- **The tracked files are listed twice:** `crate_uses` (`doubt.rs:497`)
  runs its own `git ls-files`.

The slow lookup is shared: `tickets footprint`, `tickets conflicts`, and
the tests that predict many tickets use it too. One is
`doubt_answers_its_schema` (`ticket_commands/tests.rs:538`), which runs
the whole command on this repository in every full test run. Another is
`the_predictor_keeps_its_measured_recall_on_the_fixture`
(`conflict_report/tests.rs:409`), which 3990 measured as the slowest xtask
test, 56 s on Windows. How much of either the scan costs is not known.

## Nick input

None.

## Scope

**In:**
- **Measure first** (step 1). If the scan and the unneeded predictions
  are together under half of the time, stop, write the split in the notes
  and close the ticket with what is worth keeping.
- **A sorted `Repo`.** `Repo::new(tracked, crates, template, history)`
  sorts `tracked`, and the field becomes private with a `tracked()`
  reader, so no caller can leave it unsorted. `is_file` is a
  `binary_search`; `is_folder` is a `partition_point` on `<path>/`, then
  one `starts_with`. About 13 comparisons replace up to 4,200 for each
  miss: about 300 times fewer on that scan alone, not on the command.
- **The history only for who reads it.** `read_repo` no longer runs
  `git log`; a second function fills `history` for `tickets footprint`,
  `tickets conflicts` and `conflict-report`.
- **With ids given, `doubt` predicts only the tickets whose footprint can
  change the answer:**
  - the ids themselves, their open blockers, and the tickets they block
    directly (the *blocker may be false* kind);
  - every ticket that creates or uses a name that one of the ids creates
    or uses (the *uses what another creates* kind, whose line lists all
    the makers of a name).

  Every ticket's text is still read in full: `creates`, `names`, clauses
  and `blocked_by` need all of them. `git grep` is asked only for the
  names created by that same set.
- **`crate_uses` takes the tracked list** `read_repo` already has.
- **Behaviour:** the output is the same, byte for byte, with and without
  ids.

**Out (do not do):**
- Whether `tickets doubt` stays or becomes advisory (3914 judges it).
- The conflict report and the predictor (4253 deletes them).
- Routing the `git` calls through one runner (4213 does it).
- Reading one ticket's file without reading its whole folder (3546 does
  it).
- Building xtask with optimisation: it would slow every build of it.

**Estimated size:** about 350 lines (code 170, tests 180).

## Implementation steps

1. **Baseline.** On a quiet machine, with xtask built, time `cargo xtask
   tickets doubt` and `cargo xtask tickets doubt <a new ticket>`, the
   median of three each. Then time the phases inside `run` with a
   temporary `Instant`: `read_repo`, the parsing, the predictions,
   `existing`, `doubts`. Put the table in the notes.
2. `Repo::new` and the two lookups. Move every place that builds a `Repo`
   by hand onto it; one test in `footprint.rs` (about line 1286) adds
   paths after it is built.
3. Split the history out of `read_repo`. Keep its two warnings (a shallow
   clone, no history) with the callers that read it.
4. In `doubt::run`, read every ticket with an empty footprint first. Work
   out the set above, predict it, fill in `footprint` and `sees`, then
   call `doubts` and `retain` as today. With no ids, the set is every
   ticket.
5. Time it again, the same way.

## Acceptance criteria

- [ ] The notes have the baseline, its phases and the times after, each
      the median of three on one machine.
- [ ] `tickets doubt <NNNN>` takes at most a fifth of its baseline (from
      about 28 s, if the estimate holds, to under 6 s), and the command
      with no id at most half of its own. If a target is missed, the
      notes say which phase holds the rest.
- [ ] **What keeps it:** a test counts the predictions `run` makes for one
      id over a made-up backlog of 50 tickets, 3 of them related, and
      fails when it is more than those. The private `tracked` field keeps
      the list sorted.
- [ ] For at least five real open ids, one of them a maker of a name that
      another ticket creates too, the narrowed answer equals the full
      answer filtered by the id (a test over this repository, or a check
      by hand recorded in the notes when it would cost a full run in CI).
- [ ] `tickets footprint`, `tickets conflicts` and `tickets doubt` print
      the same output before and after on three ids each.
- [ ] The time of `doubt_answers_its_schema` in CI's xtask tests, before
      and after, is in the notes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`footprint.rs`): `is_file` and `is_folder` on an unsorted input
  list, on names that share a prefix (`crates/cli` beside
  `crates/cli-x/a.rs` and `crates/cli.md`), a trailing `/`, the first and
  the last path, and an empty list.
- Unit (`doubt/tests.rs`): the set for an id that creates a name, one that
  uses it, one that blocks another, and one related to nothing.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
