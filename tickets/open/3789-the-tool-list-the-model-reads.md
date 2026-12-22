---
id: "3789"
title: The MCP tool list's budget counts what a model reads, and rare options leave the tools' descriptions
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

# 3789 — The tool list the model reads

## Context

The harness audit of 2026-12-13 (see 3945's Context). Every client that
lists the `shuyi` server's tools puts their names, descriptions and
input schemas in the model's context on every request.

- `TOOLS_LIST_BUDGET` (`crates/cli/src/mcp.rs`, 155,648 bytes) is a
  ratchet over the whole listing, compacted output schemas included,
  about half of it. Whether Claude Code and Codex pass `outputSchema` to
  the model is not recorded. The input schemas, which the model does
  read, aren't tracked on their own, and the script's definition (3–4
  KB) is repeated in `run`, `clip`, `compare`, `step` and `attach`.
- `EXPORT`'s description carries the closed-build workflow
  (`recipient`, `signing_key`, the ledger, "A mark is circumstantial
  evidence, never proof"), which is rare and already described on its
  input fields. The common case, a package for a target, is buried.

## Nick input

None.

## Open questions

- Q1 [fact] Which parts of an MCP `tools/list` answer do Claude Code and Codex put in the model's context (description, input schema, output schema, annotations)? | default: name, description and input schema; output schema not | open

## Scope

**In:**
- Settle Q1 (each client's docs or a captured request); write the
  answer and its source in `docs/contract.md` beside the budget.
- The budget splits into what the model reads (names, descriptions,
  input schemas) and the rest, each a ratchet that only goes down,
  set to its measured size.
- Each tool that takes a script keeps a complete description of it,
  since a client may list any tool without the others (`--tools`
  groups, and clients such as Gemini that drop tools one by one): no
  tool's input points at another's. The saving comes from shortening
  that one description (one shared definition in the code, rendered into
  each tool), measured in the model-read budget.
- `EXPORT` describes its common case and `plan`; the closed-build
  options keep their text on their own fields, the "never proof"
  caveat on `detect_recipient`.

**Out (do not do):**
- Removing or renaming any tool or field (3788 does the removals).

## Implementation steps

1. Settle Q1.
2. Measure both parts; split the budget and its test.
3. Shorten the repeated script text and `EXPORT`; regenerate the
   schemas.

## Acceptance criteria

- [ ] `docs/contract.md` says what each client shows the model, with
      its source.
- [ ] Two budgets, each at its measured size, and the model-read one is
      smaller than today's measure of the same bytes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the two budgets, in the test that holds the one today.

## Completion notes
