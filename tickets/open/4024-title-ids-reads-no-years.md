---
id: "4024"
title: "title_ids never reads a year as a ticket: a generated-title property against the references put in, and agreement with pr_kind and the branch reader"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4024 — title_ids never reads a year as a ticket

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (turn every bug we have ever fixed into a property test).

`tickets peers` places a session by the ticket ids in its title.
`title_ids` (`crates/xtask/src/tickets/peers.rs:462-494`) accepts any
word whose dash- or slash-separated parts are all four digits. So the
title `Plans for 2026` gives `["2026"]`, and `tickets/done` holds
`2025-*.md` and `2026-*.md`, so the session reads as working a done
ticket. Dates (`2026-12-16`), CVE and RUSTSEC ids (`RUSTSEC-2026-0001`)
have the same shape. 3767 fixed how peers finds a session's branch, with
examples; nothing tests that a number in a title is not a ticket.

3911 keeps `title_ids` as it is (its line 100) and moves the PR-title
reading onto `pr::pr_kind` (`crates/xtask/src/tickets/pr.rs:97`). The
branch reader is `ticket_id_from_branch` (`crates/xtask/src/tickets.rs:1812`).

## Nick input

None.

## Scope

**In:**
- A property over generated titles in `crates/xtask/src/tickets/peers/tests.rs`.
- The fix in `title_ids`.
- A differential property against `pr_kind` and `ticket_id_from_branch`
  where their inputs overlap.
- `proptest` as an `xtask` dev-dependency, if it isn't there yet.
- **Either order with 3911:** if 3911 is done, the differential
  property compares `title_ids` with 3911's one title reader; if not,
  with today's `pr_kind`, and 3911 keeps this property green.

**Out (do not do):**
- Moving `title_ids` onto `pr_kind` (3911 decides what stays).
- Game ids (`game#NNNN`) and Shuyi Crew ids, which `title_ids` already
  leaves to their prefixes.

## Implementation steps

1. Generator: titles made of prose words, dates in several forms
   (`2026`, `2026-12-16`, `16/12/2026`, `December 2026`), identifiers
   (`RUSTSEC-2026-0001`, `CVE-2026-1234`, `t3754-x`), `game#NNNN`, PR
   numbers (`#998`) and 0..3 real ticket references (`3754`,
   `3754-3756`, `[3754]`) at random places.
2. Property: `title_ids(title)` equals the real references put in.
3. Fix `title_ids`: a four-digit word next to a month name, inside a
   longer identifier, or a year-shaped word (`19xx`, `20xx` with no
   ticket marker such as `[..]`, `Ticket`, `t`, or a range) is not an
   id. State the bare-year judgment in the PR body.
4. Differential property: for titles `pr_kind` reads as a ticket's work
   or a ticket-only PR, its ids are a subset of `title_ids`'; for a
   `t<NNNN>-` branch, `ticket_id_from_branch` agrees with `title_ids`
   of the same id written as a title.
5. Keep 3767's cases and `Plans for 2026` as fixed cases.

## Acceptance criteria

- [ ] `title_ids("Plans for 2026")` is empty, and `RUSTSEC-2026-0001`
      gives no id.
- [ ] Both properties hold over 1,024 cases, and the first fails on
      today's code (checked before the fix).
- [ ] 3767's cases keep their results.
- [ ] Guard (AGENTS.md rule 14): the proptests in `peers/tests.rs`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the title oracle (steps 1 and 2); the reader agreement
  (step 4).
- Unit: the fixed cases.

## Completion notes

*(Filled in by the session that completes the ticket.)*
