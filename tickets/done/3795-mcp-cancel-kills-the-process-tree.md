---
id: "3795"
title: A cancelled MCP call stops the whole process tree it started, not only cargo
type: bug
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: done
blocked_by: ["3785"]
nick_input: none
completed: 2026-12-13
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

- [x] On Linux, ending the group of a process that started a child
      which sleeps then writes a file means the file is never written
      (the helper's test, with `sh -c "(sleep 1; touch <file>) & wait"`).
- [x] `Program` and `Process` spawn through the helper and end the
      group on drop, in a forwarded server too.
- [x] On Linux, a `stop` on a forwarded server whose host ignores its
      stdin's end ends that host and its game, and the forwarded server
      answers the next call.
- [x] On Windows, dropping a `Program` whose `cargo run` started a
      program ends that program, or the job object is added as the
      Scope says.
- [x] `docs/contract.md` and the book say a cancelled call's outcome is
      unknown.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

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

- `crates/cli/src/mcp/child.rs` has the helper: `spawn_grouped` starts
  a command in a process group of its own on Unix
  (`CommandExt::process_group(0)`) and returns a `Grouped`, the child
  and whether it was waited for. `Grouped::end` runs `kill -s KILL --
  -<pid>` (or `sh`'s own `kill` where there is no `kill` program, and a
  line on stderr if neither runs), then `Child::kill` and `Child::wait`.
  No `unsafe`, no new dependency. On Windows both spawn and kill as
  before.
- Deviation from step 1 (`end_group(child: &mut Child)`), after
  CodeRabbit's review: the group is signalled whenever its first process
  was not yet waited for, ended or not, since its pid, the group's id,
  stays its own until then. A first version checked `try_wait` first and
  so left a group alone whose first process had exited, its children
  running on (`a_group_whose_first_process_ended_is_ended_too`). Every
  wait now goes through `Grouped`, so a group whose first process was
  waited for, and whose number may be another's, is never signalled
  (`a_group_waited_for_is_never_signalled_again`). Its end is seen, for a
  grace, by its stderr closing (`Grouped::end_after`), which reaps
  nothing: it can say why it stopped and exit with its own code, and its
  group is still signalled after
  (`a_grace_keeps_the_exit_code_and_still_ends_the_group`).
  `Program::stopped` and `Process::stopped` end the child that way after
  up to 10 s (`STOPPING`; they waited for it before, and a second was too
  short for a coverage build's profile, merged at exit under a lock: CI's
  `coverage` found a profile cut in half). That grace runs on a thread
  of its own (`Grouped::end_aside`), so a host whose child holds its
  stderr open holds up no other request: the server waits 1 s at most
  for the exit code and the last output, as it did before
  (`a_host_that_stops_is_said_at_once_and_its_child_ended_aside`). A
  server that exits within those 10 s first ends what is still in its
  grace, within 500 ms (what a forwarded server gets to end its own
  hosts), and waits for it (`finish_aside`, as `serve` returns, its input
  ended or its reading or writing failed, so a caller of the public
  `serve` gets it too, and as a `Server` is dropped, for a caller that
  calls it without `serve`; the threads are the process's, as one server
  serves a process;
  `a_server_that_exits_first_ends_what_is_ending_aside`): a host that stopped answering is
  ended with what it started.
- A `Grouped` dropped without being ended ends itself (`Drop`), so no
  path drops one running: one whose thread aside couldn't be made is
  ended where it is.
- A dropped `Program` is ended before its stdin closes: closed first,
  its host starts to exit and write its coverage profile, and the group
  kill, a few milliseconds behind (it runs `kill`), cut that in half
  (CI's `coverage`: a profile with a corrupt header).
- `Program::start` (new, out of `Cargo::launch`, so a test launches a
  `sh` host through the same path) and `Process::start` spawn through
  it; both `Drop`s, and both "started without its pipes" paths, end it
  through `Grouped`. `Process` still gives its server 500 ms to end by
  itself (`end_after`), then signals its group whether it ended or not,
  so a launcher that exits first leaves nothing of its group running; the
  server's hosts, each in its own group, are its to end in that time. A forwarded server's own `Program`s go through the
  same code, so each of its hosts has a group of its own, and a
  forwarded server that ends by itself (its stdin closed) drops its
  server, whose `Program`s end their groups.
- Found while testing: on Unix `cargo run` execs the program (cargo's
  `exec_replace`), so killing cargo's pid did end the game's tool
  program itself. What ran on was what that program started, and a
  forwarded server's hosts (its `mcp-host`s are its children, not the
  server's). The Linux test of a real `cargo run` passes with and
  without the group kill; the `sh` tests fail without it (checked by
  turning the group kill off: they failed, all else passed). They read
  the child's pid and check with `ps` that it ended (a zombie counts
  as ended), beside the file it would write; their paths reach `sh` as
  arguments.
- Windows: `a_dropped_program_ends_what_cargo_run_started` (all
  platforms) builds a small program that writes `started`, then
  `written` after 3 s, launches it through `Cargo`, and drops the host
  once it started: nothing is written. It passes on Windows, as ADR-0159
  §5 says (cargo's job object), so no job object and no ADR were added.
- Deviation: the integration test drives a `Server` over a `Shell`
  launch, not a server forwarded to: a forwarded server is the same
  `Server` code with the same `Program`, and what differs, `Process`,
  only spawns and drops through the same helper.
- Contract and book: `tasks/cancel` ends the host with every process it
  started, and a cancelled call's outcome is unknown (`check` or the
  files say what is there).
- Not covered, as the ticket's **Out** says: the MCP server itself dying
  with its children alive (a terminal's Ctrl-C reaches no process group
  of a host now, and a crash leaves them); a grandchild that calls
  `setsid`; a forwarded server killed while busy past `Process`'s 500 ms
  wait, whose hosts' groups are its own to end (No ticket: it needs a
  server that ignores its stdin's end for half a second while it
  answers, and the next `start` there replaces the game); the processes
  `export`, `bake` and the others start outside the MCP server.

Tests: `cargo test -p shuyi-cli --lib mcp::` on Windows (186) and on
Linux in WSL (191, the `#[cfg(unix)]` ones included).

Guard: `ending_a_group_ends_what_its_process_started`, `a_group_whose_first_process_ended_is_ended_too` and `a_stop_ends_a_host_that_ignores_its_stdins_end_and_what_it_started` (Unix) fail when a spawn of the server's leaves its children behind; both production spawns go through `spawn_grouped` and `end_group`
Behaviour: shuyi-cli: a cancelled or stopped MCP call on Unix now ends every process its host started (the game's tool program's children, a forwarded server's hosts), not only the process the server spawned
Book: `tools-for-agents.md` says a stopped call's outcome is unknown
Skills: none, no schema, template, format or problem code changed
Guides: none, no direction, module or move added
Coordinated: 3781 (both edit docs/contract.md, other paragraphs: its Steps and `verify`, this one Tasks; whoever lands second merges main and keeps both)
Coordinated: 3792 (both edit site/content/learn/book/tools-for-agents.md, other paragraphs: its game `AGENTS.md` one, this one the tasks one; whoever lands second merges main and keeps both)
Coordinated: 3794 (#952; both edit crates/cli/src/mcp.rs, docs/contract.md and the book's tools-for-agents chapter, other lines: its `Expect`, session outputs, the contract's session `expect` and the book's word-cost paragraph; this one `serve`'s end and `main`, the Tasks sentence and the tasks paragraph; whoever lands second merges main and keeps both)
Follow-ups: none
Nick input: none
