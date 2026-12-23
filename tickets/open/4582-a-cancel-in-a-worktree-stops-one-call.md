---
id: "4582"
title: "Cancelling a playtest in a worktree stops that call, not the worktree's MCP server with its running game"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/mcp/server.rs", "crates/cli/src/mcp/forward.rs", "docs/contract.md"]
---

# 4582 — A cancel in a worktree stops one call

## Context

Found by the audit of 2026-12-22, by reading the code.

A session in a worktree is answered by that worktree's own MCP server, a
forwarded one (ADR-0035 §2). Cancelling a long call there drops the whole
server: `Server::cancel` calls `self.lost(&away.workspace)`
(`crates/cli/src/mcp/server.rs:1257-1263`), which forgets the server and
the session that ran in it. So an agent that has a game running from
`start`, launches a `playtest` and stops it, loses the game, and any other
task on that server ends with an error. Getting back costs a start of the
server through cargo and a new `start`. In the server's own workspace the
same cancel drops only that call's host.

This was decided, not missed: ADR-0162 §5, `docs/contract.md`'s *Progress*
("a forwarded one with its server, whose other calls answer `SH3005`"),
and a test hold it
(`a_client_cancelling_a_forwarded_call_answered_later_stops_its_server`,
`crates/cli/src/mcp/server/tests/tasks.rs:1104`). 3785 (done) tried to
cancel the one request and took it out, because an older engine's server
ignores the message and runs the call on.

Two facts changed. A forwarded call always carries a `progressToken`
(`Away::new`, `server.rs:296`), so since 3785 a server of today's engine
answers a long one off its loop and does stop it on
`notifications/cancelled`. And a server can say so: then an older one keeps
today's behaviour.

For the same reason ADR-0162's "runs one call at a time" no longer holds
for the long tools, yet `answers_a_task` (`server.rs:1030`) still keeps the
worktree's tool list and its docs from being asked for while one runs.

How often it happens isn't measured: it takes a live session or a second
task in the worktree, and a cancelled long call.

## Nick input

None.

## Scope

**In:**
- `initialize`'s answer says `capabilities.experimental.shuyi.cancels:
  true`: this server stops one call on `notifications/cancelled`.
- `forward::Process` keeps that from the answer it reads in `ready`
  (`crates/cli/src/mcp/forward.rs:560`), which today keeps only that there
  was a result.
- `Forward` gains `cancel(&mut self, id: u64) -> bool`, false by default.
  `Process` answers true when the server said it cancels: it writes
  `notifications/cancelled` with the request's id, forgets the token and
  its steps, and drops a response to that id that comes later.
- `Server::cancel` calls it for a call that was sent, of a tool in
  `tasked` but `start`, and falls back to `lost` when it is false. A call
  not sent yet (the server still builds) stops the server and its build,
  as today.
- `start` stays as it is, for 3785's reason: a start that had just
  finished would leave a game no session reaches.
- While a cancellable call runs there, the tool list and the docs are
  asked of that server (`forwarded_resources`, `followed`), as it answers
  them beside the call.
- A new ADR that amends ADR-0162 §5 and §6, and `docs/contract.md`'s
  *Tasks* and *Progress*. A `Behaviour:` line.

- **Either order with 4504** (every call that waits on a game leaves the
  loop): if 4504 is done, a cancel stops any forwarded one-off alone, so
  leave out the test for a tool in `tasked`; if not, nothing to do (4504
  widens it when it lands).

**Out (do not do):**
- Tasks spoken between the two servers.
- The words of a replaced server's error (3782 does it).

**Estimated size:** about 420 lines (code 150, tests 200, docs 70).

## Implementation steps

1. Read ADR-0162, 3785's completion notes and `tasks.rs`' tests of a
   forwarded cancel.
2. The capability in `initialize` (`server.rs:2204`) and in `Process`.
3. `Forward::cancel`, and `Server::cancel` on it.
4. The two places that ask `answers_a_task`: only a call the server can't
   run beside another holds them back.
5. The ADR, the docs, the tests.

## Acceptance criteria

- [ ] With a fake server that says it cancels, a session and two long
      calls there: cancelling one leaves the session and the other call
      working, and no server is dropped.
- [ ] With a fake that doesn't say it, the tests of today pass unchanged:
      the server is dropped.
- [ ] A response to the cancelled id that comes late is read by nobody,
      and the next call's answer is its own.
- [ ] A cancelled `start` still drops the server.
- [ ] While a long call runs there, a skill is answered by that server.
- [ ] A real pair of servers over pipes: a cancelled `playtest` ends its
      host, and the next `step` plays the session's game.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `Process::cancel` over a pipe pair: the line written, a late
  response dropped, false without the capability.
- Server tests with the fake `Workspaces`, as the criteria say.

## Completion notes

*(Filled in by the session that completes the ticket.)*
