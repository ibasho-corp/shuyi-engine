---
id: "3581"
title: "A game pinned to a released engine runs the prebuilt shuyi as its MCP server, instead of building one from the engine on its first start"
type: infra
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3562", "2005"]
nick_input: none
completed:
---

# 3581 — A prebuilt MCP server for a game on a released engine

## Context

3562 ships a prebuilt `shuyi` on each GitHub Release, installed by one
line (`site/static/install.sh`, `install.ps1`). It left the MCP server
out (its **Out**): `shuyi mcp` builds the server from the game's engine
(ADR-0035 §2, a forwarded server per workspace), so an agent's first
`start` on a new game still waits for that build, on top of the game's
own first compile (40–120 s).

A game pinned to a release (2005's crates.io versions) has an engine
the prebuilt `shuyi` of that version already is. Then the server need
not be built: the installed `shuyi` of the game's engine version can
answer it, and a game on a git revision keeps today's build.

## Nick input

None.

## Scope

**In:**
- `shuyi mcp` reads the engine version the game's `Cargo.lock` pins
  (`shuyi-cli`'s, or the `shuyi` crate's), and when it is a crates.io
  version equal to the running `shuyi`'s own (`CARGO_PKG_VERSION`), it
  answers the game itself instead of forwarding to a server it builds.
- A game whose engine is a git revision or a path, or another version,
  is forwarded as today (ADR-0035 §2); the answer's `limits` say which,
  and with another version, the install line for the right one
  (`install.sh --version X.Y.Z`).
- `mcp install` registers the installed `shuyi` (`shuyi mcp`) when the
  game is on a release, and the `cargo run` line otherwise.
- A game pinned to another release than the installed `shuyi`'s is
  never answered by the installed engine. Check how `forward::words`
  picks a forwarded server's command: if it takes the workspace's
  `.mcp.json` entry, which this ticket's `mcp install` makes `shuyi
  mcp`, before the project's own build, such a game would reach the
  installed engine's tools. Its forwarded server is then built from its
  pinned engine as today, or the answer refuses with the limit and the
  install line for its version; a test holds it.
- An ADR that amends ADR-0035 §2.

**Out (do not do):**
- Building the game's own tool program (`mcp-host`) ahead of time: it
  is the game's code, and its first build stays.
- A server for an engine version other than the installed one.

**Estimated size:** about 700 lines (code 350, tests 250, docs 100).

## Implementation steps

1. Read how `mcp::forward` picks the forwarded server's command
   (`crates/cli/src/mcp/forward.rs`) and where the workspace's engine
   comes from.
2. Add the version check, with a probe for the lock file so its tests
   give it any game.
3. Answer in-process when it holds; keep the forward otherwise, with
   the limit.
4. `mcp install`'s line for a released game.
5. The ADR, `docs/contract.md`'s `mcp` section and the book's chapter
   on agents.

## Acceptance criteria

- [ ] A game whose lock pins the running `shuyi`'s version gets `start`
      with no server build (a test with a fake lock and a fake spawner
      that fails if it is called).
- [ ] A game on a git revision is forwarded as before.
- [ ] Another version's limit names `install.sh --version X.Y.Z`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the lock's version read (registry, git, path); the choice
  between answering and forwarding.
- Integration: `mcp` on a fake released game answers `start` without a
  spawn.

## Completion notes

*(Filled in by the session that completes the ticket.)*
