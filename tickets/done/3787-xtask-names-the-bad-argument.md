---
id: "3787"
title: "cargo xtask names the argument it couldn't read and prints that command's usage, not the whole manual"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-13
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

- [x] No argument mistake prints the whole manual.
- [x] Each mistake's message names the command and the argument.
- [x] `cargo xtask help` shows who runs each command.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the usage error for each subcommand, its size and its text.

## Completion notes

- `crates/xtask/src/usage.txt` holds one entry per command (76: the
  `tickets`, `flaky` and `sound-parity` subcommands each their own), each
  marked who runs it; a CI or bot command's paragraph opens with which job
  or bot. `cargo xtask help` (and `cargo xtask` alone, which still fails)
  prints the synopses only, in two parts, "You run these" and "CI and the
  bots run these" (about 4.8 KB, against the old 36 KB);
  `cargo xtask <command> --help` and `cargo xtask help <command>` print
  that command's entry alone. The "(ticket NNNN)" tails left the entries.
- One path for an argument a command can't read: before any command runs,
  `usage::check` reads the arguments against the command's synopsis and
  refuses an unknown command, an unknown subcommand of a family, a flag the
  synopsis doesn't name, a flag missing its value, and any argument to a
  command that takes none (`mend-merges --bad` now fails, as the ticket
  intends). What a command's own parser then rejects goes through
  `usage_error` in `main.rs`, which prints the same form:
  `<command>: <what was wrong> (<the arguments>)`, that command's entry,
  then "`cargo xtask help` lists every command"; exit 1. The 34
  `eprintln!("{USAGE}")` sites, the `check-publish`, `seed-target`,
  `tools-reuse`, `golden`, `skill-examples`, `eval-grade`,
  `eval-reference` and `ci-jobs` messages all go through it.
- Deviations:
  - `sound-parity perf`, `decoders` and `mixer` and `flaky matrices`
    were dispatched and run by CI or the sound README but missing from
    `USAGE`; they have entries now, so the pre-check doesn't refuse them.
  - `eval-grade`'s and `eval-reference`'s refusals keep exit 2 ("couldn't
    grade"), as their usage documents; every other refusal exits 1.
  - `flaky` and `sound-parity` check their arguments before they run
    (`flaky::unreadable`, `sound_parity::reads`), so a stray or missing
    argument goes through `usage_error` too; `flaky`'s own usage string
    is gone.
  - `--help` asks for help only where a flag stands: as the value of a
    flag (`--pr-title --help`) it is that value, so CI's checks never
    exit 0 on a title. `update-locks --package`, the one spelling a
    parser took that no synopsis named, has its synopsis line.
  - The entries live in a plain file, `usage.txt`, that `usage.rs` reads
    with `include_str!`: as Rust items, 70 entries of one shape were
    almost half the PR's lines in SonarCloud's duplication measure.
  - A value error inside a module (`ci-jobs --runs x`, `flaky rerun`
    without `--attempt`) keeps its own one-line message, which names the
    argument already.
  - `tools/sound-parity/footprint.ron`'s cut of the sound commands' usage
    now cuts their entries from `usage.txt`; six open tickets that said to
    add a command's lines to `main.rs`'s `USAGE` now say its entry in
    `usage.txt` (2016, 2028, 2035, 2236, 2523, 2809).
- Guard: `a_bad_flag_to_each_command_names_it_briefly` (`tests/cli.rs`)
  runs the binary on every command `cargo xtask help` lists with an
  unknown flag: each fails, names the command and the flag in its first
  line, under 3 KB, and its `--help` prints its entry alone;
  `usage::tests` holds every entry to the same, every command that takes
  no arguments to refusing one, and every CI entry to saying who runs it.
- Book: none, `cargo xtask` is this repository's own tool and no chapter
  of the book describes it; the docs map's row now names `usage.txt`.
- Skills: none, no schema, template, format or problem code changed.
- Sound parity: none, `sound_parity.rs` only checks its arguments before it
  runs (`reads`); no gate, cell, budget or command the README names
  changed.
- No break: `xtask` is not shipped, and the versioned `tickets` and
  `next-id` answers are unchanged.
- Size: 2,502 counted lines, about 1,500 of them the old `USAGE` moving
  from `main.rs` into `usage.txt`'s entries, which can't land apart from the
  check that reads them.
- Coordinated: 3953 (it edits `check-workflows`' usage text: in `main.rs`'s
  `USAGE` if it lands first, which this PR's merge of main carries into
  `usage.txt`; in `usage.txt`'s entry if this lands first)
- Follow-ups: none
