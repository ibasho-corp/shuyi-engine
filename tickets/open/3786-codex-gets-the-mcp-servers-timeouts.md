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

## Nick input

None.

## Open questions

- Q1 [fact] What are Codex's current key names and units for an MCP server's start-up and per-call timeouts? | default: `startup_timeout_sec` and `tool_timeout_sec`, in seconds, under `[mcp_servers.<name>]` | open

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

**Out (do not do):**
- Codex's user-level `~/.codex/config.toml` (never written).

## Implementation steps

1. Settle Q1 from Codex's config documentation; write the source in the
   completion notes.
2. Edit `.codex/config.toml`.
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
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: Codex's entry, merged into a file with a hooks table.
- Unit: every harness's entry has a start-up timeout.

## Completion notes
