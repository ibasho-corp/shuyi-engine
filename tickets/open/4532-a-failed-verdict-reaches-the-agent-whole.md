---
id: "4532"
title: "A failed playtest, check or half-played step reaches the agent whole: only an answer with no result is an MCP error, and its text is compact JSON"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/mcp/server.rs", "crates/xtask/src/script.rs", "docs/contract.md"]
---

# 4532 — A failed verdict reaches the agent whole

## Context

Found by the audit of 2026-12-22.

`tool_result` (`crates/cli/src/mcp/server.rs:513`) sets `isError` whenever
the answer's `ok` is false. ADR-0031 §4 decided it. But `ok: false` means
two things: nothing ran (wrong input, no session, a build that failed), or
it ran and the verdict is no. A `playtest` outside its bands, a `check` or a
`verify` that found problems, and a `step` stopped part way all have a full
`result`.

Claude Code treats the two kinds of result differently. By its docs
(`code.claude.com/docs/en/mcp`, *MCP output limits*, read 2026-12-22), the
text of an error result over about 11,000 characters keeps only its first
and last 5,000. An ordinary result is kept up to 50,000 characters and
saved whole to a file past that. So the answers an agent most needs whole
are the ones cut, with no file to read back, and the cut leaves broken
JSON. The server's own instructions tell an agent to go on from a failed
`step` that has a `result`: take its news and its `expect`.

Two readers of this audit saw the indented text arrive on failures in a
Claude Code log of 2026-12-21.

The text is indented too: `to_string_pretty`, in three places
(`server.rs:411`, `:514`, `:1987`). An answer is mostly nested lists of
small objects, so by estimate 20–40% of its characters are indentation. The
clients that read the text pay for it: every one on a failure, and those
without structured output always. Whether Claude Code or Codex reads the
text of a good answer isn't recorded in the repository.

No earlier ticket fixed this.

## Nick input

None.

## Scope

**In:**
- `isError` is true only when `ok` is false **and** `result` is null. An
  answer with a result is an ordinary result, with its `ok: false`, `code`
  and `help` as they are.
- One function makes the text of an answer, compact JSON, for
  `tool_result`, `with_server_seconds` and `stamp_forwarded`.
- `kept_a_game` and `is_ok` (`server.rs:2088-2096`) still read an older
  forwarded server, which sends `isError: true` with a result. The outer
  server sets `isError` again by the new rule, so both look alike to the
  client.
- `call_holds` (`crates/xtask/src/script.rs:540`) compares the answer's
  `ok` with the example's, not `isError`.
- The words: `INSTRUCTIONS` ("A failed answer is an error result"), in no
  more characters than today; `mcp.rs`'s module doc (line 53);
  `docs/contract.md` (about lines 2087 and 2194). A search found no file
  of `skills/` or the book that says it: check again.
- A new ADR that amends ADR-0031 §4, and a `Behaviour:` line.

**Out (do not do):**
- Cutting what stays an error: the longest known, a build's output, is
  already cut at 6,000 bytes (`TAIL`, `crates/cli/src/mcp/child.rs:38`).
- Smaller answers, a budget or a stored answer (3707 does it).
- What `answer` defaults to (3788 does it).
- A result with a picture (4505 does it).

**Estimated size:** about 260 lines (code 60, tests 130, docs 70).

## Implementation steps

1. Write the test of a failing `playtest` with 200 tries and see its
   result marked an error.
2. Change `tool_result`, the one text function, and the outer server's
   `isError`.
3. Go through the tests that assert `isError: true` in
   `crates/cli/src/mcp/server/tests.rs`, `server/tests/tasks.rs` and
   `crates/cli/tests/it/mcp.rs`. One with a null result stays; one with a
   result changes.
4. Measure the text of real answers, compact and indented: `step`,
   `scene` and `events` of Hello, Grid after 300 frames, and the failing
   `playtest`.
5. The ADR, the docs, the instructions.

## Acceptance criteria

- [ ] **Guard:** a table test over answers (ok; not ok with a result; not
      ok with none), answered here, by a current forwarded server and by
      one that marks every failure: `isError` is true for the last alone.
- [ ] A `playtest` outside its band over the protocol answers an ordinary
      result that holds every try.
- [ ] No text block has a line break outside a string, and each parses
      equal to the answer.
- [ ] The notes hold step 4's sizes, in bytes, before and after.
- [ ] By hand in Claude Code: a failing `playtest` over 11,000 characters
      is read whole or from the file it names.
- [ ] `cargo xtask skill-examples` and CI's `mcp-client` job pass.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the guard; the text function.
- Unit: `call_holds` for an example that expects `ok: false` with a
  result, and one with none.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, a `Guard:` line and a `Follow-ups:` line.)*
