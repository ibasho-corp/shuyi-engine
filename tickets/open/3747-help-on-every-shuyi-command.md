---
id: "3747"
title: "Every shuyi command answers --help and -h with its usage and exit 0"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3747 — Every shuyi command answers --help

## Context

The first release smoke test (3459; `evals/smoke/91fefa9b.md`, miss 4):
the fresh agent's first look at a command was `shuyi new --help`, and it
got `new: error[SH0001]: unknown option: --help`, with the usage below it
and exit 2. It read the usage and went on, but a failed call is the
answer every agent and person tries first, and the exit code says it was
wrong.

Some commands take `--help` already, each its own way:
`crates/cli/src/lib.rs` (`frame-png`, line ~977), `preview.rs`,
`repos.rs` and `reveal.rs` (with `-h`). `new` and most others don't.

## Nick input

`None.`

## Scope

**In:**
- One place, before a command's own parser runs, answers `--help` and
  `-h` (as the only argument, or anywhere among them, as the existing
  ones do) by printing the command's usage, the text its SH0001 already
  carries, and exiting 0. The commands that handle it now keep their own
  text, or move to the one place.
- The same through the game's `cargo shuyi <command> --help`.
- A test over **every** command (the class, rule 14): the contract's
  operations (`Op::ALL`, `scene` among them) and the other commands
  (`COMMANDS`, which leaves the operations out), each answering `--help`
  with exit 0 and non-empty usage.

**Out (do not do):**
- Rewriting the usage texts.
- MCP: its tools have schemas.

## Implementation steps

1. Find where a command's usage is known (`SH0001`'s help line), and
   answer `--help`/`-h` there.
2. The test over `COMMANDS`.

## Acceptance criteria

- [ ] `shuyi new --help` prints its usage and exits 0.
- [ ] A test fails any command that doesn't.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit/integration: every command in `Op::ALL` and in `COMMANDS` with
  `--help` and `-h`.

## Completion notes
