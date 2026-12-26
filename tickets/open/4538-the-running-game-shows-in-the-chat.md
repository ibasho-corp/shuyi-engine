---
id: "4538"
title: "The session's game shows inside the chat: the MCP server ships a page that draws the frame and plays the game's actions, in clients that show MCP Apps"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/mcp", "docs/contract.md"]
---

# 4538 — The session's game shows in the chat

## Context

Found by the audit of 2026-12-22.

While an agent builds a game over the `shuyi` MCP server, `frame_png` gives
it a picture. The person beside it can look at that picture where the
client shows it, but can't press a key: for that they build the game and
open a window. Pillowfort, Nilo and Astrocade put the playable game beside
the prompt (`docs/research/2934-ai-engines-december-2026.md`, gaps 2 and
4). That is a gap of ours.

**MCP Apps** is an official extension of MCP
(`https://modelcontextprotocol.io/extensions/apps/overview.md`, read by the
audit on 2026-12-22). A tool names an HTML resource, `ui://…`; the client
shows it in a sandboxed frame in the conversation; the page may call the
server's tools and send a message to the chat. Nothing of it is in the
repository: `discover` (`crates/cli/src/mcp/server.rs:2111`) declares only
tasks and skills.

**The doubt:** the extension's docs list Claude, Claude Desktop, VS Code's
Copilot, Microsoft 365 Copilot and Goose as clients. Claude Code, Codex and
Cursor, where Shuyi's users mostly work, are not on it. So the ticket
starts with a cheap check that can end it.

It runs no service and needs no hosting (`D-2026-11-28.31`), and works
inside the harness people have (`D-2026-11-28.36`).

## Nick input

None.

## Scope

**In:**
- **Step 1 decides.** Which clients show an MCP App from a local stdio
  server today, by their docs and by one try with a page of ten lines? If
  only clients that can't also run an agent on a game's code show it, write
  what was found in the notes and close the ticket.
- One page, `crates/cli/src/mcp/app.html`, embedded in the program: no
  outside address, no library, pictures as `data:` URIs. Served as
  `ui://shuyi/session` with the type the extension names, by
  `mcp/resources.rs`.
- Both protocols declare the extension: `discover` has an `extensions` map,
  `initialize` has none today. `start` and `frame_png` name the page.
- The page draws the frame `frame_png` answers, at whole-number scales, and
  a button for each action the game can press now. A press is a `step` with
  that action, then a new picture. It names actions, never keys (rule 8).
- **Two at the controls.** The agent and the page step one session. The
  page hands back what the last answer gave with `expect`, so a press on a
  game that moved is refused; it then reads the frame again and says that
  the game moved.
- A client without the extension sees no change but one field on two tools.
- `docs/contract.md`, the book's *Tools for agents*, and an ADR.

**Out (do not do):**
- Notes pinned on the frame (4066 does it).
- The game's wasm build in the page, sound, or 60 frames a second: the page
  steps the headless session. It suits a turn game, or a tick game a step
  at a time. Say so on the page.
- The session's `at` value in place of `expect`'s three fields (3788 does
  it, for every reader).

**Estimated size:** about 850 lines (code 450, tests 250, docs 150).

## Implementation steps

1. The check, in at least two clients, with the date and versions.
2. Read the extension's specification for the resource's type, the default
   content rules, and the messages a page and its client exchange. Write
   the page against it, by hand, with no package.
3. The resource, the capability on both protocols, the field on the two
   tools. `TOOLS_LIST_BUDGET` had 236 bytes left when it was set, and the
   field is about 55 bytes on each tool: measure first.
4. The list of actions the game can press: `Session::actions` has it. Find
   which answer can carry it with an added field and no break.
5. A page left open after `stop`, or on another game: it says so and stops
   asking.
6. The docs and the ADR.

## Acceptance criteria

- [ ] The notes hold step 1's table: client, version, shown or not, source.
- [ ] A test over stdio reads the resource: its type, and that the page
      names no `http`, `//` or `import` of another origin.
- [ ] A test drives the page's script with a fake client (a browser in CI
      if one is there already, else the script's logic in a test of its
      own): a press sends one `step` with `expect`; a refused one reads the
      frame again.
- [ ] In one client that shows it: `start` on Hello, Grid shows the title,
      a press of Confirm opens the stage, and the agent's next `scene` is
      on it. A picture of it is in the PR.
- [ ] A client without the extension gets the same answers as before.
- [ ] The tool list is within its budget, which hasn't gone up.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the resource, both declarations, the two tools' field.
- The page's script, as the criteria say.
- CI's `mcp-client` job passes unchanged.

## Completion notes

*(Filled in by the session that completes the ticket.)*
