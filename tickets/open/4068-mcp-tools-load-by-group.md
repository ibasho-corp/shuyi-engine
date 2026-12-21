---
id: "4068"
title: "The MCP server lists a core set of tools and loads the rest by group on request, each group's cost in tokens published and checked"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3789", "3490"]
nick_input: none
completed:
touches: ["crates/cli/src/mcp/server.rs", "docs/contract.md"]
---

# 4068 — The MCP server loads tools by group on request

## Context

The research of 2026-12-21 (ticket 2934,
[`docs/research/2934-ai-engines-december-2026.md`](../../docs/research/2934-ai-engines-december-2026.md),
gap 17) found that Talos Engine serves 144 agent tools in toolsets
loaded lazily, and publishes each toolset's cost in tokens
(`https://docs.talosengine.ai/latest/api/tools/index.html`).

Shuyi's MCP server lists every tool at once (about 30). 3789 sets a
budget on what a model reads of the tool list and moves rare options
out of the descriptions; 3490 gives each tool an access tier and caps
the list's size. Both shrink the list; neither lets it grow past the
cap. As the contract gains tools (4064's read-back, 4066's notes,
4067's reference compare, `monkey`, `peers`), a cap alone will force
tools out. The server already sends `notifications/tools/list_changed`
(`crates/cli/src/mcp/server.rs`), so a client can be told the list grew.

## Nick input

None.

## Scope

**In:**
- Each tool belongs to one group (`play`: start, step, scene,
  frame_png, events, reset, stop; `check`; `test`; `assets`; `ship`;
  `debug`; the names settled in step 1). A group list lives with the
  tool definitions, and every tool is in exactly one.
- At start the server lists the core groups (`play`, `check`, and a
  tool `tools_load`), and `tools_load` with a group name adds that
  group and sends `list_changed`. A flag `--all-tools` lists every tool
  at once, for clients that ignore `list_changed`.
- `shuyi tools --json` (3490's listing) gains each group's cost: the
  tokens of its tools' definitions as a model reads them, counted the
  way 3789's budget counts them, and `docs/contract.md` shows the
  table.
- 3789's budget applies to the core set; each group has its own budget.

**Out (do not do):**
- Unloading a group.
- Changing any tool's input or answer.

**Estimated size:** about 700 lines (code 350, tests 250, docs 100).

## Implementation steps

1. Read 3789's and 3490's work once done: where the budget is counted
   and where the tiers live. Settle the groups from the tool list then.
2. A `group` on each tool definition, and a check that each tool has
   one.
3. The server's listed set, `tools_load`, `list_changed`, and
   `--all-tools`.
4. The cost per group in the listing and the table in the docs, and a
   test that fails when a group's cost passes its budget.
5. The skills that tell an agent which tools to use (`skills/`) say to
   call `tools_load` for a group they need.

## Acceptance criteria

- [ ] A fresh MCP session lists only the core groups and `tools_load`.
- [ ] `tools_load` with `assets` adds its tools, sends `list_changed`,
  and the next list has them; an unknown group is refused with the
  group names.
- [ ] `--all-tools` lists every tool.
- [ ] Every tool is in one group (a test over the definitions).
- [ ] A group past its budget fails the test that counts it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration: the MCP server's tests (`crates/cli/src/mcp/server/tests.rs`)
  for the listing, loading and `list_changed`.

## Completion notes
