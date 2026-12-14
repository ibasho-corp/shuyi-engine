---
id: "3974"
title: "`shuyi --help` and `shuyi help` print the usage and pass, as `shuyi` alone does, not an unknown command"
type: bug
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3974 — `shuyi --help` lists the commands

## Context

Found while working 3792. Its ticket told a game's agent to run `cargo
shuyi --help` for the list of tools, the first thing an agent new to a
command line tries. `crates/cli/src/lib.rs` answers it as an unknown
command: `other_command` prints `error[SH0001]: unknown command: --help`,
then the usage, and exits 2 ("change the command"). `shuyi` with no
argument prints the same usage (`run`, also exit 2). A subcommand's own
`--help` works (`frame-png --help`, `repos --help`, `trim-targets
--help`); only the top level refuses it. An agent that branches on the
exit code, as the game's `AGENTS.md` teaches, reads a mistake where it
asked for help.

## Nick input

None.

## Scope

**In:**
- `shuyi --help`, `shuyi -h` and `shuyi help` print the usage to stdout
  and exit 0, with a project or without one, beside `--version`'s
  handling in `main_with`.
- The class: every top-level spelling of help. `shuyi help <command>`
  prints that command's `--help` where it has one, else the usage.

**Out (do not do):**
- `shuyi` with no argument: it stays exit 2 (no command given).
- Rewriting the usage text.

## Implementation steps

1. Handle the help spellings in `main_with` before the project lookup.
2. Tests in `crates/cli/src/lib.rs`'s tests: each spelling, in a folder
   with a `shuyi.ron` and in one without, exits 0 and prints the usage.

## Acceptance criteria

- [ ] `shuyi --help`, `-h` and `help` print the usage and exit 0, and a
      test holds each spelling.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the three spellings, with and without a project.

## Completion notes
