---
id: "4068"
title: "The MCP server lists a core set of tools and loads the rest by group on request, each group's cost in tokens published and checked"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3789"]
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

By default Shuyi's MCP server lists every tool at once (about 30).
**From 3471 (done):** each tool is in one `Group` (`play`, `look`,
`make`, `test`, `ship`; `crates/cli/src/mcp.rs`, about line 968), and
`shuyi mcp --tools play,look` or `SHUYI_MCP_TOOLS` lists only those. The
person sets that once, before the session; an agent can't ask for more.
`TOOLS_LIST_BUDGET` caps the whole list. 3789 sets a budget on what a
model reads of it and moves rare options out of the descriptions. As the contract gains tools (4064's read-back, 4066's notes,
4067's reference compare, `monkey`, `peers`), a cap alone will force
tools out. The server already sends `notifications/tools/list_changed`
(`crates/cli/src/mcp/server.rs`), so a client can be told the list grew.

## Nick input

None.

## Scope

**In:**
- 3471's groups stay, with their names.
- With no `--tools`, the server lists a small set at start: `play`,
  `look` and a tool `tools_load`. `tools_load` with a group's name adds
  that group and sends `list_changed`. `--tools all` lists every tool at
  once, for clients that ignore `list_changed`, and any other `--tools`
  lists what it does today.
- Each group's cost: the tokens of its tools' definitions as a model
  reads them, counted the way 3789's budget counts them, in a table in
  `docs/contract.md`.
- **Either order with 3490** (`shuyi tools --json`): if 3490 is done, its
  listing gains each group's cost; if not, nothing to do (3490 prints it
  when it lands).
- 3789's budget applies to the core set; each group has its own budget.

**Out (do not do):**
- Unloading a group.
- Changing any tool's input or answer.

**Estimated size:** about 700 lines (code 350, tests 250, docs 100).

## Implementation steps

1. Read 3789's work once done (where the budget is counted), 3471's
   `Group`, `Groups` and `tools_in`, and how `--tools` reaches the
   server.
2. Check which clients follow `list_changed` (Claude Code, Codex,
   Cursor), with the source in the docs. If a common one doesn't, the
   default stays every tool for it, or for all.
3. The server's listed set, `tools_load`, `list_changed`, and `--tools
   all`.
4. The cost per group and the table in the docs, and a
   test that fails when a group's cost passes its budget.
5. The skills that tell an agent which tools to use (`skills/`) say to
   call `tools_load` for a group they need.

## Acceptance criteria

- [ ] A fresh MCP session with no `--tools` lists only `play`, `look` and
  `tools_load`, or step 2 kept every tool as the default, and the docs
  say for which clients and why.
- [ ] `tools_load` with `make` adds its tools, sends `list_changed`,
  and the next list has them; an unknown group is refused with the
  group names.
- [ ] `--tools all` lists every tool, and `--tools play,look` lists what it
  does today.
- [ ] A group past its budget fails the test that counts it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration: the MCP server's tests (`crates/cli/src/mcp/server/tests.rs`)
  for the listing, loading and `list_changed`.

## Completion notes
