---
id: "4534"
title: "A game's host ends when its MCP server dies in the middle of a call, so a killed server leaves no game running"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/lib.rs", "crates/cli/src/mcp/host.rs", "docs/contract.md"]
---

# 4534 — A game's host ends with its server

## Context

Found by the audit of 2026-12-22, by reading the code. Nobody counted
orphans on a machine: step 1 makes one.

The game's tool program (`shuyi mcp-host`) learns that its server is gone
from the end of its stdin. It reads stdin on the thread that plays the game
(`host::serve`, `crates/cli/src/mcp/host.rs:721`), so it learns it only
between calls. An idle host ends at once, as it should. A host in the
middle of a call plays on for nobody: a long `playtest` or `bake` to its
end, and a loop that never ends in the game's code for ever, with a core
and the game's memory.

Nothing else ends it:

- On Unix each host is in a process group of its own (`spawn_grouped`,
  `crates/cli/src/mcp/child.rs:89`), so a signal to the server's group, a
  terminal's Ctrl-C among them, doesn't reach it.
- On Windows only cargo's job object ends a tree (`child.rs:73`). That
  covers a server started by `cargo run`. An installed `shuyi mcp` that is
  killed leaves its `cargo run … mcp-host` running.

**The last time:** 3795 (done) made a cancel end the whole tree and put
"the MCP server itself dying with its children alive" under Out, with no
follow-up. It decided `No ticket` for a neighbour, a forwarded server
killed while busy, because it is rare and the next `start` replaces the
game. What is new here is a call that never ends, and servers that run
without cargo around them.

## Nick input

None.

## Scope

**In:**
- `mcp_host` (`crates/cli/src/lib.rs:487`) reads stdin on a thread of its
  own, which hands the lines to `host::serve`. When stdin ends, that
  thread gives the host 2 seconds, then ends the process
  (`std::process::exit(1)`). A host that is idle, or whose call ends in
  time, returns first and exits as today with its own code.
- `host::serve` keeps its public signature: the thread sits behind a
  `BufRead` made in `lib.rs`.
- The class: every program of ours that serves a parent over stdin.
  `preview-worker` (`lib.rs:509`) reads on its playing thread too: use the
  same helper, unless step 2 finds that its parent always ends it.
- `docs/contract.md` says a cancelled call's outcome is unknown: what it
  wrote may be there. Say the same of a call whose server died, naming
  `bake` and `autobalance` with `apply`, which write files.

**Out (do not do):**
- A program the host started itself (Blender, the voice model): on Unix it
  runs on. Say so in the notes.
- A job object on Windows, or any `unsafe`.
- How the server waits for a game that hangs (4530 does it).
- Starting a released game's server from the installed `shuyi` (3581 does
  it).

**Estimated size:** about 260 lines (code 80, tests 150, docs 30).

## Implementation steps

1. The guard below, seen to fail on today's code.
2. Read `crates/cli/src/preview/server.rs` (`Worker::stop`): the server
   kills its worker when it drops it, not when it is itself killed.
3. The helper: a thread over a new `Stdin` handle (not the `StdinLock`
   passed today), a channel of lines, a `Read` over the channel, and the
   grace after the end. The thread stays blocked in a read while the host
   works, so check that it doesn't hold up a normal exit.
4. `process::exit` runs the C library's exit handlers, which a coverage
   build's profile needs. Check that CI's coverage job still gets one.
5. The docs.

## Acceptance criteria

- [ ] **Guard:** on all three systems, a small host whose tool loops for
      ever and writes its process id is started through `Program::start`.
      Its stdin is closed without killing it, and the process is gone
      within 5 s.
- [ ] A host whose call ends within the grace answers it and exits 0.
- [ ] An idle host exits as fast as today.
- [ ] The same guard over `preview-worker`, or the notes say why it needs
      none.
- [ ] By hand on Windows: a built `shuyi.exe mcp` killed in Task Manager
      during a `playtest` leaves no process of the game's after 5 s.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the reader hands over every line, then the end.
- Integration: the guard. Its small program is built as
  `a_dropped_program_ends_what_cargo_run_started` builds one
  (`crates/cli/src/mcp/child/tests.rs:379`), and calls the engine's
  helper, not a copy.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, a `Guard:` line and a `Follow-ups:` line.)*
