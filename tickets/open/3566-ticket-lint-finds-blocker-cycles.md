---
id: "3566"
title: "The ticket lint fails a cycle in blocked_by, naming every ticket on it"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3566 — The ticket lint finds blocker cycles

## Context

`cargo xtask ticket-lint` (`crates/xtask/src/tickets.rs`) checks that
`blocked_by` ids exist (`check_blocked_by_exists`) and that a blocked
ticket's blockers aren't all done. It never checks for a cycle: two
tickets that wait on each other are never ready, and nothing says so.
2099 (done) walks through blockers keeping a seen set, so a cycle
doesn't loop, and reports nothing. A scheduler over the tickets
(the north star in `docs/ROADMAP.md`) needs a graph with no cycle; this
check is its first guard.

**From 2099 (done):** its walk (`check_blockers` in
`crates/xtask/src/tickets/release.rs`) keeps its seen set only as a
guard; nothing to change there, and this check reports the cycles.

## Nick input

None.

## Scope

**In:**
- `check_cycles(tickets) -> Vec<String>`: one error per cycle, naming the
  path (`2101 → 2102 → 2101`) and each file; a ticket that names itself;
  open and done tickets both (a done ticket in a cycle is still a wrong
  edge). `game#` ids are skipped.
- Called from `run` next to `check_blocked_by_exists`.

**Out (do not do):**
- The readiness walk and `tickets ready`: 2099 and 3514.
- Fixing a cycle found on `main`: if one exists, fix it in this PR and
  say so in the completion notes.

## Implementation steps

1. `check_cycles` in `crates/xtask/src/tickets.rs`: an iterative
   depth-first walk with three colours, ids sorted so the error text is
   stable.
2. Call it in `run`.
3. Run `cargo xtask ticket-lint` on `main`.

## Acceptance criteria

- [ ] Two tickets blocking each other fail, with both ids in one error.
- [ ] A three-ticket cycle fails once, not three times.
- [ ] A ticket naming itself fails.
- [ ] A `game#` id in a list does not count toward a cycle.
- [ ] `cargo xtask ticket-lint` passes on `main`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each acceptance case, on tickets parsed from strings as
  `tickets/size.rs`'s tests do; an acyclic diamond passes.

## Completion notes
