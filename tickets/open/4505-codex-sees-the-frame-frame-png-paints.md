---
id: "4505"
title: "Codex sees the picture frame_png paints: a tool result with an image carries its answer as text, not as structured content"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/mcp/server.rs", "crates/cli/src/mcp.rs", "docs/contract.md"]
---

# 4505 — Codex sees the picture

## Context

Found by the audit of 2026-12-22.

`tool_result` (`crates/cli/src/mcp/server.rs:513`) always sends the answer
as a text block, the picture as an image block if there is one, and the
answer again as `structuredContent`.

Codex drops the picture. Two readers of the audit read its source on
2026-12-22 (`openai/codex`, `codex-rs/protocol/src/models.rs`, through a
page reader, not in a run): a tool result becomes model input through
`McpOutputMode`, whose default, `PreferStructured`, gives the model only
the structured content when there is any, and leaves the image blocks out.
Its own test, `preserves_structured_and_unstructured_mcp_content`, holds
that. The mode that keeps both is behind the feature
`mcp_direct_call_mixed_output`, under development and off by default.

So an agent on Codex that calls `frame_png` gets a width, a height and a
frame number, no picture, and nothing that says so. It can't judge how the
game looks. `AGENTS.md` treats Codex as a first-class harness.

Claude Code shows the structured content and the images, by its docs, so it
is not affected and must stay so. CI's client check can't see the problem:
it calls `start`, `step`, `scene` and `stop` only
(`tools/mcp-check/check.py`).

No earlier ticket fixed this.

## Nick input

None.

## Scope

**In:**
- **First, see it in Codex.** Call `frame_png` in a current Codex with
  Hello, Grid and ask what the picture shows. If it describes the frame,
  write the Codex version and its answer in the notes and close the
  ticket.
- A result with an image has the answer as its text block and the image,
  and no `structuredContent`.
- A tool that can answer an image lists no `outputSchema`: MCP asks for
  structured content from a tool that declares one. The schema file and
  `shuyi schema session.frame_png.output` stay.
- **Only the server the client speaks to does this.** A server that
  answers for another (`SHUYI_MCP_FORWARDED`) keeps sending the structured
  answer, which `stamp_forwarded` and `away_ended` read. The outer server
  takes it out last, after the stamps, and takes `outputSchema` out of a
  followed server's list too, since an older engine's still has it.
- `docs/contract.md`'s *The MCP server*, which says each result is
  "structured content and JSON text"; a `Behaviour:` line.
- **Either order with 4508** (`step` and `start` answer a picture on
  request): if 4508 is done, both rules cover those two tools, a result
  without a picture keeping its structured content; if not, nothing to do
  (4508 follows the rules).

**Out (do not do):**
- The text block's form and `isError` (4532 does it).
- What the picture holds: its size, a crop, a list of what is drawn (3468
  does it).
- Codex's time limits (3786 does it).

**Estimated size:** about 220 lines (code 70, tests 110, docs 40).

## Implementation steps

1. The check in Codex, with its version.
2. One function beside `tasked` in `mcp.rs` says which tools may answer an
   image: `frame_png` today. `tool_listing` (`mcp.rs:1491`) reads it.
3. Take `structuredContent` out where a response leaves the outer server.
   A 2026-07-28 response goes through `of_2026` too, and a task's result
   through `ended_as`: cover the three ways out with one function.
4. The readers of the structured answer for this tool:
   `crates/cli/tests/it/mcp.rs` (about lines 197, 504 and 697), the
   attached session's tests, and `call_holds`
   (`crates/xtask/src/script.rs:540`) if a skill's example calls
   `frame_png`. They read the text block.
5. `TOOLS_LIST_BUDGET` (`mcp.rs:1646`) goes down if the list shrinks by
   4 KiB or more, as its test asks.
6. The check in Codex again.

## Acceptance criteria

- [ ] The notes say what Codex answered before and after, and its version.
- [ ] **Guard:** a test over every listed tool, headless and attached:
      none both declares an `outputSchema` and is among the tools that may
      answer an image, and no result with an image block has
      `structuredContent`.
- [ ] The text block of `frame_png` parses to the answer the contract's
      schema describes, with `run` stamped.
- [ ] A `frame_png` answered by another workspace's server, a current one
      and one that lists the old schema, has the same shape.
- [ ] Claude Code still shows the frame: checked by hand, in the notes.
- [ ] CI's `mcp-client` job passes unchanged.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the guard; the outer and the inner server's results.
- Integration: `frame_png` over stdio in `crates/cli/tests/it/mcp.rs`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, a `Guard:` line and a `Follow-ups:` line.)*
