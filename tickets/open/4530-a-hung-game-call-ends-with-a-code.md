---
id: "4530"
title: "An MCP call on a game that stopped making progress ends at a limit, with a problem code and the last frame it reached"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["4504"]
nick_input: none
completed:
touches: ["crates/cli/src/mcp", "crates/cli/src/contract/session.rs", "crates/cli/src/progress.rs", "crates/cli/errors"]
---

# 4530 — A hung game call ends with a code

## Context

Found by the audit of 2026-12-22, by reading the code.

An agent writes a loop that never ends in a screen's `update` and calls
`step`. The host never replies, and nothing in the server ends the wait
(`Program::call`'s `recv()`, `crates/cli/src/mcp/child.rs:470`). The blocker
makes such a call cancellable, but a client has to know to cancel it. One
that doesn't waits as long as its own time limit, then learns only that the
tool timed out: not that its game hangs, nor on which frame.

The server can't tell a hung game from a slow one today: only `playtest`,
`autobalance`, `verify`, `bake` and `export` say how far they have got
(`crates/cli/src/progress.rs`). A long `step` says nothing.

The same limit ends the wait at the end of input. A server whose client
went away finishes the calls it was given, so a hung one would keep it, and
the game, alive.

This is the first ticket for the class: no earlier fix is known.

## Nick input

None.

## Scope

**In:**
- **A playing session says where it is.** `Headless` (its `play`, `idle`
  and `play_record`) reports a step such as `frame 1200` with
  `progress::report`, at most once a second. The clock is the tool's, read
  in `shuyi-cli` only: no simulation reads it (`AGENTS.md` rule 5). On the
  command line nobody listens, so it costs one comparison a frame.
- **`Link` says how long it has been quiet:** a new method with a default
  of none, `quiet(&self) -> Option<Duration>`. `Program` answers the time
  since the latest of the request sent, the build finished and the last
  progress line. A build never counts, and neither does the game's own
  printing, or a loop that prints would never be ended.
- **The limits:** 120 s for a session tool, 600 s for `run`, `scene`,
  `check`, `replay`, `clip`, `compare`, `import` and `patch`. The
  environment variable `SHUYI_MCP_QUIET` sets another number of seconds
  for both, and 0 turns them off, for a person with a debugger on the
  game.
- **Past the limit** the host is ended as a cancel ends it, and the call
  answers a new problem code (the first free `SH30xx`, `SH3028` today):
  the game gave no sign for that long, the last step it reported, the last
  frame the session answered, and the last lines of its stderr. A session
  tool's session is over, and the answer says to call `start` after the
  fix.
- `crates/cli/errors/SH3028.md`: what it means, how to find the loop (the
  frame, `run` with fewer frames), the variable.

**Out (do not do):**
- `playtest`, `autobalance`, `verify`, `bake`, `export` and `voice`: they
  may be silent for long. An endless try in the first two is 4078's (4078
  does it).
- A panic: it already ends the host (4070 does the rest).
- Saying where in the code the game hangs.
- A game attached over the link: its answers have limits already
  (`crates/cli/src/contract/attach.rs`, `ANSWER`).

**Estimated size:** about 450 lines (code 180, tests 200, docs 70).

## Implementation steps

1. Read what the blocker made of `advance` and its once-a-second look:
   the limit is checked there.
2. The report in `Headless`: a small helper in `progress.rs` that keeps
   the time of the last report, called for each frame
   (`Script::try_play_each` hands every scripted frame over).
3. `Watched` (`child.rs:302`) keeps when it last heard; `Link::quiet`.
4. The limit per op, as one function beside `tasked` with an exhaustive
   `match`, so a new op has to choose.
5. The code, its page, the row in `crates/cli/src/contract/codes.rs`, and
   `docs/contract.md`'s *The MCP server*.

## Acceptance criteria

- [ ] **Guard:** with a fake host whose reply never comes and a limit of
      50 ms, a table test over the ops with a limit gets the new code for
      each, and the next `start` works.
- [ ] A host that reports progress every 20 ms for a second under a 50 ms
      limit is not ended.
- [ ] A host that only prints, with no progress line, is ended.
- [ ] A build longer than the limit is not ended.
- [ ] The answer names the last frame reported.
- [ ] After the end of input, a server with a hung call exits within the
      limit and leaves no host.
- [ ] A `step` of 100,000 frames of Hello, Grid takes no longer than
      before within the noise of 5 runs, written in the notes.
- [ ] `shuyi explain SH3028` prints its page.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `quiet` over a build, a progress line and printing; the variable's
  values (a number, 0, nonsense).
- Integration: a small tool program whose `step` loops for ever, driven
  through the server with a short limit, on all three systems.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, a `Guard:` line and a `Follow-ups:` line.)*
