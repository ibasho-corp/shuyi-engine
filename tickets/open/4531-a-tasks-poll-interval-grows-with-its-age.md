---
id: "4531"
title: "An MCP task is polled soon at first and less often as it runs, so a two-second verify isn't read ten seconds later"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/mcp/tasks.rs", "crates/cli/src/mcp/server.rs", "docs/contract.md"]
---

# 4531 — A task's poll interval grows with its age

## Context

Found three times over by the audit of 2026-12-22.

A long tool's call from a client with MCP's tasks extension answers a task,
and the client polls it at the `pollIntervalMs` the server names. That is a
constant: 2,000 ms for `start`, 10,000 ms for every other
(`crates/cli/src/mcp/tasks.rs:36-42`, used at `:309-313`). ADR-0159 §3 gives
the reason: the others "run for minutes".

That stopped being true. `verify` joined the list later (3475) and plays a
handful of short headless runs, and a `playtest` of a few tries ends in
seconds. By the constants, a `verify` that ends after 1.5 s is read at
10 s, and a `start` with nothing to rebuild that ends after 1.1 s at 2 s.
`tasks/get` itself looks for the reply first (`Server::of_task` calls
`advance`), so only the client's interval delays the answer.

Second, a call that has already ended when it is answered (a wrong
argument, a project with no game program, `Prepared::Answered`,
`crates/cli/src/mcp/server.rs:1146`) is still answered as a task, with no
result in it, so the client polls once more to read an error.

What isn't known: nobody has watched a real client. ADR-0159 quotes Claude
Code's docs (it polls at `pollIntervalMs`, held to 250–30,000 ms). The
manual check was struck in 3436 and in 3440. Whether it reads the interval
again from each `tasks/get`, or keeps the first, decides the numbers here.
The engine's own check client reads it each time
(`tools/mcp-check/check.py:178`).

## Nick input

None.

## Scope

**In:**
- **First, watch a client.** Log the time of each `tasks/get` a Claude
  Code session sends for a `verify` and a warm `start`. Write in the notes
  whether it takes a task at all, when it first polls, and whether a
  changed interval is followed. If it takes no task here, stop and write
  that: the rest gains nothing.
- **The interval grows:** a quarter of the time the task has run, held to
  250–10,000 ms, for every tool. The two constants go. A result is then
  read at most a quarter of its run time late, or 250 ms.
- If the client keeps the first interval, the least is 1,000 ms instead,
  and the ADR says why.
- **A call that has ended is answered as itself:** `of_stateless` answers
  the ordinary `complete` result when the task it made isn't working.
- A small ADR that amends ADR-0159 §1 and §3 (an accepted ADR isn't
  edited), and the `pollIntervalMs` sentence of `docs/contract.md`'s
  *Tasks*.

**Out (do not do):**
- Holding a call for a few seconds before answering a task. With the
  growing interval it would save at most the first 250 ms.
- How soon the server itself sees a reply (4504 does it).
- The list of the tools that are tasks in `docs/contract.md` (3427 does
  it).

**Estimated size:** about 180 lines (code 40, tests 80, docs 60).

## Implementation steps

1. The client's log, before any code. A line on stderr with the time of
   each `tasks/get` is enough, and is not kept.
2. Measure the baseline in that client: a warm `start` and a `verify` of
   Hello, Grid, 5 runs each, from the call to the answer read.
3. `Tasks::json` takes `now`, as `detailed` does, and gives the interval
   from `now` and `created`. `task_call` passes `(self.now)()`.
4. The direct answer for an ended call.
5. The asserted values: `tasks/tests.rs:55` and `:68`,
   `server/tests/tasks.rs:158`, `:256` and `:618`; the tests of a task that
   ended at once.
6. Measure again; the ADR and the docs.

## Acceptance criteria

- [ ] The notes hold what the client did in step 1, with its version.
- [ ] **Guard:** a table test of the interval at 0 s, 1 s, 2 s, 40 s and
      1 h gives 250, 250, 500, 10,000 and 10,000 ms.
- [ ] A `verify` with a wrong argument from a client with tasks answers its
      error result, with no task.
- [ ] A `verify` that takes about 1.5 s is read within 2 s (10 s by
      today's constant), measured in the client.
- [ ] A build of 120 s is polled at most 60 times, today's count for
      `start` (120 / 2). By arithmetic it is about 29: 4 in the first
      second, about 17 while the interval grows to 10 s at 40 s, then 8.
- [ ] CI's `mcp-client` job still sees `start` as a task polled to
      `completed`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the table; an ended task's interval stays in the bounds.
- Server: a call answered at once, with and without the extension.

## Completion notes

*(Filled in by the session that completes the ticket.)*
