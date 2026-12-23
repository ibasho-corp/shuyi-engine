---
id: "4279"
title: "Find out whether all cargo builds on one machine can share one limit on compilers, so parallel worktrees stop running it out of memory"
type: research
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4279 — Find out whether all cargo builds on one machine can share one limit on compilers

## Context

From the audit of 2026-12-22. Nick works in many worktrees at once. Each
cargo starts up to one rustc per hardware thread, 24 on his machine, and
knows nothing of the others: three builds can start 72. Nothing in this
repository or in his cargo home sets `jobs`.

It has cost work, by the tickets' own notes:

- 3980: a test run at the default 24 jobs "ran the machine out of memory
  in rustc".
- 3978: the commit charge was at its limit, 73.8 of 82.2 GB.
- 3512: only `CARGO_BUILD_JOBS=1` got a build through.
- 3511, 3791 and 3955 fell back to a low `-j`, or lost a test.

A rustc killed for lack of memory can also leave files behind that make
later builds fail with false type errors.

A fixed lower `jobs` slows a lone build and still doesn't limit ten of
them. Cargo has a mechanism that could: it takes a jobserver from its
environment (`CARGO_MAKEFLAGS` or `MAKEFLAGS`), and on Windows
`--jobserver-auth=<name>` names a semaphore that any process may open.
That is from the documentation of the `jobserver` crate and of GNU make.
Nobody has tried it here.

Two limits to know beforehand. A slot pool counts compilers, not memory:
24 large ones can still be too many, so the trial must find the number
that keeps the memory safe. And the total work stays the same: the gain
is fewer failed builds and a machine that answers, maybe not a shorter
wall time.

## Nick input

None.

## Scope

**In:**
- A trial of at most one day of work, on Nick's machine, with the
  agents' hooks quiet, as they were most of the load on 2026-12-22.
- **A shared semaphore.** A small program, kept in the scratchpad, that
  creates a named semaphore with N slots and holds it open, and
  `CARGO_MAKEFLAGS=--jobserver-auth=<name>` in the builds' environment.
- **A look at `mbx`**, a build cache with a scheduler for the whole
  machine, by reading alone first: its license, whether it sends anything
  anywhere, whether it works on Windows GNU. Its pages, read on
  2026-12-22, list MIT, limit its memory-pressure control to Linux and
  macOS, and set `CARGO_INCREMENTAL=0`. Stop there if one of the three
  fails: no telemetry is a standing rule.
- An ADR with the numbers and the verdict, and a ticket to build it if it
  holds.

**Out (do not do):**
- Anything a game or CI gets. This is for a developer's machine.
- Building the tool in this ticket. Where it would live (this repository's
  scripts, or Shuyi Crew, which starts the parallel workers) is part of
  the verdict.
- Changing Nick's environment for good, or any harness's settings.
- Making the hooks cheaper (3962 does it).

## Implementation steps

1. **Ten minutes that can end it:** one cargo with the variable set and
   N = 2, in a scratch workspace of 20 independent crates. Count the
   rustc processes at once. Then with no semaphore of that name: does
   cargo fall back to its own pool, warn, or fail? And with `-j 8` beside
   the variable?
2. The baseline: three worktrees, each cold in a target folder of its own,
   `cargo build --bin shuyi` started together. The time to the first and
   to the last build's end, the peak commit charge
   (`Get-Counter '\Memory\Committed Bytes'`, once a second) and the most
   rustc processes at once. Three runs. Start with free memory, and stop
   at 90 % of the limit.
3. The same with one pool of N = 24, 16 and 12.
4. **The main risk:** a cargo or rustc that is killed may keep its slot
   for good, so the pool shrinks. Kill a cargo in the middle of a build
   ten times, then read the free slots. If they are lost, try the holder
   refilling the pool when no compiler runs.
5. Check that a build slows down and never hangs with every slot taken:
   each cargo is said to keep one slot of its own.
6. The ADR: the table, the verdict, where it would live, what starts the
   holder and what happens when it isn't running.

## Acceptance criteria

- [ ] The ADR has step 1's answers, step 2's and 3's table and step 4's
      count, with the machine and the date.
- [ ] It says yes or no by this rule: yes only if one N lowers the peak
      commit charge by at least a quarter, makes the last build end at
      most 10 % later, and loses no slot that isn't given back.
- [ ] On a yes, a ticket exists for the tool, with its home, its fallback
      and its tests. On a no, the ADR says what would change the answer.
- [ ] Nothing of the trial stays on the machine: no variable, no service,
      no program (said in the notes).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] `gates --fast` passes locally.

## Tests required

- None in the repository: the trial's scripts are not committed.

## Completion notes

*(Filled in by the session that completes the ticket.)*
