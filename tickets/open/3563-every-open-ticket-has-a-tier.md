---
id: "3563"
title: "Every open ticket has a tier: the ticket lint requires `tier: 0` to `3`, each open ticket gets one, and the roadmap counts the ready tickets by tier"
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

# 3563 — Every open ticket has a tier

## Context

On 2026-11-28 Nick set four tiers for the work (`docs/decisions.md`,
*the tiers*):

> "anything visions of shuyi affecting is tier 0, anything mvp affecting
> is tier 1, anything to get us up to parity with the other engines is
> tier 2."

and, for the rest: "north star tier 3, with near term in tier 2. 3D and
genre packs tier 2. Consoles tier 3".

`tickets/README.md`, *Tiers*, defines them. The PR that recorded the
decision gave a `tier:` line to the tickets it wrote and the 181 it
unparked, but not to the other open ones, and nothing checks the field:
`REQUIRED_KEYS` in `crates/xtask/src/tickets.rs` doesn't list it, so a
ticket without one, or with `tier: 5`, passes. Sessions pick the next
ticket by "the order in `docs/ROADMAP.md`" (`tickets/README.md`,
*Picking the next ticket*); a tier gives that order in data.

3559 asks Nick what sessions may start until the first release (MVP
first or only). Its answer decides how strictly a lower tier comes
first; this ticket only records and checks the tier.

The first release no longer waits for this ticket: Nick dropped the
process blockers and the cookbook from it on 2026-12-16
([`decisions.md`](../../docs/decisions.md), D-2026-12-16.4). It stays
open, `After MVP`.

## Nick input

None. The tiers are his (above); which tier a ticket is in follows from
them. A ticket this session can't place by the rules below goes in its
completion notes as a question, not a guess.

## Scope

**In:**
- **The field.** `tier` joins `REQUIRED_KEYS`, with `VALID_TIERS: &[&str]
  = &["0", "1", "2", "3"]` checked as the other enumerations are (a
  YAML integer or string). A done ticket needs none: the rule is for
  open tickets only, as the estimate rule is.
- **Every open ticket gets one**, by these rules, in order:
  1. tier 0 when its `blocked_by` holds a `game#` id, or its Context
     names a game ticket it serves (a request from the game, `write-
     ticket`'s *A request from the game*), or it changes what the game
     gets;
  2. tier 1 when its milestone is `MVP` or 2005's `blocked_by` names it;
  3. tier 3 for the north star's overhaul tickets (`docs/ROADMAP.md`,
     *North star*) and console ports (3014, 3016, 3017–3027, 3061, 3098,
     3020);
  4. tier 2 for the rest.
  A ticket that already has a tier keeps it.
- **The template** (`tickets/TEMPLATE.md`) gets `tier:` after
  `milestone:`, and the `write-ticket` skill's step 4 says to choose
  one from `tickets/README.md`, *Tiers*.
- **The ready list by tier.** **From 3514 (done):** `cargo xtask
  tickets ready` (`crates/xtask/src/tickets/ready.rs`) orders the ready
  tickets by `rank:`, then the first roadmap row, then id. Make the tier
  its first key, lowest first, in `ready`'s sort, and say so in its doc
  comment, in `cargo xtask`'s usage text, in `tickets/README.md`,
  *Picking the next ticket*, and in the `work-ticket` skill's §1, which
  gives the order.
- `tickets/README.md`, *Picking the next ticket*, says a lower tier comes
  first, within what 3559's answer allows.

**Out (do not do):**
- Changing any ticket's milestone: the tier sits beside it.
- Deciding 3559's question.

## Implementation steps

1. Add `tier` to `REQUIRED_KEYS` (only for `Folder::Open`) and the value
   check, with unit tests beside `detects_unknown_blocked_by`.
2. Write a one-off script (kept out of the repository) that applies the
   four rules to `tickets/open/*.md` and writes `tier: N` after the
   `milestone:` line; print the count per tier and the tickets placed by
   rule 1 for a read-through.
3. Update `tickets/TEMPLATE.md`, the `write-ticket` skill (then `pwsh
   -File scripts/sync-agent-skills.ps1`) and `tickets/README.md`.
4. Run `cargo xtask ticket-lint`.

## Acceptance criteria

- [ ] An open ticket without `tier`, or with `tier: 4`, fails
      `cargo xtask ticket-lint` naming the file; a done ticket without
      one passes.
- [ ] Every open ticket has a tier, and the completion notes give the
      count per tier.
- [ ] Every ticket in 2005's `blocked_by` that is open has tier 1 or 0.
- [ ] `tickets/TEMPLATE.md` and the `write-ticket` skill name the field.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: a missing tier, a tier out of range, a string `"2"` and an
  integer `2` both accepted, a done ticket without one.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
