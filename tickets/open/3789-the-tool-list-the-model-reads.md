---
id: "3789"
title: "The MCP tool list's budgets count what a model reads, its input schemas lose what says nothing, and a session's first tools load without a search"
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

> **For 0.3.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.4): at the back of the release, from an outside review Nick asked for. Measured again on 2026-12-31, with a build of 2026-12-30: 33 tools in 155,644 bytes, 4 under `TOOLS_LIST_BUDGET`, of which input schemas are 50,253, output schemas 86,219, descriptions 12,443 and annotations 4,129. Both schemas have grown since the table below.

## Context

The harness audit of 2026-12-13 (see 3945's Context).

**What a client shows its model.** Claude Code searches for tools by
default (its docs, `code.claude.com/docs/en/mcp`, *Scale with MCP tool
search*, read 2026-12-22). At a session's start the model sees only the
tools' names and the server's instructions, cut at 4,096 characters. It
finds a tool by a search, then reads that tool's name, description and
input schema: the output schema, the title and the annotations weren't
there (seen in two Claude Code sessions the same day). All tools still
load at the start with `ENABLE_TOOL_SEARCH=false`, with some models and
behind some gateways. A server can have one tool loaded at the start, with
`_meta: {"anthropic/alwaysLoad": true}` on it. `tool_listing`
(`crates/cli/src/mcp.rs:1491`) writes no `_meta`, so a game session's
first `start` costs a search first. What Codex shows is not recorded.

**What the bytes are**, measured on 2026-12-22 from `crates/cli/schemas`
by the listing's rules:

| Part | Bytes |
| ---- | ----- |
| Input schemas, whole | 47,221 |
| Output schemas, compacted | 84,429 |
| Descriptions, `new`'s left out | 11,677 |

- `TOOLS_LIST_BUDGET` (155,648 bytes) is one ratchet over all of it, so
  over half of what it guards is never shown in Claude Code.
- The input schemas carry `format: uint32`, `default: null`, `minimum: 0`
  and a null type on nearly every field. The script's `Step` (1,631
  bytes) is repeated in `run`, `clip`, `compare`, `step` and `attach`.
- `EXPORT`'s description carries the closed-build workflow
  (`recipient`, `detect_recipient`, the ledger, "A mark is circumstantial
  evidence, never proof"), which is rare and already described on its
  input fields. The common case, a package for a target, is buried.
- `INSTRUCTIONS` (`crates/cli/src/mcp/server.rs:80`) spends a sentence on
  where the output schemas' field descriptions are.

Amended 2026-12-22 (audit): Claude Code's half of the question is settled,
the input schemas are compacted, the budgets follow what loads when, and a
fixed session's answers are measured and capped too.

## Nick input

None.

## Open questions

- Q1 [fact] Which parts of an MCP `tools/list` answer does Claude Code put in the model's context? | default: name, description and input schema, of a tool found by search | settled by doc: code.claude.com/docs/en/mcp (*Scale with MCP tool search*), and the Context's two sessions for the output schema
- Q2 [fact] Which parts does Codex, and does it load every tool at the start? | default: every tool's name, description and input schema; output schema not | open

## Scope

**In:**
- Settle Q2 (its docs or a captured request); write both answers and
  their sources in `docs/contract.md`, *What `tools/list` sends*, whose
  first sentence says a client puts the whole list in the context.
- **Compact input schemas.** `tool_listing` compacts them for the listing
  only, with a function beside `compact`. It drops the top `description`
  (the tool's own says it), every `format`, a `default` of null, 0, false
  or empty, and `minimum: 0`, and turns an optional field's "`T` or null"
  into `T`. It keeps every field's description, `required`, `enum`,
  `const`, `additionalProperties`, a real range and a default that tells
  something (`answer: all`). By the measure above this takes 47,221 bytes
  to about 40,600 (4,500 bytes of it without the top description). The
  schema files don't change, nor does what the server accepts: an explicit
  null still parses.
- **Budgets by what loads when**, each a ratchet that only goes down, set
  to its measured size: what every session starts with (the names,
  `INSTRUCTIONS`, the tools marked to load at the start); every tool's
  name, description and input schema, for a client that loads all; and
  the rest.
- **The first tools load without a search.** `tool_listing` sets
  `anthropic/alwaysLoad` on `start`, `step` and `docs`. Every session that
  has the server pays for them, one that never plays a game included, so
  measure the three after the other changes: past 8,000 bytes together (a
  limit chosen here, about 2,000 tokens at 4 bytes each), leave `step`
  out.
- A test holds `INSTRUCTIONS`, and the description of each tool so marked,
  under 4,096 characters. The sentence of `INSTRUCTIONS` on output schemas
  becomes one clause.
- Each tool that takes a script keeps a complete description of it,
  since a client may list any tool without the others (`--tools`
  groups, and clients such as Gemini that drop tools one by one): no
  tool's input points at another's. The saving comes from shortening
  that one description (one shared definition in the code, rendered into
  each tool), measured in the model-read budget.
- `EXPORT` describes its common case and `plan`; the closed-build
  options keep their text on their own fields, the "never proof"
  caveat on `detect_recipient`.
- **The answers of a fixed session are measured too.**
  `tools/mcp-check/check.py` already plays `start`, `step` and `scene` on
  Hello, Grid with a real client (`handshake` and `stateless`, lines
  263-323) and checks only that they are valid. It prints the bytes of each
  answer as the client gets it (text and structured content), with paths,
  ids and times masked, and holds each to a cap in a data file beside the
  script, under the same rule as the tool list's budgets (it only goes
  down, and a raise says why).

**Out (do not do):**
- Removing or renaming any tool or field (3788 does the removals).
- Loading tools by group on request (4068 does it).
- Counting calls (the script fixes their number).
- Rebuilt units (`tools/compile-budget.ron` and 3415).

## Implementation steps

1. Settle Q2.
2. Measure the parts; split the budget and its test.
3. Compact the input schemas in the listing.
4. Shorten the repeated script text and `EXPORT`; regenerate the
   schemas.
5. `_meta` on the first tools, and `INSTRUCTIONS`. Set each budget to its
   new size.
6. Measure and cap the fixed session's answers in
   `tools/mcp-check/check.py`.

## Acceptance criteria

- [ ] `docs/contract.md` says what each client shows the model, with
      its source.
- [ ] Three budgets, each at its measured size, and the one over every
      tool's model-read bytes is smaller than today's measure of the same
      bytes. The notes give the sizes before and after.
- [ ] No listed input schema has a `format`, a null, 0, false or empty
      `default`, or a null type, and every field that had a description
      keeps it (a test over the whole list).
- [ ] Each example call of the server's tests validates against its
      compacted input schema, and a call with an explicit null still
      answers. The `mcp-client` CI job calls one tool with an optional
      field left out.
- [ ] The tools marked to load at the start are the ones the rule above
      picks (a test on `_meta`), and in one Claude Code session on a game
      `start` is called with no search before it (by hand, in the
      notes).
- [ ] The `mcp-client` job prints the bytes of each answer of its session,
      and an answer over its cap fails the job and names the call.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the three budgets, in the test that holds the one today; the
  compacted input schemas; the 4,096 characters; the `_meta` keys.

## Completion notes
