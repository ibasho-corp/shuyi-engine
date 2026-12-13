---
id: "3787"
title: "cargo xtask names the argument it couldn't read and prints that command's usage, not the whole manual"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3787 — xtask names the bad argument

## Context

The harness audit of 2026-12-13 (see 3945's Context), on tool results
an agent reads. `crates/xtask/src/main.rs` answers a mistake with
`eprintln!("{USAGE}")` at 34 call sites. `USAGE` is about 530 lines
(36 KB, about 9k tokens). `cargo xtask check-links --verbose`,
`gates --fsat` or `check-docs --help` each dump all of it, and none says
which argument was wrong or which command it was reading. One typo costs
an agent more context than most gates' output, and the useful line
isn't there.

The manual also lists 58 subcommands with the same weight: the dozen an
agent runs (`gates`, `next-id`, `tickets`, `adrs-for`, `pr-title`,
`pr-size`, the `check-*` when reproducing CI, `golden --bless`,
`trim-targets`, `seed-target`) beside the ones only CI or a bot runs
(`roadmap`, `adrs --write`, `changes`, `llms`, `site-data`, …). Most
entries end in "(ticket NNNN)", history that `git log` and the module
docs hold.

The good part stays: the gates' own output is terse (`error:` lines and
a count).

## Nick input

None.

## Scope

**In:**
- On a bad argument: `<command>: <what was wrong> (<the argument>)`,
  then that command's usage paragraph, then "`cargo xtask help` lists
  every command", and a failing exit code. A command that today ignores
  an extra argument and runs (e.g. `mend-merges --bad` repairs and
  exits 0) rejects it instead: that change of exit code is intended.
- `cargo xtask <command> --help` prints that command's paragraph;
  `cargo xtask` alone and `cargo xtask help` print the list.
- `USAGE` keyed by command (one entry each), split into "You run
  these" and "CI and the bots run these"; a bot's or CI's command says
  so in its first line. The "(ticket NNNN)" tails leave the usage text
  (the module docs keep them).
- The class: every subcommand's argument errors go through the one
  path. The guard: a test that a bad argument to each subcommand prints
  under, say, 3 KB and names the argument.

**Out (do not do):**
- Renaming, removing or changing any command or its flags.
- The versioned `tickets` and `next-id` answers Shuyi Crew reads
  (ADR-0211): their output is unchanged.

## Implementation steps

1. Read `main.rs`'s dispatch and the 34 sites.
2. Turn `USAGE` into per-command entries; one `usage_error(command,
   what)` path.
3. `--help` per command; the two-part list.
4. The test over every subcommand.

## Acceptance criteria

- [ ] No argument mistake prints the whole manual.
- [ ] Each mistake's message names the command and the argument.
- [ ] `cargo xtask help` shows who runs each command.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the usage error for each subcommand, its size and its text.

## Completion notes
