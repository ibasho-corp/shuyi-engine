---
id: "4070"
title: "A game that panics under run, scene, clip, compare or an MCP session's tools still answers: the panic's message and place, the frame it stopped on and what it saw, and the session can be reset"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract", "crates/cli/src/mcp", "docs/contract.md"]
---

# 4070 — A game that panics under a one-off play or a session still answers

## Context

Found by the audit of 2026-12-21. A panic in the game is the most
common thing an agent's `run` meets, and it is the one case where the
contract gives no answer.

- `run` and `scene` start the game and play it with no catch: the
  session, `session.play` and `session.idle`
  (`crates/cli/src/contract/run.rs:216-244`). `clip` and `compare` do
  the same (`crates/cli/src/contract/clip.rs:471`, `:601`), and so does
  the command `frame-png`.
- A panic ends the process: with `--json` nothing is printed on stdout,
  and Rust's exit code is 101. `docs/contract.md` promises one JSON
  document and an exit code from 0 to 3 (lines 1588-1591).
- Over MCP the tool program dies too, and the server answers `SH3005`,
  "the game's tool program didn't build, or stopped", with the tail of
  its output.
- The MCP session is the loop agents are told to use, and it is no
  better. `Host::call` has no catch (`crates/cli/src/mcp/host.rs:125`), so
  a panic in a `step` ends the program, and the server drops the game
  (`crates/cli/src/mcp/server.rs:2068`). The message and the place are in
  the output's tail. The frame, the log, the events and the live game are
  lost.

The catch exists. `replay::caught`
(`crates/cli/src/contract/replay.rs:262`) keeps a panic's message and
its place without printing it. `replay` uses it for each step, and
`verify` for each scenario and the ship bar (`verify.rs:487`,
`verify/ship.rs:317`).

Amended 2026-12-22 (audit): the MCP session's tools catch a panic too, and
`reset` starts the game again in the same program. The answer's log also
depends on whether 4606 has landed.

**The last time:** `replay` and `verify` each got the catch when they
were written. No ticket gave it to the operations as a class, so each
new one could miss it. This was read in the code. The panic itself
wasn't run.

## Nick input

None.

## Scope

**In:**
- `run`, `scene`, `clip` and `compare` play under `replay::caught`: the
  start, the script, the idle frames and the reading of the answer.
- A panic answers `ok: false` with a problem code of its own (the first
  free `SH3nnn`), and an error holding the panic's message, its file and
  line, and the frame it stopped on. The exit code is 1.
- `run` and `scene` also answer what was seen until then, as a `result`
  (screens, events, log), when it can be read. Reading it after a panic
  may panic again: then `limits` says so.
- `frame-png` has no `--json`. It prints the same error as text and
  exits 1.
- MCP's one-off tools answer the same, since the host calls the same
  functions. `SH3005` stays for a program that didn't build or was
  killed.
- **The session's tools.** `Host::call` runs `start`, `reset`, `step`,
  `scene`, `events`, `perf` and `frame_png` under the same catch, and a
  panic answers the same code and error. For `step`, the `result` holds
  what was seen until then, when it can be read, as for `run`.
  - `Live` is then marked broken: the unwind may have left its state half
    changed, so nothing plays on. Each session tool but `reset`, `start`
    and `stop` answers the same code and says to call `reset`.
  - `reset` starts the game again in the same program, from the options or
    the session record `Live` keeps. That is for looking at the same build
    again: a fix to the game's code still needs `start`, which builds.
  - A panic in `start` leaves no game, as a failed `start` does today; one
    in `reset` leaves the session broken.
- `docs/contract.md` and the code's page in `crates/cli/errors/`.
- **Either order with 3479:** if 3479 is done, its `monkey` uses this
  catch and code for its `panic` finding, and joins the test below; if
  not, nothing to do (3479 does that when it lands).

- **Either order with 4078** (a panic in the rules under `replay`,
  `playtest` and `autobalance`): if 4078 is done, the test below runs
  those too; if not, it places them as 4078's, and 4078 makes them part of
  the test.
- **Either order with 4606** (the crashing frame's log lines are kept): if
  4606 is done, call `App::keep_waiting_log` after the caught panic, before
  reading the `log` of the answer; if not, the answer's log lacks the lines
  of the frame that panicked, since `App::end` never took them
  (`crates/platform/src/app.rs:1006`): say so in `limits`, and 4606 adds
  the call.

**Out (do not do):**
- A step that never ends: the server waits for the host's reply while a
  session tool runs, so no progress note reaches the client.
- A session attached to a running build (`start` with `link`).
- Crash reports of shipped builds, and 3060's debug ones.

**Estimated size:** about 550 lines (code 210, tests 270, docs 70).

## Implementation steps

1. Put the catch where a session is started and played, so an operation
   gets it by playing at all. `played` in `run.rs` is one such place.
2. Give the panic its code, its page and its exit code.
3. Use it in `clip`, `compare` and `frame-png`.
4. `mcp/host.rs`: the catch around the session's tools, and `Live`'s
   broken mark. The server needs no change to keep the game, since the
   host now replies.
5. The test over the list of operations, then the docs: also
   `docs/contract.md`'s paragraph on a program that stops, in the
   session's part.

## Acceptance criteria

- [ ] `run --json` on a toy game that panics on frame 5 prints one JSON
  document with `ok: false`, the new code, the message, the file and
  line and frame 5, and exits 1.
- [ ] `scene`, `clip`, `compare` and `frame-png` on the same toy exit 1
  and name the message and the place.
- [ ] The hook's own "thread panicked" text isn't printed on stdout.
- [ ] In a session, a `step` that panics answers the new code, the
  message, the place, the frame and the log so far. The next `step` and
  `scene` answer the same code and name `reset`. `reset` then `step` plays,
  with one launch of the tool program in all.
- [ ] Guard: one test goes over `Op::ALL` and `Op::SESSION` with a `match`
  with no wildcard arm that says which operations play a game, and runs
  each of those on the panicking toy. A new operation fails to compile
  until it is placed.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration: the test over the operations; the exit code and stdout of
  the binary for `run --json`; a session's panic and `reset`, with the
  contract's fake game (`panics` and `start_panics`,
  `crates/cli/src/contract/fake.rs`).
- Unit: a second panic while the answer is read gives the limit.

## Completion notes

*(Filled in by the session that completes the ticket.)*
