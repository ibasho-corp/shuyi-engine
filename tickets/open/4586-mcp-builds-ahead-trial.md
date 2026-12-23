---
id: "4586"
title: "Try it and measure: the MCP server builds the game while the agent writes, so `start` waits only for the rest of the build"
type: research
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["3414", "4512"]
nick_input: none
completed:
---

# 4586 — Try it: the MCP server builds the game ahead

## Context

Found by the audit of 2026-12-22, by two auditors.

Cargo starts only when the agent calls a tool. `start_prepared`
(`crates/cli/src/mcp/server.rs:1857`) launches `cargo run … mcp-host` at
that moment, so the build shares no time with the agent's own writing
before it.

What a build costs, from `docs/research/2905-code-reload.md` (Nick's PC,
under load): 7.4 to 11.0 s to rebuild the tool program after a rules edit,
and about 1.0 s for it to start, load and answer. The tool program's quiet
rebuild was never measured.

What it could save is unknown, and there are reasons to doubt it:

- An agent often runs `cargo check`, `clippy` or `cargo test` after an
  edit, or its harness does it by a hook. They take the same lock on the
  target folder, so a build in the background may make them slower.
- Half-written edits start builds that are thrown away.
- Many sessions share Nick's PC, and links are what runs it out of memory.
- The one recorded smoke run (`evals/smoke/91fefa9b.md`) made no MCP call
  at all, so it says nothing about the time between an edit and `start`.

So this ticket is a trial with a number that ends it. 3414's
`Fingerprint` says when the code changed. 4512 lets a build run while the
old game still answers.

## Nick input

None.

## Scope

**In:**
- **Measure first, no code.** From recorded MCP sessions (the eval runs, or
  three agent sessions on a `shuyi new --template grid` game with the
  server's log on), take for each code edit: the time from the last write
  to the next `start`, the time `start` then took, and which other cargo
  commands ran between.
- **Stop there** when the median idle time is under 3 s, or when more than
  half of the edits have another cargo command of the agent's before
  `start`. Write that down and close the ticket.
- **Else a trial**, off by default behind an environment variable
  (`SHUYI_BUILD_AHEAD=1`):
  - `crates/cli/src/mcp/ahead.rs` owns at most one `cargo build` made from
    `GameProgram::cargo_build_args` (`crates/cli/src/project.rs:402`), in a
    group of its own (`spawn_grouped`).
  - A thread reads 3414's fingerprint about once a second, only after the
    session called `start` on that project. When it changed and then held
    still for 500 ms, the build starts. A newer change ends it and starts
    again.
  - `start` waits for a build that runs, then launches as today.
  - It never replaces the running game, and changes no answer. A failed
    build is kept for `start`, which builds again and says why itself.
- **Compare** the same recorded edits with it on and off: the seconds
  inside `start`, the seconds inside the agent's other cargo commands, and
  the builds thrown away.
- A report, `docs/research/<this ticket's id>-mcp-builds-ahead.md`, with
  the numbers and one of three answers: on by default, opt-in, or removed.

**Out (do not do):**
- A second host kept ready. 4015 keeps a warm host, and there should be
  one kept host, not two.
- Swapping the game under the agent, or replaying it: 3726.
- Building before the first `start` of a session, or after `new`: a
  session that calls no game tool must cost no build.

## Implementation steps

1. Take the measurement and apply the stop rule.
2. `ahead.rs` with its own small trait for the spawner, so a fake can play
   it. Hook its wait into `Cargo::launch` (`crates/cli/src/mcp/child.rs:56`).
3. Run the comparison on Nick's PC when it is quiet, and in CI on Linux.
4. The report, and the change it asks for: the default, a line in
   `docs/contract.md`, or the code taken out again. An ADR if it stays
   (it amends ADR-0159, which says the long tools run as tasks).

## Acceptance criteria

- [ ] The report gives the idle times, how many edits they come from, and
      the stop rule's result.
- [ ] If the trial ran: the seconds inside `start` with and without it,
      and the same for the agent's other cargo commands, over the same
      edits. It stays only if the wait at `start` halves and the other
      commands get no slower in total.
- [ ] If it stays: a test with a fake spawner shows an edit, a pause and a
      `start` make one build, begun before `start`; two edits 100 ms apart
      make one; with the variable off there is none.
- [ ] If it stays: the server ends its build when it ends (the test counts
      the children left).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit, only if the trial's code stays: the spawner tests above, and the
  settle time with a fake clock.

## Completion notes

*(Filled in by the session that completes the ticket.)*
