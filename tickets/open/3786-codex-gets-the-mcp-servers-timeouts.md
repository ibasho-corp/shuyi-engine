---
id: "3786"
title: Codex gets the shuyi MCP server's timeouts, here and from shuyi mcp install
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3786 — Codex gets the MCP server's timeouts

## Context

The harness audit of 2026-12-13 (see 3945's Context). `AGENTS.md`
says each harness's shared settings carry "the same `shuyi` MCP server,
and the timeout its first build needs" (2065). For Codex,
`.codex/config.toml` sets it as

```toml
[shell_environment_policy.set]
MCP_TIMEOUT = "300000"
```

`MCP_TIMEOUT` is Claude Code's setting. Codex's
`shell_environment_policy.set` only sets the environment of shell
commands Codex runs; its MCP client reads timeouts from the server's own
table (`startup_timeout_sec` and `tool_timeout_sec` under
`[mcp_servers.<name>]`, short by default). So a Codex session in a fresh
worktree hits a limit it isn't shown on the server's own cold
`cargo run` and on `start`'s build. 3436's notes cite the file as if it
worked.

Separately, `shuyi mcp install` (`crates/cli/src/mcp/install.rs`)
registers the server for Claude Code, Cursor, VS Code and Gemini, not
Codex, which `AGENTS.md` treats as a first-class harness, so a game's
developer on Codex gets no entry, and no timeouts.

Longer timeouts alone may still leave the tools out of Codex's first
turn. The audit of 2026-12-22 read in Codex's config reference that
`mcp_optional_startup_grace_ms` (default 1,000) is how long it waits for
optional servers before it builds the first tool list. The shuyi entry is
optional and starts through `cargo run`. Nothing in this repository
confirms the key, and nobody has tried it (Q2). The same reference gives
`tool_input_schema_max_bytes` (default 5,000), past which Codex compacts
a tool's input schema (Q3).

`.cursor/` holds only `hooks.json`, while Cursor reads a project's
servers from `.cursor/mcp.json`, the file `shuyi mcp install` writes for
a game. So a Cursor session on the engine has no shuyi tools.

Amended 2026-12-22 (audit): Codex's start-up grace is settled too, and
this repository gets its Cursor entry.

## Nick input

None.

## Open questions

- Q1 [fact] What are Codex's current key names and units for an MCP server's start-up and per-call timeouts? | default: `startup_timeout_sec` and `tool_timeout_sec`, in seconds, under `[mcp_servers.<name>]` | open
- Q2 [fact] Does `mcp_optional_startup_grace_ms` exist, what does 0 do, and may a project's `.codex/config.toml` set it? | default: a top-level key a project file may set; settle it from the docs and one hand run | open
- Q3 [fact] What is Codex's `tool_input_schema_max_bytes`, and what does it drop from a larger schema? | default: 5,000 bytes; record what the docs say | open

## Scope

**In:**
- `.codex/config.toml`: the timeouts under `[mcp_servers.shuyi]`
  (start-up 300 s; per call long enough for a cold `start`, as Claude
  Code's 300 s plus the task path allows), and the
  `shell_environment_policy.set` line removed, or kept with a comment
  saying what it is for.
- `shuyi mcp install` writes a Codex entry (the project's
  `.codex/config.toml`), with the same timeouts, beside the others.
- The class: every harness `install` writes gets the start-up timeout
  its cold build needs, where that harness reads it (Claude Code's is
  `MCP_TIMEOUT` in `.claude/settings.json`, not its `.mcp.json` entry;
  Codex's is in the server's table). The guard: a test over `install`'s
  harnesses that checks each one's effective setting in its own place.
- The docs that say how to install the server for each harness.
- **The start-up grace** (if Q2 holds), in `.codex/config.toml` and in
  the file `install` writes: a bounded wait, long enough for a warm
  start, and the docs say to run `mcp --ready` once. A 0 makes the first
  turn wait for every optional server the user has, up to 300 s on a cold
  build of this one, so it is for non-interactive runs only. Prefer the
  grace to `required = true`: a required server must be ready at
  start-up, so an engine that doesn't compile could block the session
  that would fix it. Confirm both behaviours by hand on the day. The
  guard test asserts this key with the timeouts.
- **`.cursor/mcp.json` in this repository,** with the entry of
  `.mcp.json`, and Cursor's own start-up timeout if it reads one (check
  Cursor's documentation on the day). The test over every harness's entry
  covers it.

**Out (do not do):**
- Codex's user-level `~/.codex/config.toml` (never written).
- A cap on each tool's input schema size: not this ticket.

## Implementation steps

1. Settle Q1 to Q3 from Codex's config documentation; write the source in
   the completion notes.
2. Edit `.codex/config.toml`, and add `.cursor/mcp.json`.
3. Add Codex to `install.rs`, merging into an existing project file
   without losing its other tables (the guard hook block).
4. The test over every harness's entry; the docs.

## Acceptance criteria

- [ ] `.codex/config.toml` gives the `shuyi` server its timeouts where
      Codex reads them.
- [ ] `shuyi mcp install` writes a working Codex entry and keeps the
      file's other tables.
- [ ] A test fails if any harness `install` writes lacks an effective
      start-up timeout where that harness reads it.
- [ ] In a game whose server is built but not running, a fresh `codex
      exec`'s first turn can call `docs` (by hand, in the completion
      notes, with the grace value used).
- [ ] This repository has a `.cursor/mcp.json` with the `shuyi` server,
      and the test reads it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: Codex's entry, merged into a file with a hooks table.
- Unit: every harness's entry has a start-up timeout.

## Completion notes
