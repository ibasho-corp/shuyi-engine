---
id: "4024"
title: "title_ids never reads a bare year as a ticket"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4024 — title_ids never reads a bare year as a ticket

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (turn every bug we have ever fixed into a property test).

`tickets peers` places a session by the ticket ids in its title.
`title_ids` (`crates/xtask/src/tickets/peers.rs:463-495`) takes any word
whose dash- or slash-separated parts are all four digits. So the title
`Plans for 2026` gives `["2026"]`, and `tickets/done` holds 2025, 2026 and
2027, so the session reads as working a done ticket and is left out.

Only a bare year is left of this bug. 3767 fixed the rest, and
`title_ids_skip_identifiers_and_dates_but_read_ranges`
(`peers/tests.rs:489`) holds it: `RUSTSEC-2026-0649`, `CVE-2026-1234` and
`2026-12-05` give nothing. The rule can't be "no bare 20xx": the test
above it expects `["2001"]` from a bare `2001`, and open tickets have such
ids.

Amended 2026-12-22 (audit): dates and advisory ids were already skipped, so two property tests and a new dependency became one rule and its table rows.

## Nick input

None.

## Scope

**In:**
- The rule in `title_ids`: a word that is one of 2025, 2026 or 2027 alone
  is no id unless the title marks it: it stands in square brackets, or
  the title has the word `Ticket` or `Tickets` (any case). A range
  (`2025-2027`) stays ids. The three are a constant with a comment: they
  are done tickets, and the years people write.
- Rows in the existing table tests.
- **Either order with 3911:** if 3911 is done, the digits are checked with
  its `is_ticket_id`; if not, with today's `four_digits`, and 3911 keeps
  this rule in `title_ids`.

**Out (do not do):**
- Moving `title_ids` onto `pr_kind` (3911 decides what stays).
- Game ids (`game#NNNN`) and Shuyi Crew ids, which `title_ids` already
  leaves to their prefixes.

## Implementation steps

1. Add the rows to `peers/tests.rs` and see the first two fail:
   `Plans for 2026` and `December 2026 retro` give nothing; `[2026] x`,
   `Ticket 2026: x` and `Tickets 2025-2027` give their ids; a bare `2001`
   gives `2001`.
2. Add the rule to `title_ids`, and say it in its doc comment.

## Acceptance criteria

- [ ] `title_ids("Plans for 2026")` is empty, and a session of that title
      with no branch or PR of a ticket is said to have no ticket.
- [ ] The existing tests of `peers` keep their results, unchanged.
- [ ] Guard (AGENTS.md rule 14): the rows of step 1.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the rows of step 1; the verdict on a session titled
  `Plans for 2026`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
