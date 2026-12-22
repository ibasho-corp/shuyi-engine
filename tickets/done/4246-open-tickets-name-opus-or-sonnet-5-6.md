---
id: "4246"
title: Open tickets name Opus 5.6 or Sonnet 5.6, and the lint accepts only those pairs
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-21
---

# 4246 — Open tickets name Opus 5.6 or Sonnet 5.6

## Context

Nick, 2026-12-21 ([`decisions.md`](../../docs/decisions.md),
`D-2026-12-21.1`): "every suggested model on open tickets old and new
should read Opus 5.6 or Sonnet 5.6 from now on, no 5.5 anymore". The last
move of the pairs was 3949. Counted before the change: 508 open tickets
named `opus-5.5`, 423 `sonnet-5.5`, 15 `haiku-5.5` and 5 `fable-5.2`.

## Nick input

None. He asked for it.

## Scope

**In:**
- The `model` line of every open and parked ticket, the table and the
  example in `tickets/README.md`, `tickets/TEMPLATE.md`, the lint's lists
  and its tests, and the example in the ticket graph's schema.

**Out (do not do):**
- Done tickets, which keep the pair they were worked on.
- The agent eval's pinned model (`evals/budget.ron`): a round compares
  runs of one model, so it moves on its own.

## Implementation steps

1. Change the lint's lists, its tests, the README, the template and the
   schema's example.
2. Rewrite the open tickets' `model` lines with a script.

## Acceptance criteria

- [x] The table, the template and the lint agree, and no open or parked
      ticket names another pair.
- [x] A done ticket with an older pair still passes the lint.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the lint accepts the two pairs everywhere and the older ones only
  in `done/`.

## Completion notes

- `VALID_MODELS` holds `sonnet-5.6 / gpt-6.1-terra` and
  `opus-5.6 / gpt-6.2-sol`. The four pairs of 3949 joined
  `RETIRED_MODELS`, which the lint accepts in `done/` only
  (`retired_pairs_pass_in_done_only`).
- 951 open tickets' `model` lines were rewritten. Nick's words name two
  families for every ticket, so the 15 Haiku tickets (small mechanical
  work) went to Sonnet and the 5 Fable tickets (delve's story and look,
  the placeholder art, the logo, the skill's look vocabulary) went to
  Opus. The README's table gives both kinds of work to those rows.
- The OpenAI halves are unchanged: Nick named none.
- The same pull request files the tickets of the audit and retro of
  2026-12-21 (PRs #949 to #1109).
- Book: none, no public API, schema or template a game uses changed.
- Skills: none, the skill pack in `skills/` names no model pair.
- Guides: none, no direction, module or move.
- Follow-ups: none.
