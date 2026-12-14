---
id: "3949"
title: The tickets' model pairs name current models, and effort is said to be the only effort signal
type: infra
milestone: After MVP
tier: 2
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3949 — Model pairs current, effort the only effort signal

## Context

The harness audit of 2026-12-13 (see 3945's Context), with the
`prompt-audit` guide's *stale facts* group. `tickets/README.md`'s
*Model and effort guidance* routes tickets to `haiku-4.5 / gpt-6-luna`,
`sonnet-5 / gpt-6.1-terra`, `opus-5.5 / gpt-6.1-sol` and
`fable-5.1 / gpt-6-astra`; `tickets/TEMPLATE.md` defaults to
`sonnet-5`. The current Claude models are Opus 5.5, Sonnet 5.5,
Haiku 5.5 and Fable 5.2. About 300 open tickets name `sonnet-5` and 2
name `haiku-4.5`.

The section also carries what is left of a one-time renaming: "In
particular, game ticket 1008 recommends …" and a paragraph on which
tickets the mapping applies to. The pairing rule is stated in
`AGENTS.md` (lines 19–21), `tickets/README.md` and `write-ticket`.

The post recommends the effort setting as the one effort signal, and
the audit found no boosters in the repository. Nothing says so, so
nothing keeps it so.

## Nick input

None. Nick decided the pairs on 2026-12-13 (`docs/decisions.md`,
*the tickets' model pairs move to the current models*): the Claude
halves become `haiku-5.5`, `sonnet-5.5`, `opus-5.5` and `fable-5.2`, the
OpenAI halves their current equivalents ("I think they're on 6.2 and
6.3"), and open and parked tickets' lines are rewritten.

## Open questions

- Q1 [fact] Which current OpenAI model is each pair's OpenAI half (the 6.2 and 6.3 generations, per Nick)? | default: each half's same tier in the newest generation OpenAI lists | open

## Scope

**In:**
- The table and the template's default as Nick decided, with Q1's
  OpenAI names; open and parked tickets' `model` lines rewritten by a
  mechanical replace (done tickets keep theirs); the ticket lint's
  list of accepted pairs (the old pairs accepted in `done/` only).
- Delete the game ticket 1008 sentence and the renaming paragraph.
- `tickets/README.md` is the one home of the pairing rule; `AGENTS.md`
  and `write-ticket` point to it. **Either order with 3945:** if 3945 is
  done, `AGENTS.md` already points there; if not, replace its lines
  19–21 with one line pointing to `tickets/README.md`'s *Model and
  effort guidance* (3945 then keeps that pointer).
- One sentence: `effort` is the session's effort setting, chosen by
  whoever starts the session; skills and tickets add no "be careful"
  wording on top of it.

**Out (do not do):**
- Changing a ticket's effort, scope or status.

## Implementation steps

1. Settle Q1 from OpenAI's current model list; cite it in the notes.
2. Edit the README, the template and the lint's pairs
   (`crates/xtask/src/tickets*`); replace the open and parked tickets'
   lines.
3. The ticket lint.

## Acceptance criteria

- [ ] The table, the template and the lint agree, as Nick decided, and
      no open or parked ticket names an old pair.
- [ ] The renaming leftovers are gone, and the effort sentence is there.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the lint accepts the new pairs everywhere and the old ones only
  in `done/`.

## Completion notes
