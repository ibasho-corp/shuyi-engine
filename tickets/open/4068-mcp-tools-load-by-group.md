---
id: "4068"
title: "Each group of MCP tools has a published, checked cost, and a client that loads every tool at the start can load groups on request; the others keep every tool listed"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3789"]
nick_input: none
completed:
touches: ["crates/cli/src/mcp/server.rs", "crates/cli/src/mcp.rs", "docs/contract.md"]
---

# 4068 — Each tool group's cost, and groups on request where a client needs them

> **For 0.3.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.4): at the back of the release, from an outside review Nick asked for. It put the whole list near 40,000 tokens for a client that loads every tool. 155,644 bytes at 4 bytes a token (an estimate) is about 39,000.

## Context

The research of 2026-12-21 (ticket 2934,
[`docs/research/2934-ai-engines-december-2026.md`](../../docs/research/2934-ai-engines-december-2026.md),
gap 17) found that Talos Engine serves 144 agent tools in toolsets
loaded lazily, and publishes each toolset's cost in tokens
(`https://docs.talosengine.ai/latest/api/tools/index.html`).

By default Shuyi's MCP server lists every tool at once (about 30).
**From 3471 (done):** each tool is in one `Group` (`play`, `look`,
`make`, `test`, `ship`; `group` in `crates/cli/src/mcp.rs`), and
`shuyi mcp --tools play,look` or `SHUYI_MCP_TOOLS` lists only those. The
person sets that once, before the session; an agent can't ask for more.
As the contract gains tools, a cap on the whole list alone would force
tools out. The server already sends `notifications/tools/list_changed`
(`crates/cli/src/mcp/server.rs`), so a client can be told the list grew.

**Claude Code already loads tools on request.** By default only the
tools' names and the server's instructions are in its context at the
start, and a definition enters it when a search finds the tool (its docs,
`code.claude.com/docs/en/mcp`, *Scale with MCP tool search*; 3789 has the
details and the settings that turn it off). A short list would save
nothing there. It would hide `new`, `run`, `verify` and `patch` from that
search, and reaching one would take one more call. So a short list can
only help a client that loads every definition at the start. What Codex
and Cursor do isn't known yet: 3789 answers it for Codex.

Amended 2026-12-22 (audit): every tool stays listed by default,
`tools_load` is built only if a common client is shown to need it, and
the docs say what to use with a small context.

## Nick input

None.

## Open questions

- Q1 [fact] Does Codex load every tool's definition at the start, and does it list the tools again after `list_changed`? | default: it loads them all; the second isn't known | open
- Q2 [fact] The same two for Cursor? | default: not known; it keeps every tool listed | open

## Scope

**In:**
- **The clients first** (step 1). For Claude Code, Codex and Cursor,
  `docs/contract.md` says whether it loads definitions at the start or on
  request, and whether it follows `list_changed`, each with its source. A
  client that does the first and follows `list_changed` *needs groups*.
- **Each group's cost:** the bytes of its tools' definitions as a model
  reads them, counted the way 3789 counts them (about 4 bytes a token), in
  a table in `docs/contract.md`. Each group has its own budget, a ratchet
  at its measured size.
- **Only if a client needs groups:** for that client, known by the name it
  sends (`clientInfo`, in `initialize` or a request's `_meta`), the server
  lists a core set at the start and a tool `tools_load`.
  - The core set is a list of tools, not of groups: the session's tools,
    `docs`, `explain`, `check`, `lint`, `new`, `add`, `patch`, `run` and
    `verify`, which a session that makes a game starts and ends with.
  - `tools_load` with a group's name adds that group and sends
    `list_changed`.
  - Any other client, and one that sends no name or an unknown one, is
    listed every tool, with no `tools_load`.
  - An agent that loads a group changes the start of its prompt, which a
    client may have cached. Whether that costs more than the short list
    saves isn't measured: say so in the docs.
- **If none does,** `tools_load` isn't built: the completion notes say so,
  with the sources, and the title and heading lose their second half.
- `--tools` and `SHUYI_MCP_TOOLS` win over all of this and list what they
  do today, `--tools all` every tool.
- **A model with a small context:** one row in `docs/contract.md` and one
  in the book. It says to use the CLI and no MCP server, which costs no
  tool list, or `--tools play,look`, and gives each choice's measured
  tokens from the cost table. `play,look` has no `verify`, `run` or
  `patch`: the row says those are run as `cargo shuyi` commands. No third
  set of tools is added, and the server doesn't guess the model.
- **Either order with 3490** (`shuyi tools --json`): if 3490 is done, its
  listing gains each group's cost; if not, nothing to do (3490 prints it
  when it lands).

**Out (do not do):**
- Unloading a group.
- Changing any tool's input or answer.
- What a definition holds, and which tools load at the start in Claude
  Code (3789 does it).

**Estimated size:** about 700 lines (code 350, tests 250, docs 100);
about 200 when no client needs groups.

## Implementation steps

1. Read 3789's work (where its budgets are counted, and its record of what
   each client shows). Settle Q1 and Q2 from the clients' docs or a
   captured session, and write the table of clients.
2. The cost per group, its table in the docs, and the test that holds each
   group's budget.
3. Stop here if no client needs groups. Else: the client's name kept from
   `initialize` and `_meta`, the core set, `tools_load` and
   `list_changed`.
4. Then the skills that tell an agent which tools to use (`skills/`) say
   what to do when a tool is missing and `tools_load` is listed.

## Acceptance criteria

- [ ] `docs/contract.md` says for Claude Code, Codex and Cursor how each
  loads tools and whether it follows `list_changed`, with its source.
- [ ] A session with no `--tools` from Claude Code, from an unknown client
  and from one with no name lists every tool, in both protocols.
- [ ] A group past its budget fails the test that counts it.
- [ ] `docs/contract.md` and the book have the small-context row, its
  token numbers those of the cost table.
- [ ] `--tools all` lists every tool, and `--tools play,look` lists what it
  does today, whatever the client.
- [ ] If a client needs groups: it is listed the core set and
  `tools_load`, and a test names each tool of the core set; `tools_load`
  with `make` adds its tools and sends `list_changed`, and the next list
  has them; an unknown group is refused with the group names. If none
  does, the completion notes say so.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each group's cost against its budget.
- Integration: the MCP server's tests (`crates/cli/src/mcp/server/tests.rs`)
  for the listing by client name, and for loading and `list_changed` if
  they are built.

## Completion notes
