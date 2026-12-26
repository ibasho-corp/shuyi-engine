---
id: "3563"
title: "Every open ticket has a tier, what the game waits for is tier 0, and `tickets ready` shows each row's tier"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: decision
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
ticket without one, or with `tier: 5`, passes.

This ticket first planned to sort the ready list by tier. Nick ruled on the
same day that no skill, lint or ticket ranks one track above another
(D-2026-11-28.49), so the plan is now to show the tier and sort nothing, and
the question below asks them.

The audit of 2026-12-21 found what the missing tiers hide. 41 open engine
tickets are in the `blocked_by` of the game's open tickets, and 38 of them
had no tier. That audit gave those `tier: 0` by hand; 396 of 963 open
tickets had none. `docs/ROADMAP.md`'s phase 2 table also still lists, under
"Before the first release", tickets that D-2026-12-16.4 took off it, so
`tickets ready` prints them near the top.

The first release no longer waits for this ticket: Nick dropped the
process blockers and the cookbook from it on 2026-12-16
([`decisions.md`](../../docs/decisions.md), D-2026-12-16.4). It stays
open, `After MVP`.

## Nick input

**Decision**, two questions, asked in one message:

> 1. Should the list of ready tickets show each ticket's tier, or also be
>    sorted by it? You said in November that nothing ranks one track of
>    work above another.
>    - **Show it only (recommended).** You keep picking.
>    - **Sort by it.** What the games wait for comes first.
>
> 2. Tier 0 is for what Visions of Shuyi needs. Does what Wurmvor Idle waits
>    for count as tier 0 too?
>    - **Yes (recommended).** Both are real games waiting on the engine.
>    - **No.** Only Visions of Shuyi. What Wurmvor Idle waits for is tier 2.

The rest of this ticket waits for neither answer. Until they are in, the
list only shows the tier, and tier 0 is Visions of Shuyi alone.

Which tier any other ticket is in follows from the tiers above. A ticket
this session can't place by the rules below goes in its completion notes as
a question, not a guess.

## Scope

**In:**
- **The field.** `tier` joins `REQUIRED_KEYS`, with `VALID_TIERS: &[&str]
  = &["0", "1", "2", "3"]` checked as the other enumerations are (a
  YAML integer or string). A done ticket needs none: the rule is for
  open tickets only, as the estimate rule is.
- **Every open ticket gets one**, by these rules, in order:
  1. tier 0 when an open ticket of the game names it in `blocked_by`, or
     the game's code marks it as friction (`engine-friction: engine#NNNN`),
     even when it has another tier; or when its `blocked_by` holds a
     `game#` id, or its Context
     names a game ticket it serves (a request from the game, `write-
     ticket`'s *A request from the game*), or it changes what the game
     gets;
  2. tier 1 when its milestone is `MVP` or 2005's `blocked_by` names it;
  3. tier 3 for the north star's overhaul tickets (`docs/ROADMAP.md`,
     *North star*) and console ports (3014, 3016, 3017–3027, 3061, 3098,
     3020);
  4. tier 2 for the rest.
  A ticket that already has a tier keeps it, but for the first rule's.
- **Kept right:** with `--game-repo <path>`, the ticket lint warns of an
  open ticket that the game's open tickets wait for and that isn't tier 0.
- **The roadmap:** the rows of the tickets D-2026-12-16.4 dropped leave the
  phase 2 table for the one after the release, without the words "Before
  the first release".
- **The template** (`tickets/TEMPLATE.md`) gets `tier:` after
  `milestone:`, and the `write-ticket` skill's step 4 says to choose
  one from `tickets/README.md`, *Tiers*.
- **The ready list shows the tier** on each row, in the text and as an
  optional field of its JSON. Its order stays: `rank:`, then the first
  roadmap row, then id (`crates/xtask/src/tickets/ready.rs`, 3514).
- `tickets/README.md`, *Tiers*, says the tier is a label and orders
  nothing, in place of "A lower tier comes first" (unless Nick picks
  sorting).

**Out (do not do):**
- Changing any ticket's milestone: the tier sits beside it.
- Sorting by tier, unless Nick picks it. A new *Now* section of the
  roadmap, which would be another order.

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
- [ ] Every open ticket that the game's open tickets name in `blocked_by`
      has tier 0, and the lint warns of one that doesn't.
- [ ] `tickets ready` shows each row's tier, in the same order as before.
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
