---
id: "4001"
title: A forwarded `start` says how long the other workspace's server took to build and start
type: feature
milestone: After MVP
tier: 2
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-14
---

# 4001 — A forwarded `start` says how long the other workspace's server took to build and start

## Context

A request from the game: game#1513
(`github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1513-a-forwarded-starts-build-seconds-count-the-worktree-servers-own-build.md`),
found by game#1511 on 2026-12-14.

**The job:** an agent that calls `start` on a project in another
worktree learns from the answer that the call spent minutes building
that worktree's own server.

**Friction numbers:** no friction review: a missing field.

**The generic shape.** The MCP server passes a call for another cargo
workspace to that workspace's own server (`crates/cli/src/mcp/forward.rs`,
ADR-0159's tasks and 3785's progress). That server is the project's
`command` and `mcp` (`cargo run` of a tool program, for most games), so it
is built before it answers `initialize`. Then its `start` builds the
game's tool program again for the session (`child.rs`), and only that
second build is counted in `build_seconds` and `cold_build` (3785).
On a fresh worktree of the game the call held 5m 45s, nearly all of it
the forwarded server's own cold build, and `start` answered
`build_seconds` 2 and `cold_build` false: an agent can't tell that the
call was a cold build.

**An example from a game that isn't tactics:** a platformer developed
in several git worktrees, its agent's MCP client started in the main
checkout, starting the game of a fresh worktree to look at a level.

## Nick input

None. Nick's OK for the engine step, 2026-12-14 (game#1513's session).

## Open questions

- Q1 [technical] Count the server's build into `build_seconds` and `cold_build`, or a field of its own? | default: a field of its own | settled by agent: Scope, `server_seconds`; `build_seconds` keeps meaning the game's tool program's build, which the forwarded server measures itself
- Q2 [technical] How is the server build's coldness known? | default: from its time | settled by agent: Scope and `docs/contract.md`, from its time alone, documented. Cargo's messages of that build aren't read: the project's `command` runs it (a cargo alias with `run -q` in the game) and the forwarding can't add `--message-format` to it. A server already built answers `initialize` in a second or two; minutes mean it was built

## Scope

**In:**
- `Forward::took`: how long a forwarded server took from its start to
  its answer to `initialize`; `forward::Process` records it.
- A forwarded `start` (a call, a task, or the restart's call to a fresh
  server of the server's own workspace) that came while its server was
  still starting gains `server_seconds` in its answer's result, whole
  seconds rounded up; its text is made again from the answer.
- `StartOutput` gains `server_seconds: Option<u32>` (additive, the type
  is `#[non_exhaustive]`); the schemas regenerated, contract 62 kept.
- `docs/contract.md` and the book's *Tools for agents* say so.

**Out (do not do):**
- Reading cargo's messages of the forwarded server's build (Q2).
- The game's pin move and its docs: game#1513, after this merges.

## Implementation steps

1. `forward.rs`: `Forward::took` (default none); `Process` keeps when it
   sent `initialize` and the time to its answer.
2. `server.rs`: `Away::waits`, set from `Server::starting` (the server
   hasn't answered `initialize`) where each `Away` is made; `away_ended`
   adds `server_seconds` to a `start`'s answer that waited
   (`with_server_seconds`).
3. `mcp.rs`: the field on `StartOutput`; `cargo shuyi schema --out
   crates/cli/schemas`, `cargo xtask contract`, the line in
   `versions.json`.
4. Docs.

## Acceptance criteria

- [x] A forwarded `start` called while its server builds answers
  `server_seconds` (rounded up), its text the same; a later one, and a
  tool that isn't `start`, don't.
- [x] The same through a task.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.
  One exception, twice: in the full local `cargo test -p shuyi-cli`,
  `builds::the_workspaces_games_build_their_tools_from_its_test_build`
  (its nested `cargo` run failed) failed; it passed run alone and with
  the whole `it` binary (`--test it`), and CI's test jobs passed it. This
  change doesn't touch what it tests (the example games' builds).

## Tests required

- `server/tests.rs`: `a_forwarded_start_that_waited_for_its_server_says_how_long_it_took`.
- `server/tests/tasks.rs`: `a_forwarded_start_task_that_waited_for_its_server_says_how_long_it_took`.

## Completion notes

What was done: as the Scope says. `Process` measures from its launch to
the moment its stdout's reader thread hears the answer to `initialize`,
not when the server next reads it (a task's poll may come later). A
forwarded server started at the client's roots and already built before the call came is ready when it
comes: no `server_seconds`, since the call waited for no build. Nor when the
tool list the server follows is an older engine's server's, whose
`start` schema doesn't name the field (`additionalProperties: false`):
the answer must fit the schema the client was shown.

`START`'s description was tightened by about 130 bytes so the old
protocol's `tools/list` stays under its budget with the new field's
schema (same content: build, start options, `project`, call again, a
fresh worktree's first build is minutes, `link`).

Not checked on a fresh worktree here: the game's PR that moves the pin
does that (game#1513's acceptance).

Behaviour: shuyi-cli: a forwarded `start`'s answer that waited for its server to start gains `server_seconds`

Book: the chapter *Tools for agents* names `server_seconds`.

Skills: none of the pack's skills names `build_seconds` or `cold_build`; the schema carries the field's description.

Game: game#1513 adopts it with the pin move after this merges (Nick moves the pin in its own session).

Follow-ups: none (game#1513 moves the game's pin).
