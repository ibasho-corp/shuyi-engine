# ADR-0194: A local run with no title reads a `t<NNNN>-` branch by its diff too

- **Status:** Accepted
- **Amends:** ADR-0092 §2 (a local run with no title reads a `t<NNNN>-`
  branch as ticket-only while its ticket is open and its diff writes only
  under `tickets/`, `docs/ROADMAP.md` or `docs/decisions.md`)
- **Date:** 2026-12-03
- **Related tickets:** 3753 (this), 2051 (ADR-0092), 3564 (reservations tied to a branch)
- **Governs:** `crates/xtask/src/tickets/pr.rs`

## Context

ADR-0092 §2 says a run with no title reads the branch alone. The
pre-push hook is such a run: `cargo xtask gates --fast` passes the
ticket lint `--pr-branch t<NNNN>-…` and no title. So a `t<NNNN>-`
branch is always ticket NNNN's work there, and a commit that only writes
NNNN (still in `open/`) fails "not in tickets/done/". Yet
`tickets/README.md` and the `write-ticket` skill let a ticket-only PR
(`Ticket NNNN: …`) live on any branch, `t<NNNN>-` included, and CI, which
passes the title, agrees.

The way round it cost more than a rename: a number `next-id` reserved is
tied to its branch (ticket 3564), so moving it meant deleting the ref by
hand and reserving again. Seen with ticket 3752 (PR #813).

## Decision

`tickets::pr::lint_kind` reads the PR's kind for the ticket lint. It is
`Pr::kind`, except for a run with no title whose branch names ticket
NNNN: while NNNN is in `tickets/open/` and every file the diff against
the base changes is under `tickets/`, `docs/ROADMAP.md` or
`docs/decisions.md`, it is `TicketsOnly([NNNN])`; otherwise
`Work(NNNN)`, as before. A run with a title is untouched, and so is
every other reader of `Pr::kind` (`api`, `pr-size`, `docs-rules`), none
of which fails an open ticket's work.

## Consequences

- A ticket-only commit pushes from a `t<NNNN>-` branch, so no rename and
  no moved reservation.
- A ticket's work branch whose first commits only edit its own ticket (a
  `## Progress` section, say) passes the hook as ticket-only. CI still
  reads the title, and a `[NNNN] …` PR still fails until NNNN is in
  `done/`.
- The lint reads the diff before deciding the kind in that one case: one
  more `git diff` on a local run.

## Alternatives considered

- **Ask `gh pr view` for the title.** The first push has no PR yet, and
  the fast gates run without the network.
- **Let `next-id reserve` move a reservation from this clone's renamed
  branch.** It eases the rename but keeps it: the docs promise no rename
  is needed.
- **Make the hook pass no branch on a `t<NNNN>-` branch.** A work PR
  would then never fail locally for a ticket left in `open/`.
