---
id: "4070"
title: "A game that panics under run, scene, clip or compare still answers: one document with the panic's message and place, the frame it stopped on and what it saw, and exit code 1"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract", "docs/contract.md"]
---

# 4070 — A game that panics under run, scene, clip or compare still answers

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

The catch exists. `replay::caught`
(`crates/cli/src/contract/replay.rs:262`) keeps a panic's message and
its place without printing it. `replay` uses it for each step, and
`verify` for each scenario and the ship bar (`verify.rs:487`,
`verify/ship.rs:317`).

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
- `docs/contract.md` and the code's page in `crates/cli/errors/`.
- **Either order with 3479:** if 3479 is done, its `monkey` uses this
  catch and code for its `panic` finding, and joins the test below; if
  not, nothing to do (3479 does that when it lands).

- **Either order with 4078** (a panic in the rules under `replay`,
  `playtest` and `autobalance`): if 4078 is done, the test below runs
  those too; if not, it places them as 4078's, and 4078 makes them part of
  the test.

**Out (do not do):**
- The MCP session's tools (`start`, `step`): a panic there ends the
  session with `SH3005`, as today.
- Crash reports of shipped builds, and 3060's debug ones.

**Estimated size:** about 350 lines (code 130, tests 170, docs 50).

## Implementation steps

1. Put the catch where a session is started and played, so an operation
   gets it by playing at all. `played` in `run.rs` is one such place.
2. Give the panic its code, its page and its exit code.
3. Use it in `clip`, `compare` and `frame-png`.
4. The test over the list of operations, then the docs.

## Acceptance criteria

- [ ] `run --json` on a toy game that panics on frame 5 prints one JSON
  document with `ok: false`, the new code, the message, the file and
  line and frame 5, and exits 1.
- [ ] `scene`, `clip`, `compare` and `frame-png` on the same toy exit 1
  and name the message and the place.
- [ ] The hook's own "thread panicked" text isn't printed on stdout.
- [ ] Guard: one test goes over `Op::ALL` with a `match` with no
  wildcard arm that says which operations play a game, and runs each of
  those on the panicking toy. A new operation fails to compile until it
  is placed.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration: the test over `Op::ALL`; the exit code and stdout of the
  binary for `run --json`.
- Unit: a second panic while the answer is read gives the limit.

## Completion notes

*(Filled in by the session that completes the ticket.)*
