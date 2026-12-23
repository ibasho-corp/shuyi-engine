---
id: "4286"
title: "`tickets ready --limit 10` prints a short list that says what each ticket opens and whether it needs Nick, and a waiting ticket says when a parked one holds it"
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

# 4286 — `tickets ready --limit 10` prints a short list with what a pick needs

## Context

The `work-ticket` skill, §1, tells a session with no named ticket to run
`cargo xtask tickets ready` and take its first row
(`.claude/skills/work-ticket/SKILL.md:102-109`). The audit of 2026-12-22
found three gaps:

- **No limit.** `render` (`crates/xtask/src/tickets/ready.rs:214`) prints
  every ready row, and `tickets_ready` (`crates/xtask/src/main.rs:1027`)
  takes only `--all`, `--json` and the two repository paths. A script that
  rebuilt the listing from the front matter that day gave 518 rows and
  71,528 bytes; its first ten rows are 1,397 bytes. At 4 bytes a token (an
  estimate) that is about 18,000 tokens against 350. A harness that cuts
  long output hides part of the cost, and a conducted worker or a session
  given a ticket pays none of it.
- **Nick's part is not shown.** A `todo` ticket with `nick_input: decision`
  or `setup` and no blocker prints as plainly ready; 11 tickets were in
  that state (3340 and 3448 among them). The session learns it only after
  it opens the ticket. `tickets graph` already shows it
  (`graph.rs:135`, `Human`).
- **The graph is not shown.** 408 of the 518 ready tickets open no other
  ticket, while ten of them sit under 250 of the 375 waiting tickets that
  aren't parked. And a wait prints as `after 3104`, never that the chain
  ends in a parked ticket; 104 `todo` tickets were in that state.

This only informs. Nick picks the tickets (D-2026-11-28.49), so the order
stays `rank:`, roadmap row, id, and nothing is sorted by what it opens.

Shuyi Crew's `items` runs the plain command (`shuyi-crew.ron:9`) and reads
each line's first word, so the plain command's stdout must not change.

## Nick input

None.

## Scope

**In:**
- **`--limit <n>`** (1 or more) on `tickets ready`. It keeps the first
  `n` ready rows, in the text and in `--json`. When rows are left out, one
  line on stderr says how many: `508 more ready tickets: run without
  --limit`. It is refused with `--all`, and for `tickets graph`, which
  shares the argument reader.
- **What a row says with `--limit`:** after the title, in one pair of
  parentheses, whichever hold: `(opens 12; needs a decision)`. `needs a
  setup` and `needs a sign-off` use the same words as `tickets graph`.
- **`Ready` in the JSON** gains two optional fields, in every `--json`
  answer: `opens` (absent when 0) and `human` (absent when `none`), the
  latter the `Human` type of `graph.rs`.
- **`opens`** is the number of distinct open tickets reached from this one
  by following `blocked_by` backwards, never through or counting a parked
  ticket: a parked ticket isn't opened by its blockers.
- **`Waiting`** gains an optional `behind_parked`: the parked tickets its
  own `blocked_by` chain reaches, sorted. `--all`'s text shows it after the
  wait: `(after 3104, behind parked 3101, 3102)`.
- **The skill:** `work-ticket` §1 runs `cargo xtask tickets ready
  --limit 10`, and says that a row that needs a decision or a setup is
  Nick's to answer first.

**Out (do not do):**
- Sorting, ranking or hiding a ticket.
- The tier on each row (3563 does it).
- Promising the plain text form in `docs/ticket-commands.md` (3961 does
  it). This ticket leaves that form byte for byte as it is.
- New fields on `tickets graph`: its schema mirrors Shuyi Crew's.

**Estimated size:** about 300 lines (code 120, tests 140, docs 40).

## Implementation steps

1. `ready.rs`: build the reverse edges from `release::open_by_id` and
   `release::blockers`, leaving out edges of parked tickets. Walk them
   breadth first from each ready ticket with a `seen` set, so a diamond is
   counted once and a cycle ends. Keep the count on `Row`.
2. Walk `blocked_by` forwards from each waiting ticket the same way, and
   collect the parked ones on `Row`.
3. Make `Human::of` and `Human::word` `pub(super)`. `Row` already carries
   `fields`, so `nick_input` is at hand.
4. `render`, `report` and `run` take `limit: Option<usize>`. The suffix is
   written only when a limit is given.
5. `main.rs` `tickets_ready`: read `--limit`, refuse 0, `--all` with it,
   and `graph` with it. Update `crates/xtask/src/usage.txt`.
6. Run `cargo xtask ticket-commands --write`, then `--check`: a new field
   that isn't always written breaks nothing, so `ready` stays at v1.
7. `docs/ticket-commands.md`: the arguments column and the `ready` bullet.
   The skill, then `pwsh -File scripts/sync-agent-skills.ps1`.

## Acceptance criteria

- [ ] `cargo xtask tickets ready` prints the same bytes on stdout before
      and after the change on one commit (say how it was compared in the
      notes).
- [ ] `--limit 2` over four ready tickets prints two rows on stdout and
      `2 more ready tickets` on stderr; `--limit 9` prints four and no
      such line.
- [ ] `--limit 0`, `--limit 2 --all` and `tickets graph --limit 2` are
      usage errors.
- [ ] A ready ticket whose two dependents share a dependent `opens` 3, and
      one whose only dependent is parked has no `opens`.
- [ ] A `decision` ticket shows `needs a decision` with `--limit` and
      `"human": "decision"` in the JSON.
- [ ] A ticket two steps behind a parked one names it in `behind_parked`
      and in `--all`'s text.
- [ ] `cargo xtask ticket-commands --check` passes with `ready` at v1.
- [ ] The bytes of `tickets ready` and of `--limit 10` are in the notes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`ready.rs`): the limit in text and JSON, the stderr line, a
  diamond, a cycle, a parked dependent, a chain behind a parked ticket,
  each `nick_input` word, and plain text unchanged by a `decision` ticket.
- Unit (`main.rs` or `tests/cli.rs`, where the other arguments are
  tested): the three usage errors.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
