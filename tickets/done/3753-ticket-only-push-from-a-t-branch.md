---
id: "3753"
title: "A ticket-only commit on a `t<NNNN>-` branch passes the pre-push hook: a local run with no title reads it as ticket-only while its ticket is open and its diff stays in the tickets' paths"
type: bug
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-03
---

# 3753 — A ticket-only commit on a `t<NNNN>-` branch passes the pre-push hook

## Context

`tickets/README.md` (*Pull requests*) and the `write-ticket` skill (*A
ticket-only PR*) say a PR that only writes or edits tickets, titled
`Ticket NNNN: …`, may be on any branch, `t<NNNN>-<slug>` included. CI
agrees: it passes `--pr-title`, and `pr::pr_kind` reads the title first.

The pre-push hook doesn't. It runs `cargo xtask gates --fast`, whose
`ticket-lint` gate runs `cargo xtask ticket-lint {pr-branch}`: on a
`t<NNNN>-` branch that is `--pr-branch t<NNNN>-…` and no title
(`gates::pr_branch_words`). With no title, `pr_kind` reads a `t<NNNN>-`
branch as ticket NNNN's work, and `check_pr` fails while NNNN is in
`open/`: "the PR is for ticket `NNNN`, which is not in tickets/done/". So
such a branch can't be pushed without skipping the hook, which `AGENTS.md`
forbids.

Seen on 2026-12-03 writing ticket 3752 (PR #813): the branch was
`t3752-landed-reaches-waiters`, and the push was refused until the branch
was renamed `tickets-3752-…`. The rename cost more than the branch:
`cargo xtask next-id` ties a reservation to its branch
(`refs/shuyi/ids/ticket/NNNN` names `<owner>/<repo>:<branch>`), so it had
to be deleted by hand (`git push origin :refs/shuyi/ids/ticket/NNNN`) and
reserved again.

The gap dates from 2051 (#323), which wrote both the docs' "any branch"
and the local fallback that reads the branch alone. No ticket fixed it
before; this is its first fix.

## Nick input

None.

## Scope

**In:**
- A local run with no title (`Pr { title: None, .. }`) on a `t<NNNN>-`
  branch reads as ticket-only (`PrKind::TicketsOnly([NNNN])`) when NNNN
  is in `tickets/open/` and every file the diff changes is in the
  ticket-only paths (`tickets/`, `docs/ROADMAP.md`, `docs/decisions.md`).
  Otherwise it stays NNNN's work, which fails until NNNN is in `done/`, as
  before.
- The class: every local reading of a `t<NNNN>-` branch with no title
  that reaches `check_pr`, which is `tickets::run` alone (`api`,
  `pr-size` and `docs-rules` don't fail on an open ticket's work; the
  hook runs none of them).
- The docs say a local run reads such a branch so.

**Out (do not do):**
- `next-id reserve` moving a reservation from this clone's renamed
  branch: once a ticket-only commit pushes from a `t<NNNN>-` branch,
  nothing asks for the rename. No ticket: the branch-tied reservation
  is ticket 3564's design and works as meant.
- Asking `gh pr view` for the title: the hook's first push has no PR
  yet, and the gates run offline.
- Changing how CI reads a PR: CI always passes the title.

## Implementation steps

1. `crates/xtask/src/tickets/pr.rs`: add `untitled_kind(id, tickets,
   changed) -> PrKind`, the kind of a branch's ticket NNNN with no title:
   `TicketsOnly([id])` when NNNN is open and each changed file starts
   with one of `TICKET_ONLY_PATHS`, else `Work(id)`.
2. `crates/xtask/src/tickets.rs` (`run`): when the PR has no title and
   `pr.kind()` gives `Work(id)` with `id` open, read the changed files
   and take `untitled_kind`'s answer before `check_pr`.
3. Make the module comment in `pr.rs`, `tickets/README.md` (*Pull
   requests*) and the `write-ticket` skill (*A ticket-only PR*) say how a
   local run reads a `t<NNNN>-` branch. Run
   `pwsh -File scripts/sync-agent-skills.ps1 -Check` after the skill.

## Acceptance criteria

- [x] A ticket-only commit on a `t<NNNN>-` branch, NNNN open, passes
      `cargo xtask gates --fast` (this PR's own push is the case).
- [x] With no title, a `t<NNNN>-` branch whose diff changes code, or whose
      ticket is in `done/`, is still read as NNNN's work, and fails while
      NNNN isn't in `done/`.
- [x] A test in `pr.rs`'s tests covers the local, no-title case both ways.
- [x] `tickets/README.md`, the `write-ticket` skill and `pr.rs`'s module
      comment agree.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`pr.rs`): `untitled_kind` gives `TicketsOnly` for an open ticket
  and a diff in `tickets/`, `docs/ROADMAP.md` and `docs/decisions.md`;
  `Work` for a diff that changes code, and for a done ticket; and
  `check_pr` on the `Work` it gives still fails for the open ticket.

## Completion notes

`tickets::pr::lint_kind` reads the PR's kind for the ticket lint: as
`Pr::kind`, but a run with no title on a `t<NNNN>-` branch, NNNN open,
whose diff changes only `tickets/`, `docs/ROADMAP.md` and
`docs/decisions.md` is `TicketsOnly([NNNN])`. `tickets::run` calls it,
and asks git for the diff only in that case. ADR-0194 records it and
amends ADR-0092 §2; `tickets/README.md`, the `write-ticket` skill and
`pr.rs`'s module comment say it.

Deviation: step 1's `untitled_kind(id, tickets, changed)` became
`lint_kind(pr, tickets, changed)`, which takes the whole decision (title,
branch, folder, diff), so the tests cover the wiring as well as the rule.

From review: the ticket-only and post paths that name a file
(`docs/ROADMAP.md`, `docs/decisions.md`, `THIRD_PARTY_ASSETS.md`) were
matched as prefixes, so `docs/ROADMAP.md.bak` passed too. `pr::in_paths`
now matches a folder as a prefix and a file exactly, for every reader
(`a_file_named_like_an_allowed_one_is_not_it`). And `changed_files` read
a rename as its new path only, so code moved into `tickets/` looked
ticket-only, trimmed a name's spaces, and got a name with a letter outside
ASCII quoted: it now passes `--no-renames` and `-z` and keeps each name
whole (`changed_files_names_both_sides_of_a_rename`,
on a git repository of its own).

From CI: `main` failed `cargo xtask sound-parity give-up` at 86792bd4.
#808 and #809 each brought ticket 3351's two replacements of
`docs/targets/desktop.md` to `tools/sound-parity/footprint.ron`, so the
second pair found nothing. This PR deletes that pair; the first keeps the
same lines. No ticket: a merge race, which no check can stop before the
merge (decision of 2026-11-28), and 3597's check finds it on the next PR.
With that fixed, CI's `sound-give-up` job reached `tickets doubt`'s
`crate_uses` (3570), which read every manifest `git ls-files` lists and
failed on `crates/sound-out`, which the job deletes from the working tree
only. It now skips a manifest the working tree lacks
(`a_crate_deleted_from_the_working_tree_is_no_crate`).

Kept as it is, from review: the lint reads the checkout, not the commit
being pushed. Every gate of `gates --fast` and the rest of the ticket lint
(which folder a ticket is in) read the checkout, and CI reads the PR's
title, so a work PR still fails there until its ticket is in `done/`.

Checked by hand with the built binary on this branch's first commit (the
ticket alone, in `open/`): `cargo xtask ticket-lint --pr-branch
t3753-ticket-only-t-branch` passed; with `crates/xtask/src/main.rs`
changed too it failed "not in tickets/done/".

Guard: `a_local_ticket_branch_writing_only_its_open_ticket_is_ticket_only` and `a_local_ticket_branch_changing_code_is_still_its_tickets_work` in `crates/xtask/src/tickets/pr.rs` read the hook's no-title run through `lint_kind`, the one reader that reaches `check_pr`
Book: none, xtask only; no public API changed
Skills: none, no schema, template, format or problem code changed
Follow-ups: none
