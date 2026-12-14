---
id: "3795"
title: A cancelled MCP call stops the whole process tree it started, not only cargo
type: bug
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["3785"]
nick_input: none
completed:
---

# 3795 — A cancelled MCP call stops its whole process tree

## Context

3436 made the MCP server's long tools tasks that `tasks/cancel` stops:
"a cancel drops the host: `cargo` is killed" (its completion notes).
ADR-0159 §5 adds that on Windows cargo's job object takes its `rustc`
and the game with it. On Unix nothing does: the kill reaches the direct
child only. The host of a game's tools is `cargo run … mcp-host`
(`crates/cli/src/mcp/child.rs`, `Program`'s `Drop`), and a project's
own server is `cargo shuyi mcp` or the entry's command
(`crates/cli/src/mcp/forward.rs`, `Process`'s `Drop`). Both call
`Child::kill` on the process they spawned. Cargo doesn't pass a kill on
to the program it runs, so the game's tool program (or the forwarded
server and its own host) runs on: a `bake` can still write its pack, an
`autobalance` with `apply` its stage, and nobody hears the answer.

3785 (CodeRabbit on #935) made more calls reach this path: a long
tool's call answered later, stopped by `notifications/cancelled`,
cancels as a task does, and a forwarded one stops its server. 3436's
fix didn't hold because it killed one process of a tree, and no test
looked past the first.

## Nick input

None.

## Scope

**In:**
- On Unix, every process the MCP server spawns for a game runs in a
  process group of its own, and dropping it ends the group. Both are
  safe code with no new dependency: `std::os::unix::process::CommandExt::process_group(0)`
  at spawn, and `kill -KILL -<pid>` run as a command (the group's id is
  the child's pid) before `Child::kill` and `Child::wait`. No `unsafe`:
  ADR-0002 §9 and ADR-0021 §6 keep it to the platform crates.
- One helper does it, in `crates/cli/src/mcp/child.rs` (`forward.rs`
  already uses `child::keep_tail`): a spawn that sets the group, and an
  end that kills the group then the child. The two production spawns,
  `Program` (`child.rs`, `Cargo::launch`) and `Process`
  (`forward.rs`, `Process::start`), go through it; their `Drop`s end
  the group. `Process`'s 500 ms wait for the server to end by itself
  stays before the kill.
- **Every host has a group of its own, in a forwarded server too.** A
  `Program` the server drops (a cancel here, a `stop` or a second
  `start` in a forwarded server that runs on) ends its own tree, the
  `mcp-host` and its game, whether or not the host reads its stdin's
  end. A forwarded server that ends by itself (its stdin closed, within
  `Process`'s 500 ms wait) drops its `Program`s, which end theirs.
- Windows: a test shows that dropping a `Program` whose real `cargo run`
  started a program ends that program (ADR-0159 §5's claim). If it
  doesn't, the job object goes in a `sys` module of a platform crate as
  ADR-0021 §6 says, with an ADR (the `write-adr` skill).
- `docs/contract.md` (*The MCP server*, **Tasks**, beside the
  `tasks/cancel` sentence) and the book's *Tools for agents*
  (`site/content/learn/book/tools-for-agents.md`, where it says a task
  can be stopped): a cancelled call's writes may have happened before it
  stopped; its outcome is unknown, and `check` or the files say what is
  there.

**Out (do not do):**
- Changing what a cancel stops (one request or a server): ADR-0159 and
  3785's notes settle it.
- The MCP server itself dying with its children alive (a terminal's
  Ctrl-C, a crash): a process group no longer gets the terminal's
  signal; say so in the completion notes.
- A grandchild that calls `setsid` and leaves the group.
- A forwarded server killed while busy past `Process`'s 500 ms wait:
  its hosts' groups are its to end, and a killed server can't. No
  ticket: it needs a server that ignores its stdin closing for half a
  second while it answers a call, and the next `start` there replaces
  the game; the completion notes say so.
- The processes `export`, `bake` and the other tools start themselves
  outside the MCP server.

## Implementation steps

1. The helper in `child.rs`: `fn spawn_grouped(command: &mut Command)
   -> io::Result<Child>` and `fn end_group(child: &mut Child)`, the
   group parts under `#[cfg(unix)]` (on Windows they spawn and kill as
   today).
2. `Cargo::launch` and `Process::start` spawn through it; `Program`'s
   and `Process`'s `Drop` call `end_group`.
3. The contract's and the book's words (Scope).

`Program` is private; `Process` is public but only its `Drop` changes,
so no `Breaking:` line is expected (CI's `api` job checks).

## Acceptance criteria

- [ ] On Linux, ending the group of a process that started a child
      which sleeps then writes a file means the file is never written
      (the helper's test, with `sh -c "(sleep 1; touch <file>) & wait"`).
- [ ] `Program` and `Process` spawn through the helper and end the
      group on drop, in a forwarded server too.
- [ ] On Linux, a `stop` on a forwarded server whose host ignores its
      stdin's end ends that host and its game, and the forwarded server
      answers the next call.
- [ ] On Windows, dropping a `Program` whose `cargo run` started a
      program ends that program, or the job object is added as the
      Scope says.
- [ ] `docs/contract.md` and the book say a cancelled call's outcome is
      unknown.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the helper's group end on Unix (the guard: it fails for a
  process the server starts that leaves its children behind, since both
  spawns go through it).
- Integration, on Linux: a server whose `Launch` spawns, through the
  helper, a fake host (`sh -c`) that ignores its stdin's end and starts
  a child writing a file after a delay; a `stop` before the delay leaves
  no file, and the server answers the next call.
- Integration: on Windows, a `Program` over a real `cargo run` of a
  small program that writes a file after a delay, dropped before it.

## Completion notes
