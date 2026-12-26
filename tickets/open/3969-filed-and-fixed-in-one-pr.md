---
id: "3969"
title: "A ticket its own session works next is filed in the PR that works it, and a failure the notes leave unexplained becomes a ticket"
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3969 — Filed and fixed in one PR; an unexplained failure gets a ticket

## Context

From the retro of PRs #838–#941 (2026-12-05 to 2026-12-14).

**A ticket filed alone, then worked at once.** Three times in the window
a ticket-only PR filed one ticket, and its `[NNNN]` PR opened within the
hour after it merged:

| Ticket | Ticket-only PR (merged) | Work PR (opened) |
| --- | --- | --- |
| 3952 (`bug`) | #921, 2026-12-13 21:23 | #930, 22:06 |
| 3369 (`bug`) | #895, 2026-12-13 02:32 | #897, 03:06 |
| 3770 (`infra`) | #893, 2026-12-13 01:01 | #896, 01:53 |

(UTC, `gh api repos/ibasho-corp/shuyi-engine/pulls/N`.) Each pair is two
reviews, two CI runs and a merge to wait for in between; 3952's ticket
alone is 379 lines, and #930 added 456. `work-ticket` §3
already says "a ticket-only PR followed by a fix PR doubles the review
and the CI for the same few lines (#305 and #313)", but only of *a bug
the game's pin move finds*. `write-ticket`'s *A ticket-only PR* says
when to use one and not when to skip it. A batch is different: #863
filed 3918–3922 together, and other sessions worked two of them; that is
what ticket-only PRs are for.

The rule *a ticket comes before its code* (`write-ticket`, *Check the
claims against the code*; `work-ticket` §3) still holds inside one PR:
the ticket's first commit comes before the code's. Nothing in the lint
asks for the ticket on the base: `lint_kind` (`tickets/pr.rs`) reads the
head's folders, and the reservation check needs only the number
`next-id` reserved for the branch (ticket 3564).

**A failure the notes left unexplained.** 2041's notes (#296,
2026-11-06) saw "a half-removed `target/api-base`" after a failed
`cargo xtask api`, and ended "The cause wasn't found … If it comes back,
it is worth a ticket." 2061 (#409, 2026-11-13) was filed from that line,
found a different cause (a path past 260 characters), and its notes say
"A half-removed `target/api-base` (2041's notes) did not happen in four
runs here", with no ticket and no `tools/flaky.ron` entry. 3939 (#882,
2026-12-11) found the cause five weeks later: another worktree's cleanup
removing this one's tree. The lint's prose follow-up warning
(`check_prose_follow_ups` and `FOLLOW_UP_PHRASES` in
`crates/xtask/src/tickets.rs`, ticket 2059, merged 2026-11-11) knows
"worth a ticket" but came after 2041, and no phrase of it matches "did
not happen in four runs". `work-ticket` §3 says "A flake is not closed
unreproduced: one that can't be made to fail is a `tools/flaky.ron`
entry, not a done ticket"; nothing checks that the notes keep it.

## Nick input

None.

## Scope

**In:**
- **The skills.** `work-ticket` §3's bullet *A bug the game's pin move
  finds* becomes: a ticket this session files and works next, whatever
  found it, is one PR, the ticket's commit first and the work after; a
  ticket-only PR is for tickets other sessions or later work will take.
  `write-ticket`'s *A ticket-only PR* says the same in one line, pointing
  to §3. Both keep the #305/#313 reason and add 3952's pair.
- **A lint warning for the split.** On a `[NNNN]` PR, when the commit on
  the base that added `tickets/open/NNNN-*.md` is a ticket-only PR's
  (its subject, with the squash's trailing ` (#N)` cut, parses as a
  `Ticket …` or `Tickets …` title: make `title_kind` in `tickets/pr.rs`
  `pub(super)`), added no other file under `tickets/open/`, and is less than 24 hours
  older than the PR's head commit (committer times): warn "NNNN was filed
  alone by `<subject>` <hours> h before this work: a ticket its own
  session works next is filed in the PR that works it (work-ticket §3)".
  A warning, not an error: a ticket filed by one session and taken by
  another the same day is right, and git can't tell them apart.
- **A lint warning for an unexplained failure.** A second phrase list
  beside `FOLLOW_UP_PHRASES`, `UNEXPLAINED_PHRASES`: "if it comes
  back", "cause wasn't found", "cause was not found", "not reproduced",
  "couldn't reproduce", "could not reproduce", "did not happen", "didn't
  happen", "unexplained" (a typographic `’` read as `'`). A unit of the
  completion notes with one of them warns, unless it names an open
  ticket of this repository or a `game#`/`crew#` id (a done ticket's id
  doesn't count: it is the one the line looks back to, as 2061's "(2041's
  notes)"), names `flaky.ron` (in
  backticks or not; `notes_units` drops inline code, so read the
  unit's raw text for it), or starts `No ticket: <why>`. Its message:
  "an unexplained failure: write a ticket and name it, add a
  `tools/flaky.ron` entry, or start the line `No ticket: <why>`
  (work-ticket §3, AGENTS.md rule 2)".
- Run both over `tickets/done/` once and list in the completion notes
  how many done tickets each would warn on (the lint itself still reads
  only the PR's done ticket, as today).

**Out (do not do):**
- Errors instead of warnings, or any check on a ticket-only PR itself
  (it can't know whether its session will work the ticket next).
- Rewriting any done ticket's notes.
- The `Guard:` line of a regression fix: 3912.

**Estimated size:** about 600 lines (code 150, tests 350, docs 100).

## Implementation steps

1. `crates/xtask/src/tickets.rs`: `UNEXPLAINED_PHRASES` and its warning
   in `check_prose_follow_ups` (or a sibling function called from
   `check_prs_done_ticket`), with the `flaky.ron` exception read from
   the unit before inline code is dropped.
2. The split warning, called from `run` beside `check_prs_done_ticket`
   (it needs `repo_root` and `base`; CI's `tickets` job checks out with
   `fetch-depth: 0`), into `report.warnings` with the ticket's path:
   `git log <base> --no-renames --diff-filter=A
   --format=%H%x09%ct%x09%s -- tickets/open/<id>-*`, the oldest
   commit; `git show --name-only --diff-filter=A --format= <sha> --
   tickets/open/` for its other tickets; `git log -1 --format=%ct HEAD`
   for the head. Any git error: no warning.
3. The skills (`work-ticket` §3, `write-ticket` *A ticket-only PR*) and
   one sentence per warning in `tickets/README.md` (*Pull requests*),
   then `pwsh -File scripts/sync-agent-skills.ps1` and `-Check`.
4. The count over `tickets/done/` (the Scope's last bullet).

## Acceptance criteria

- [ ] In a test repository, a `[3952]` PR whose ticket a lone
      `Ticket 3952: …` commit added 9 hours before its head warns; the
      same added 30 hours before, or by a `Tickets 3918-3922: …` commit
      that added five tickets, doesn't.
- [ ] 2041's line ("The cause wasn't found … If it comes back, it is
      worth a ticket.") and 2061's ("did not happen in four runs here")
      each warn as a done ticket's notes; the same lines naming a ticket
      id, naming `tools/flaky.ron`, or starting `No ticket:` don't.
- [ ] `work-ticket` §3 and `write-ticket` say a ticket its own session
      works next goes in the PR that works it, and
      `scripts/sync-agent-skills.ps1 -Check` passes.
- [ ] The completion notes give how many done tickets each warning would
      have flagged.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each new phrase warns; each exception passes; a phrase inside
  inline code doesn't warn (as today's list).
- Integration (a temporary git repository, as `tickets.rs`'s other git
  tests do, with `GIT_COMMITTER_DATE` set per commit): the split
  warning's three cases above.
- Unit: 2061's line, which names done ticket 2041, still warns.

## Completion notes
