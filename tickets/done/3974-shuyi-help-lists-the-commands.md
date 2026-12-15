---
id: "3974"
title: "`shuyi --help` and `shuyi help` print the usage and pass, as `shuyi` alone does, not an unknown command"
type: bug
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-14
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
  handling in `main_with`, before the project lookup.
- The class: every top-level spelling of help. `shuyi help <command>`
  runs as `<command> --help`, after the project lookup, so a command
  whose help names the game's own options (`frame-png --help`, from the
  game tool program) shows them; a command with no `--help` of its own
  prints the usage.

**Out (do not do):**
- `shuyi` with no argument: inside a project it stays exit 2 (no
  command given), and without a `shuyi.ron` it stays exit 3 (a setup to
  fix).
- Rewriting the usage text.

## Implementation steps

1. Handle the top-level help spellings in `main_with` before the
   project lookup, and `help <command>` after it.
2. Tests in `crates/cli/src/lib.rs`'s tests: each spelling, in a folder
   with a `shuyi.ron` and in one without, exits 0 and prints the usage.

## Acceptance criteria

- [x] `shuyi --help`, `-h` and `help` print the usage and exit 0, and a
      test holds each spelling.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the three spellings, with and without a project.

## Completion notes

- `crates/cli/src/lib.rs`: `main_with` now calls `main_in(here, args,
  game)`, which tests call with a folder of their own. `--help`, `-h`
  and `help` alone print the usage to stdout and exit 0, before the
  lookup's failure, with the project's command name when there is one.
  `help <command>` runs `<command> --help` when the command is in
  `OWN_HELP` (setup, frame-png, bench, preview, repos, reveal,
  trim-targets, seed-target), through the normal dispatch (so after the
  lookup); `help` of any other word prints the usage and exits 0.
- Deviation: `bench --help` answered as a wrong argument (exit 2) though
  the usage sends readers to it; it now prints its usage and exits 0, as
  the guard below asked of every command the usage sends to `--help`.
  It asks for help only in an option's place (`bench::asks_help`), so
  `bench --out --help` still names a folder and runs (CodeRabbit's
  review).
- CI's `site` job fails on `main` itself: `llms-full.txt` is over its
  byte budget (400,396 of 400,000 bytes at `dbf20cb26`). 2886 (#977)
  brings it back under, and its 3989 adds the guard; the book's sentence
  here is kept to one short line.
- Tests: `every_spelling_of_help_prints_the_usage_and_passes` (the three
  spellings and `help <unknown>`, with and without a `shuyi.ron`; no
  command stays 2 or 3) and `every_command_with_help_of_its_own_answers_it`.
- Searched the game: `gh search code --repo ibasho-corp/visions-of-shuyi
  'shuyi --help'` and `'bench --help'`, no hits.

Guard: `every_command_with_help_of_its_own_answers_it` runs `help <command>` for every command in `OWN_HELP` and fails on a non-zero exit, and fails when the usage sends readers to a `<command> --help` not in that list; `every_spelling_of_help_prints_the_usage_and_passes` holds each top-level spelling, with and without a project
Behaviour: shuyi-cli: `shuyi --help`, `-h` and `help` print the usage to stdout and exit 0 (were SH0001, exit 2, on stderr); `help <command>` runs that command's `--help`; `bench --help` exits 0 with its usage (was exit 2)
Book: `site/content/learn/book/tools-for-agents.md` says how to list the commands
Skills: none, no schema, template, format or problem code changed
Follow-ups: none
Coordinated: 3799 (both edit site/content/learn/book/tools-for-agents.md, this one at about line 46 and #971 at about 95; whichever lands second keeps both sentences at its merge of main)
Coordinated: 3975 (#974 adds `mod git_hooks;` to crates/cli/src/lib.rs, this one changes `main_with` and its tests; whichever lands second keeps both at its merge of main)
