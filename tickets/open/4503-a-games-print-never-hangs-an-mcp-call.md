---
id: "4503"
title: "A game that prints to stdout never hangs or loses an MCP call: no lock on stdout is held while the game runs, and a reply starts its own line"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/lib.rs", "crates/cli/src/mcp", "crates/cli/src/preview"]
---

# 4503 — A game's print never hangs an MCP call

## Context

Found by the audit of 2026-12-22, by reading the code. Nothing was run:
step 1 shows each case fail first.

The MCP server talks to a game's tool program (`shuyi mcp-host`) over the
program's stdin and stdout. A reply is a line that starts with a mark
(`REPLY`, `crates/cli/src/mcp/host.rs:42`), and any other line is meant to
be the game's own printing. Three things break that, and a `println!` left
in a game's rules, the most common way to debug, meets the first.

1. **A deadlock.** `mcp_host` passes `std::io::stdout().lock()` to
   `host::serve` (`crates/cli/src/lib.rs:495-500`), which keeps the lock
   for the life of the process. `playtest` and `autobalance` play every
   try on threads of `pool::run_until`, even with one thread
   (`crates/cli/src/pool.rs:63-83`). Rust's stdout lock is re-entrant only
   on the thread that holds it, so the first `println!` on a worker blocks
   for good, and the main thread waits in `ends.iter()`. The call never
   ends. The same `playtest` from the command line works, since nothing
   holds the lock there, which makes the cause hard to guess.
2. **A lost reply.** `print!(".")` with no newline leaves its text in the
   line, and the host then writes `.shuyi-mcp-reply {…}`. `read_replies`
   looks for the mark at the line's start (`crates/cli/src/mcp/child.rs:290`),
   takes the line for printing, and `Program::call` waits in `recv()` with
   no time limit (`child.rs:470`). This hits `step` and `scene` too, and
   there the whole server blocks. The preview's reader has the same test
   (`crates/cli/src/preview/server.rs:148`); its deadline ends the session
   with "the game took longer than …", which is false.
3. **A line that isn't UTF-8.** `from.lines()` gives an error, the loop
   breaks (`child.rs:287-288`), and a healthy host is reported as "stopped
   before it answered" and ended. The preview reads bytes and is fine.

`preview_worker` holds the same lock (`lib.rs:513`). Its actions run on
the main thread, so it deadlocks only for a game that prints from a thread
of its own. `mcp::main` holds one too (`crates/cli/src/mcp.rs:1740`), in a
process that runs no game.

No earlier ticket fixed this. The one test of the reader,
`only_the_marked_lines_are_replies` (`crates/cli/src/mcp/child/tests.rs:111`),
covers whole printed lines only.

## Nick input

None.

## Scope

**In:**
- No process of ours holds stdout's lock while it serves: `mcp-host`,
  `preview-worker` and `mcp` pass `std::io::stdout()` itself. `Stdout` is
  `Write + 'static`, and one `writeln!` on it still locks for its whole
  line, so two threads can't mix inside a reply.
- A reply and a progress line are written in one call as a newline, the
  mark, the JSON and a newline. An older server reads it as today: its
  reader ignores an empty line (`Watched::read`, `child.rs:329`).
- One small module holds both sides of a marked line, the writer and a
  reader that takes bytes up to a newline and reads them as text with the
  bad bytes replaced. `mcp/host.rs`, `mcp/child.rs`, `preview/worker.rs`
  and `preview/server.rs` use it. The preview keeps its two size limits
  (`MAX_REPLY`, `MAX_LINE`).

**Out (do not do):**
- Showing the agent what the game printed.
- A time limit on a call that never answers for another reason (4530 does
  it).
- The lints on `print_stdout` in a game's rules.

**Estimated size:** about 220 lines (code 90, tests 130).

## Implementation steps

1. Write the tests below and see them fail, each with a limit of its own
   so a hang is a failure and not a stuck run.
2. Add `crates/cli/src/marked.rs`: `write(out, mark, json)` and a reader
   over `read_until(b'\n')` and `String::from_utf8_lossy`. Move the four
   callers to it.
3. Pass `std::io::stdout()` in `lib.rs` (twice) and in `mcp::main`.
4. A test that reads `crates/cli/src` and fails on a `stdout().lock()`
   outside tests, saying why, as `crates/cli/src/test_exe_guard.rs` reads
   sources. Not a `disallowed-methods` line in `clippy.toml`: `xtask`
   takes the lock for one line in about 30 places, which is right there.

## Acceptance criteria

- [ ] A `playtest` through the MCP host, of a game whose rules call
      `println!` in every try, answers, with one thread and with several.
- [ ] A `step` of a game that calls `print!("x")` with no newline answers.
- [ ] A host that prints a line of bytes that aren't UTF-8, then replies,
      is answered, and stays the session's game.
- [ ] The same partial line in a preview worker gives the frame, not a
      deadline.
- [ ] **Guard:** the source test fails on a new `stdout().lock()` in
      `shuyi-cli`, and the reader's unit test fails if a reply after a
      partial line is missed.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the reader over a partial line before the mark, a line of bad
  UTF-8 and a plain printed line; the writer's exact bytes.
- Integration: a small tool program that prints as above, driven through
  `Program::start` with a 30 s limit, for `playtest` and `step`. A
  `println!` inside `cargo test` is captured and takes no real lock, so
  the program must be a process of its own.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, a `Guard:` line and a `Follow-ups:` line.)*
