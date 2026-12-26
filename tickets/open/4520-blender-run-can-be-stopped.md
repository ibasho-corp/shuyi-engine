---
id: "4520"
title: "A Blender script that never ends no longer hangs the MCP server: blender has a time limit, answers as a task and can be cancelled"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract/blender.rs", "crates/cli/src/mcp.rs", "crates/cli/src/mcp/server.rs", "crates/cli/src/mcp/child.rs", "crates/cli/tests/it/blender.rs", "docs/contract.md", "skills/shuyi-import-art/SKILL.md"]
---

# 4520 — A Blender script that never ends no longer hangs the MCP server

## Context

Found by the audit of 2026-12-22, by reading the code; nobody has seen it
happen. `shuyi blender run` (4007, done;
[ADR-0227](../../docs/adr/0227-blender-runs-outside-the-engine.md)) runs a
game's Blender script with `Command::output()`
(`crates/cli/src/contract/blender.rs`, `run`), which waits for ever. The
ADR says nothing about time.

Over MCP that is worse than one stuck call. `Op::Blender` doesn't run the
game, so `Server::prepared` (`crates/cli/src/mcp/server.rs`) answers it
with `dispatch` on the server's own thread, the one that reads each
message (`serve_lines`, `crates/cli/src/mcp.rs`). While Blender runs, the
server answers no ping, no other tool and no cancel. After a script with
an endless loop, the client can only end the server, and the session of
the game it held goes too. Nothing then ends Blender. The scripts are
written by agents, so an endless loop is an ordinary mistake, and a real
render can take minutes.

Two facts decide the shape of the fix:

- Adding `Op::Blender` to `tasked` alone does nothing: `new_task` calls
  `prepared`, which still runs it there and then.
- A task helps only a client that sends a `progressToken` or declared
  tasks. For any other client a long call waits on that thread (`waited`),
  as `playtest` does. So the **time limit** is what protects every client,
  and it comes first.

3795 (done) made a cancelled call end the whole process tree of the
game's tools. `blender` was added two days later and starts its program
outside that code. That is why this ticket's guard covers the class.

## Nick input

None.

## Scope

**In:**
- **A time limit:** `BlenderInput` gains `time: Option<u64>`, in seconds,
  600 unless given, and the command line `--time <seconds>`, as
  `playtest` and `autobalance` name it. Past it, Blender is ended, and the
  answer isn't ok: a problem code of its own, the log so far, and help
  that names `time`. Promised files aren't listed as outputs then: they
  may be half written.
- **Ending it ends its children.** On Unix through its process group,
  with `Grouped` (`crates/cli/src/mcp/child.rs`), moved to a module that
  `contract` can use. On Windows there is no such code today
  (`Grouped::end` kills the one process there), so end the tree with
  `taskkill /T /F /PID <id>`, then `kill()`.
- **A task with progress and cancel:** `Op::Blender` joins the tasked
  tools, wherever that list then lives. The server runs it on a thread of
  its own behind a `Link`: `send` starts the thread, `reply` polls it,
  `progress` gives Blender's last log line. Dropping the link sets a flag
  the run looks at while it waits, and waits for the thread, so a cancel
  or the server's end stops Blender.
- `find` and `version` start Blender once for `--version`, not twice, when
  it was found on `PATH`.

**Out (do not do):**
- Answering other calls while a client without a `progressToken` waits:
  every long tool has that, and it is the protocol's older form.
- Turning rendered frames into a sprite sheet (4008 does it).
- A limit on `playtest`, `bake` or `export`.
- Blender left running when the server is killed from outside on Windows:
  say so in `docs/contract.md`.

The MCP tool list is at 155,412 of its 155,648 bytes
(`TOOLS_LIST_BUDGET`), which only goes down. Keep `time`'s description to
a few words, and shorten another of `blender`'s if it doesn't fit.

## Implementation steps

1. Move `Grouped`, `spawn_grouped` and `kill_group` out of `mcp/child.rs`,
   with no change of behaviour, and add the Windows tree end for this
   caller.
2. `blender.rs`: spawn instead of `output()`. Two threads read the pipes
   into lines, and the wait loop looks at the child, the deadline and the
   stop flag about every 50 ms. After an end, wait for the readers a
   bounded time only: a child that outlived Blender can hold a pipe open.
   Keep the log's order in the answer: standard output, then standard
   error.
3. `progress::report` the last line of the log. It is heard only on the
   thread that runs the tool (`crates/cli/src/progress.rs`), so the wait
   loop reports, not a reader.
4. The new code, its page in `crates/cli/errors`, and `failure`'s order:
   the limit comes before a failed exit.
5. The `Link` in the server, `prepared` handing it out for
   `Op::Blender`, and the tasked list. Its `Reply` carries the answer's
   JSON as `dispatch` gives it.
6. `docs/contract.md` (`blender`, *Tasks*), the skill's *Models from
   Blender*, and an amendment of ADR-0227 §2.

## Acceptance criteria

- [ ] A fake Blender that sleeps, run with `time` 1, answers within 10
      seconds with the new code and the lines it had printed.
- [ ] A program the fake started is gone after the limit, on Linux and on
      Windows.
- [ ] Over MCP with a `progressToken`, while the fake sleeps: a `ping` and
      a `docs` call are answered, the last log line comes as progress, and
      a cancel ends the fake.
- [ ] Over MCP without a token, the call ends at the limit and the next
      call is answered. The session's game started before it still plays.
- [ ] A run that ends in time answers as before (the existing tests pass
      unchanged).
- [ ] **Guard:** a test reads the sources under
      `crates/cli/src/contract/` for calls that wait on another program
      with no limit (`.output()`, `.status()`, `wait_with_output`), and
      fails on one that isn't in its list, where each entry says why it is
      short or whose host ends it. Today's are in `bake`, `changes`,
      `doctor`, `lint`, `paths`, `playtest/history` and `voice`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `parse_args` with `--time`, once and twice; the order of failures.
- Integration: `crates/cli/tests/it/blender.rs`, whose fake gains a sleep
  and a child of its own; the server's task tests
  (`crates/cli/src/mcp/server/tests/tasks.rs`) with a fake that sleeps.
- CI's `blender` job runs the real Blender through the new wait.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.)*
