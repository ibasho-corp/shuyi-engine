---
id: "3484"
title: "`shuyi test`: the game's tests from the contract and MCP, each failure answered as its test, message, file and line, and a snapshot's changed rows"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3484 — Tests through the contract

## Context

Other engines' agent tooling runs a game's tests and answers them as
data:
- Arcane's MCP `run_tests`;
- the Godot MCPs' `test_run` and `results_get`;
- Unity-MCP's `tests-run`.

Shuyi's MCP server has no test tool. An agent with the MCP server alone
can't run the tests, and 3459's release smoke test works from
`llms.txt` and the MCP server only. An agent with a shell reads
`cargo test`'s text, which costs tokens: a whole test binary's output
for one failed `assert_eq`.

## Nick input

None.

## Scope

**In:**
- An `Op::Test` that runs in `shuyi` itself, as `lint` runs cargo
  (`crates/cli/src/contract/lint.rs`), not in the game's tool program:
  - `TestInput { filter: Option<String>, package: Option<String> }`.
  - It runs `cargo test --workspace` (or `-p`) `--no-fail-fast` in the
    project, reading the stable human output:
    - `test <name> ... ok|FAILED|ignored`;
    - the `---- <name> stdout ----` blocks;
    - `panicked at <file>:<line>:<col>:` and the message;
    - `assert_eq` left and right.
  - `TestOutput { passed, failed, ignored, failures: Vec<TestFailure {
    name, file, line, message, left, right }> }`. A text snapshot
    mismatch (left and right both multi-line) answers only the rows that
    differ, with their numbers.
  - Build errors: **either order with 3415:** if 3415 is done, a build
    failure answers its diagnostics list; if not, the compiler's last 40
    lines and `SH3005`, and 3415 adds the list.
- MCP: the tool `test`. `docs/contract.md`, `skills/shuyi-test` step 9.

**Out (do not do):**
- libtest's unstable JSON output.
- Running tests under coverage or mutation.

## Implementation steps

1. Read `contract/lint.rs` (how it runs cargo and reads it).
2. Write `contract/test.rs` with a parser tested on recorded outputs
   kept under `crates/cli/src/contract/test/fixtures/`.
3. Add the op, schemas and the MCP tool.

## Acceptance criteria

- [ ] On a temporary game with one failing `assert_eq!(3, 4)`, the answer
      names the test, its file and line, and left 3, right 4.
- [ ] A snapshot test that differs in one row answers that row's number,
      old and new.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the parser on recorded outputs (passing, failing, a panic, a
  snapshot, a build error).
- Integration: a temporary game through the op and MCP.

## Completion notes
