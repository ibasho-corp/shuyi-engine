---
id: "4583"
title: "shuyi help <command> prints that command's usage for every command, and the help branches nothing reaches are gone"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/lib.rs", "crates/cli/src/help.rs"]
---

# 4583 — shuyi help <command> prints that command's usage for every command

## Context

Found by the audit of 2026-12-22, by reading the code. `shuyi help run`,
`help scene`, `help check` and `help export` print the whole manual, about
150 lines, and not the command's usage. `shuyi run --help` prints the usage.

**The last times:** 3974 (done) made `help <command>` work for the eight
commands that had help of their own then, in a list, `OWN_HELP`
(`crates/cli/src/lib.rs:362`). 3747 (done) then gave every operation and
every command its usage on `--help`, in one place (`help::answer`,
`crates/cli/src/help.rs:31`), and left the list. So `help` still knows
eight names.

**What 3747 left behind.** `main_in` calls `help::answer` before any
command's own parser, for each `Op` and each name in `COMMANDS`. These
branches can't be reached from the program any more, only from their unit
tests or a direct call of the library's `run`:

| Where | What |
| ----- | ---- |
| `lib.rs:1082` | `frame-png`'s `--help` |
| `preview.rs:303` | `preview`'s |
| `bench.rs:311` | `bench`'s |
| `repos.rs:319` and `:1848` | `Parsed::Help` |
| `reveal.rs:120` | `--help` after a subcommand |
| `worktrees/command.rs:133`, `:160`, `:416`, `:445` | `Parsed::Help`, twice |
| `contract/doctor/setup.rs:378` | `setup`'s |

`reveal.rs:112` also takes the bare word `help` (`shuyi reveal help`), which
`help::answer` doesn't: that one is reached.

**Help that compiles the game.** Eight commands list the game's own options
(`lists_the_games_options`, `help.rs:21`), so their help runs the game's
tool program. When the game doesn't compile, `shuyi run --help` prints the
compiler's errors and no usage. That is when a reader is likely to ask.

## Nick input

None.

## Scope

**In:**
- `help <name> …` is `<name> … --help` for every operation and every name in
  `COMMANDS`, with the words after it kept (`help mcp install`, `help voice
  make`). `OWN_HELP` goes. `help` of an unknown name prints the manual, as
  now.
- `help::answer` runs at the top of the library's `run` too, since
  `crates/cli/tests/it/toy.rs:58` calls it directly.
- The branches in the table go, with their tests. `shuyi reveal help` still
  prints reveal's help, mapped in `help.rs`.
- When the tool program can't be built, its command's help prints the
  engine's own usage, then one line saying that the game's options need a
  build that passes. The exit code stays the build's failure.
- **Either order with 4901:** if 4901 is done, `help <name>` covers the
  commands that a game declares too; if not, 4901 adds them to it.

**Out (do not do):**
- `cargo shuyi run --help` in a game that doesn't compile: cargo fails
  before any of this runs.
- The run of spaces in `check-leaks`' message (`lib.rs:680`): 3578.
- Rewording any usage.

**Estimated size:** about 250 lines, more removed than added. The audit put
the removal at 100 to 130 lines, an estimate.

## Implementation steps

1. Extend the guard test first and see it fail: `help <name>` beside the two
   flags in
   `every_command_answers_help_and_h_with_its_usage_and_writes_nothing`
   (`crates/cli/src/help/tests.rs:41`).
2. `help_asked` maps the words. Delete `OWN_HELP` and
   `every_command_with_help_of_its_own_answers_it`, keeping its half that
   reads the names the manual sends to `--help`: each is a known command.
3. Call `help::answer` in `run`, then delete the branches.
   `repos::Parsed` and `repos::parse_args` are public: if the `api` job
   counts the removed variant as a break, keep that enum as it is, or write
   the `Breaking:` line. Say which in the notes.
4. The usage after a failed build.
   `help_that_lists_the_games_options_comes_from_the_games_tool_program`
   keeps its non-zero exit and gains the printed usage.

## Acceptance criteria

- [ ] For every operation and command, `shuyi help <name>` and `shuyi <name>
      --help` print the same text (Guard: the extended test).
- [ ] `shuyi help voice make` prints the usage of `voice make`.
- [ ] In a game whose code doesn't compile, `shuyi run --help` prints
      `run`'s usage and its exit code isn't 0.
- [ ] No parser under `crates/cli/src` matches `--help` but `help.rs`,
      `bench::asks_help` and the top level's `help_asked`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the guard over every command; `help` of two words, of an unknown
  name, and of `reveal`; the usage after a failed build.
- Integration: `toy.rs`'s direct call of `run` with `--help`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Follow-ups:` line, a `Guard:` line and a
`Behaviour:` line.)*
