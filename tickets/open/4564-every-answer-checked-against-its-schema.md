---
id: "4564"
title: "Every contract operation's answer is checked against the output schema the MCP server lists, by one checker"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4564 — Every contract operation's answer is checked against its output schema

## Context

`shuyi mcp` lists an `outputSchema` for each tool and answers with
`structuredContent`. A strict client checks the one against the other and
refuses an answer that doesn't fit, so a wrong field breaks the tool for that
client's agent.

The audit of 2026-12-22 looked at which answers a test checks:

- **In full** (types, required fields, unknown fields): `crash`, in three
  answers (`crates/cli/src/contract/crash/tests.rs:273`), and the session's
  `step`, in one (`crates/cli/tests/it/mcp.rs:192`).
- **By field names and a read-back:** `new`, `modules` and `add`
  (`tests/it/modules.rs:114`), `run` (`contract/session/tests.rs:621`),
  `autobalance` (`contract/autobalance/tests.rs:464`); `sfx` and `new
  --questions` by unknown fields alone (`tests/it/binary.rs:270`).
- **Not at all:** the rest.

An answer derived from its Rust type fits its schema by construction, but not
every answer is: `finish` puts `build_seconds` and `cold_build` into
`start`'s result by hand, after it was serialized
(`crates/cli/src/mcp/server.rs:1735-1744`). No wrong answer is known.

**The checker is written three times**, and the copies disagree:

- `conforms` in `tests/it/mcp.rs:770` handles `enum`, a whole number where the
  schema says `number`, and more than one `oneOf` that fits;
- `conforms` in `contract/crash/tests.rs:208` handles none of these, and
  refuses an unknown field even where the schema allows it;
- `unknown_fields` in `binary.rs:270` checks no type and no required field,
  but follows an `additionalProperties` that is a schema.

2195 plans a fourth, copied from the second.

The same tests write their other helpers again too: a base64 decoder in
`mcp.rs:105` beside `shuyi_platform::link::base64::decode`, which
`tests/it/preview.rs` uses; the function that runs `shuyi <args>` in a folder
in `binary.rs:11`, `leaks.rs:40` and `targets.rs:19`; the `initialize`
handshake five times; and `binary.rs:449`, which says that `schema --out`
writes 70 files, a number each new schema changes by hand.

## Nick input

None.

## Scope

**In:**
- One checker in a test-only file, `crates/cli/src/schema_check.rs`, with no
  module of its own, included by `shuyi-cli`'s unit tests and, with `#[path]`,
  by `tests/it`, as `test_exe.rs` is.
- Each `Op::ALL` and each session tool has a success and a failure answer
  checked with it.
- The helpers above, once, in `crates/cli/tests/it/support.rs`.

**Out (do not do):**
- A dependency for it. 2515 weighs the `jsonschema` crate for the games'
  kinds; if it is there by then, call it from `schema_check.rs`.
- `shuyi-core`'s own types (2195).
- Changing an answer or a schema, unless a check finds a real difference.
  Then fix the side that is wrong, with a `Behaviour:` line.
- The two hand-written MCP clients of `binary.rs` that run a copied program
  and read stderr: take the shared handshake only if it fits them.

## Implementation steps

1. `schema_check.rs`: `mcp.rs`'s `conforms`, plus `additionalProperties` as a
   schema, plus `pub fn mismatches(value, schema) -> Vec<String>`. Its doc
   lists the keywords it reads. It fails on a keyword of a listed schema it
   doesn't know that limits a value (`pattern`, `minItems`, `maximum`, …), so
   it can't pass what it skipped; `description`, `title`, `default`, `format`
   and `$schema` are let through by name. Add the bounds the contract's
   schemas use today.
2. In `every_op_answers_alike_on_the_command_line_and_through_dispatch`
   (`contract/dispatch/tests.rs:111`), check each answer against
   `op_schemas(op, false)[1]`, before `untimed` blanks its numbers. Most of
   its rows answer an error, which covers the failure side.
3. A second table beside it with a row that succeeds on the fake game or a
   scratch folder for each op that can cheaply: `new`, `check`, `scene`, `run`,
   `replay`, `patch`, `import`, `docs`, `explain`, `export --plan`, `changes`,
   `sfx`, `playtest`, `doctor`. The ops left out are a list in the test, each
   with why (it needs Blender, a voice, a link), so a new op is a row or a
   reason.
4. In `tests/it/mcp.rs`, check the answers the big test already has:
   `start` (its two added fields too), `scene`, `events`, `perf`, `frame_png`,
   `reset`, `stop`, and the failed `playtest`, each against the schema
   `tools/list` gave.
5. Delete the crash copy, `unknown_fields` and `unbase64`. `crash`, `sfx`,
   `new --questions`, `run`, `autobalance`, `new`, `modules` and `add` call
   `mismatches`. Keep `modules.rs`' read-back: it proves another thing.
6. `support.rs`: the runner, the client with its handshake. Write the 70 as
   `shuyi_cli::contract::schemas().len()`.

## Acceptance criteria

- [ ] A test fails when an op of `Op::ALL` or a session tool of `Op::SESSION`
      has neither a checked success answer nor a reason.
- [ ] Guard: `build_seconds` inserted as a string in `finish`, by hand, fails
      the MCP test; a field added to one answer by hand fails the dispatch
      test (both outputs in the notes).
- [ ] The checker refuses a wrong type, a missing field, an unknown field, a
      value outside an `enum`, and a schema keyword it doesn't know (unit
      tests); it takes a whole number for `number`.
- [ ] `rg -n 'fn conforms|fn unknown_fields|fn unbase64' crates/cli` finds one
      function, in `schema_check.rs`.
- [ ] `cargo test -p shuyi-cli -- --list` names no fewer tests than before.
- [ ] The notes have the lines removed (150 to 200 expected) and each
      difference the checks found.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and `shuyi-cli`'s clippy and tests pass locally.

## Tests required

- Unit: the checker, as above.
- Integration: the dispatch table's two halves; the MCP test's answers.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
