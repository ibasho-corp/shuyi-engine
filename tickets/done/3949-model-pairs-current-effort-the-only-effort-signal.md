---
id: "3949"
title: The tickets' model pairs name current models, and effort is said to be the only effort signal
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-14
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

## Scope

**In:**
- The table and the template's default as Nick decided, the OpenAI
  halves each tier's newest model on OpenAI's models page
  (`gpt-6-luna`, `gpt-6.1-terra`, `gpt-6.2-sol`, `gpt-6.3-astra`); open and parked tickets' `model` lines rewritten by a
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

1. Edit the README, the template and the lint's pairs
   (`crates/xtask/src/tickets*`); replace the open and parked tickets'
   lines.
2. The ticket lint.

## Acceptance criteria

- [x] The table, the template and the lint agree, as Nick decided, and
      no open or parked ticket names an old pair.
- [x] The renaming leftovers are gone, and the effort sentence is there.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the lint accepts the new pairs everywhere and the old ones only
  in `done/`.

## Completion notes

- The pairs are now `haiku-5.5 / gpt-6-luna`, `sonnet-5.5 / gpt-6.1-terra`,
  `opus-5.5 / gpt-6.2-sol` and `fable-5.2 / gpt-6.3-astra`, in
  `tickets/README.md`'s table, `tickets/TEMPLATE.md` and the lint's
  `VALID_MODELS`. The old four are `RETIRED_MODELS`, which the lint accepts
  in `done/` only (`retired_pairs_pass_in_done_only`).
- The OpenAI halves (the ticket's Q1, settled by lookup on 2026-12-14):
  OpenAI's models page (developers.openai.com/api/docs/models) lists
  `gpt-6.3-astra`, `gpt-6.2-sol`, `gpt-6.1-terra` and `gpt-6-luna` as each
  tier's newest. Luna and Terra have no newer generation yet, so those
  halves keep their names.
- 737 open and parked tickets' `model` lines were rewritten by a replace
  of the whole line. Ticket 2060's body still quotes `sonnet-5 /
  gpt-6.1-terra`: it describes what past tickets named, so it was left.
- The game ticket 1008 sentence and the renaming paragraph are gone.
  `tickets/README.md` says it is the one home of the pairing rule and
  carries the effort sentence. `AGENTS.md` already points there: 3945
  (#954) landed first, and its paragraph was kept at the merge, so this PR
  leaves `AGENTS.md` unchanged. `write-ticket` already sends the reader to
  `tickets/README.md` for the pair and effort, and keeps that line: a
  longer one put it over its cap in `tools/context-budget.ron` (3513).
- Book: none, no public API, no schema or template a game uses
  (`tickets/TEMPLATE.md` is the repository's ticket template).
- Skills: none, the skill pack in `skills/` names no model pair.
- Guides: none, no direction, module or move.
- 3945 and 3947 move to `done/` in their own PRs (#954 and 3947's), so
  only their `model:` lines changed here; each settles its line naming
  3949 at its merge, as agreed with those sessions.
- Coordinated: 3945 (#954 rewrites AGENTS.md's section; on a conflict
  its paragraph is kept, with its pointer to *Model and effort
  guidance*), 3947 (its Context line is left as it is), 3796 (#951's new
  3799 takes the new pair at whichever merge comes second).
- Follow-ups: none
