---
id: "4504"
title: "The MCP server reads a cancel while any call waits on a game: every such call leaves its loop, and a reply wakes it at once"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/mcp.rs", "crates/cli/src/mcp", "docs/contract.md"]
---

# 4504 — The MCP server never blocks on a game

## Context

Found by the audit of 2026-12-22, by reading the code, not by a run.

`serve_lines` (`crates/cli/src/mcp.rs:1814`) handles one message at a
time, and most calls do their work inside `server.handle`. Only the seven
tools `tasked` names (`mcp.rs:1450`: `start`, `playtest`, `autobalance`,
`verify`, `bake`, `export`, `voice`) leave the loop, and only for a client
that declares tasks or sends a `progressToken` (`answered_later`,
`crates/cli/src/mcp/server.rs:1095`). Every other wait is a `recv()` with
no limit:

- a session tool: `in_session_answer` → `game.call` (`server.rs:2060`) →
  `self.replies.recv()` (`crates/cli/src/mcp/child.rs:470`);
- a one-off such as `run`, `check`, `replay`, `clip`, `compare`, `import`
  or `patch`: `waited` (`server.rs:1716`), its cargo build included;
- a call another workspace's server answers: `forwarded_call`
  (`server.rs:1454`) → `Process::request`, which first waits with
  `ready(true)` for that server's own build (93–254 s, measured in
  ADR-0223).

Meanwhile nothing is read. Two cases:

- An agent writes a loop that never ends in `update` and calls `step`.
  The server never answers. `notifications/cancelled` (`server.rs:658`),
  `ping`, `stop` and a new `start` sit unread behind it. The session is
  dead for as long as the server lives.
- An agent calls `check` in a fresh game, a cold build of minutes, and the
  person stops it. The cancel isn't read, the build runs to its end, and a
  `docs` call beside it waits too.

3795 (done) made a cancel end the whole process tree. It holds only for a
cancel that is read. ADR-0159 §1 left `run`, `check` and `replay` on the
loop because they "play once"; a cold build is the case it missed.

A smaller cost sits in the same loop: replies arrive on another channel
that can't wake `lines.recv_timeout(POLL)`, so a call that did leave the
loop is answered up to 200 ms late (100 ms on average, from the constant,
`mcp.rs:1793`), twice that when forwarded, and an idle server wakes five
times a second.

## Nick input

None.

## Scope

**In:**
- **One loop of events.** Lines of stdin and a wake from the threads that
  read a host's or a forwarded server's stdout arrive on one channel. With
  nothing pending the loop sleeps; with work pending it also looks once a
  second, so a lost wake costs a second and never a hang.
- **Plain calls keep today's order.** Calls from a client that asked for
  no task and sent no `progressToken` go through one queue, one at a time,
  in the order they came, as they are answered today. The queue is what
  waits, not the loop: `notifications/cancelled`, `ping`, the lists, the
  resources, `tasks/get` and `tasks/cancel`, `docs` and `explain` are
  answered at once. This matters: `cargo xtask`'s skill examples write
  `start`, `step` and more in one go and close stdin
  (`crates/xtask/src/script.rs:487`), and a `step` that overtook its
  `start` would answer `SH0002`.
- **A cancel** of a waiting call takes it out of the queue; of the running
  one, drops its host as a task's cancel does. A cancelled session call
  ends the session, and the next session call says so.
- **A `start` that is a task or carries a token**, while a session call is
  in flight, drops that game instead of asking it to `stop`
  (`start_prepared`, `server.rs:1880`; `end_session_elsewhere`, `:1642`
  and `:1655`): a stuck game would never answer.
- **The end of input:** the queue is finished, then the server ends, as
  today for piped lines.
- A host that answers only as it waits (`Link::send` false, `InProcess`)
  stays synchronous, so games' own tests don't change.
- An ADR that amends ADR-0159 §1 and §2 and ADR-0035 §4, and
  `docs/contract.md`'s *Tasks* and *Progress*.

- **Either order with 4582** (cancelling a forwarded call stops that call
  alone): if 4582 is done, drop its test for a long tool, so any forwarded
  one-off is cancelled alone; if not, nothing to do (4582 does it for the
  long tools, and a cancel here stops the whole forwarded server).
- **Either order with 4015** (a one-off answered by the session's warm
  host): if 4015 is done, its one-off calls to the session's host go
  through this queue, since a host answers one request at a time; if not,
  nothing to do (4015 uses the queue when it lands).

**Out (do not do):**
- A time limit for a game that never answers (4530 does it).
- Running several calls at once: cargo's lock would hold them anyway.
- `blender`, `attach` and `changes`, which run in the server itself. Say
  in the completion notes how long each may hold the loop.

**Estimated size:** about 1,100 lines (code 450, tests 520, docs 130).

**Split:** past 1,000 lines, split off the forwarded session tools
(`session_at`) into a new ticket.

## Implementation steps

1. Write the guard below against today's server and see it fail.
2. The events: `enum Event { Line(io::Result<String>), Wake }`. The reader
   threads of `child::Program` and `forward::Process` ring after each
   reply, response or progress line. `child::Cargo` is a public unit
   struct made before `serve` has its channel, so hand the senders over in
   a process-wide list, as `ASIDE` and `HURRY` are kept in `child.rs`:
   every live loop hears each ring, and no public signature changes.
   Check with `cargo xtask api`.
3. The queue in `Server`: raw calls (id, params, protocol), prepared when
   they reach its head, since preparing a `start` stops the game that
   runs. Use `Tasks::answering` for the one in flight, with no token.
4. The session's call in flight: `send` to `self.game`, its reply read in
   `advance`, then `answer_of`, the stamps and the response, in that
   order. A forwarded one the same through `Forward::send` and
   `response`, with `without_run` and `stamp_forwarded`.
5. The two blocking `stop`s; the end of input.
6. Delete the waiting paths only what `send` returns false for still
   needs. The ADR and the docs.

## Acceptance criteria

- [ ] **Guard:** a table test over every `Op` that runs the game and every
      session tool, on both protocols, with no token and a host that never
      replies: a `ping` is answered, and a `notifications/cancelled` drops
      the host. A new op is covered with no edit of the test.
- [ ] After a cancelled `step`, `start` gives a working session.
- [ ] A `start`, a `step` and a `scene` written at once, then the end of
      input, give three good answers in that order.
- [ ] A host that replies after 20 ms is answered on the wake: the test
      sets the fallback look to a minute.
- [ ] An idle server's loop doesn't wake on a timer.
- [ ] `cargo xtask api` shows no break.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Server tests with the `Gate` host and the fake `Workspaces`
  (`crates/cli/src/mcp/server/tests/tasks.rs`): the table, a cancel in the
  queue and in flight, `run`, `frames` and `expect` unchanged.
- `serve` over pipes: the wake, the piped lines, the end of input.
- CI's `mcp-client` job passes unchanged.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, a `Guard:` line and a `Follow-ups:` line.)*
