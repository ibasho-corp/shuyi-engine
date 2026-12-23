---
id: "4021"
title: "xtask reads every command's flags once, from usage.txt: main passes parsed Args, and the commands A to F lose their hand-written Options::parse"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4021 — xtask reads every command's flags once, from `usage.txt` (part A)

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (delete half the codebase without breaking anything: find the fluff (same behaviour, far fewer lines)).

xtask parses each command's arguments twice:

- `crates/xtask/src/usage.rs:123-148` `flags()` already reads each
  synopsis of `usage.txt` into `(flag, takes_value)`, and
  `usage.rs:176-195` `unreadable()` already refuses an unknown flag, a
  flag with no value, and any argument to a command that takes none,
  before dispatch (`usage::check`, called by `answer_before_running`).
- Then every command reads `argv` again by hand: each is a
  `Command = fn(&Path, &[String]) -> ExitCode` (`main.rs:250`) in the
  tables `light_command` and `engine_command` (`main.rs:351-432`).
  `main.rs` has 43 lines with `DONT_FIT` (`grep -c`), most of them
  `return usage_error(DONT_FIT)` arms, and 29 modules have their own
  `impl Options` (`grep -rn "impl Options" crates/xtask/src`).
- `main.rs:1-89` is a `//!` list of `cargo xtask` synopses that copies
  `usage.txt` and has drifted from it: `check-context` and `flaky
  matrices` are missing, and `seed-target` lacks its `--keep-lock`.

What `unreadable()` lets through to those arms: a stray word given to a
command that takes only flags (`check-context stray`), two flags of an
either-or (`check-context --write --game`), and a repeated flag. The
commands that match their arguments as a slice (`charter`,
`check-context`, `roadmap`, `check-publish`, `contract`) refuse a repeat;
those that loop (`check-merges`, `ticket-lint`) take the last. An arm goes
only when something else still refuses what it refused.

This ticket builds one reader and moves the first half of the commands
onto it. 4023 moves the rest.

Amended 2026-12-22 (audit): the example dropped refusals that only the arms make, so the reader now refuses stray words, a helper keeps the either-or rules, and a table test holds both.

## Nick input

None.

## Scope

**In:**
- `usage::read(args) -> Result<Args, Stop>` (from `unreadable()`), and
  `Args` with `flag`, `value`, `values`, `positionals` and `at_most_one`.
- `read` also refuses a word given to a command whose synopsis has no
  positional, with today's `DONT_FIT` text. It doesn't read the either-or
  groups out of the synopsis: some are nested (`api-text`,
  `eval-reference`, `pr-title`), and a grammar for them would cost more
  than the `validate()` lines it saves.
- `main()` reads once and hands `&Args` to every command (`Command`'s
  type changes with it).
- The commands from `adr_index` through `exercises`/`flaky`
  (alphabetical first half) read fields of `&Args`: `api`, `api_text`,
  `book_pad`, `changelog`, `changes`, `compile_times`, `conflict_report`,
  `crew`, `docs_rs`, `docs_rules`, `exercises`, and their `main.rs`
  arms (`adrs_command`, `check_context`, `roadmap`, ...).
- `main.rs:1-89` becomes one line pointing at `cargo xtask help`.
- A `print(text) -> ExitCode` helper for the repeated
  `writeln!(stdout)` match blocks in `main.rs`.
- **Behaviour:** none. Every refusal a user sees stays byte-identical.

**Out (do not do):**
- The commands from `gates` to `update_locks`, `eval/*`, `ids`,
  `ci_jobs`, `llms`, `site_data`: 4023.
- `crates/cli`'s flag parsers: 3451.
- 3546's argv test helper (`fn args`): it builds test input, not a
  parser, so it is not this ticket's.
- 3963's git runner: different code.

**Estimated size:** about 1,400 lines changed (code 850, tests 550),
counted from the steps and doubled: about 450 deleted, the reader and
its tests added.

**Split:** past 900 lines, stop after the commands converted so far and
move the remaining first-half commands into 4023.

### Before and after

Before (`main.rs`, one of the arms):

```rust
fn check_context(root: &Path, args: &[String]) -> ExitCode {
    match args {
        [] => {}
        [flag] if flag == "--game" => { ... }
        [flag] if flag == "--write" => match context::write(root) { ... },
        _ => return usage_error(DONT_FIT),
    }
    ...
}
```

After:

```rust
fn check_context(root: &Path, args: &Args) -> ExitCode {
    if !args.at_most_one(&["--write", "--game"]) {
        return usage_error(DONT_FIT);
    }
    if args.flag("--game") { ... }
    if args.flag("--write") {
        match context::write(root) { ... }
    }
    ...
}
```

`usage::read` has refused an unknown flag and a stray word;
`at_most_one` refuses the two flags together, and one given twice.

## Implementation steps

1. `crates/xtask/src/usage.rs`: turn `unreadable()` into
   `pub(crate) fn read(entry, rest) -> Result<Args, Stop>`, which also
   refuses a stray word as the Scope says. `Args` holds the entry, the
   positionals and a map flag -> values, with `flag(name) -> bool`,
   `value(name) -> Option<&str>` (the last one given), `values(name) ->
   &[String]`, `positionals() -> &[String]` and `at_most_one(names) ->
   bool` (at most one of them, given once). Reading a name the entry's
   synopsis doesn't list is a `debug_assert!` panic. Write the refusal
   table of the criteria first, on today's code.
2. `main()`: call `usage::read` once and hand `&Args` to every command.
   Commands not yet moved get `args.raw()` (the old `&[String]`) until
   4023 moves them.
3. Rewrite each first-half `Options::parse` as reads of `&Args` (a
   `from(&Args)` constructor). Keep only the semantic rules (a value
   set, a range, either-or flags, a repeat it refuses today, how many
   positionals) as a `validate()` that returns the command's usage text,
   as today.
4. Replace `main.rs:1-89` with one `//!` line pointing at
   `cargo xtask help`, and add `print(text) -> ExitCode`.
5. Delete these commands' unit tests of an unknown or missing flag; the
   reader's tests cover them.
6. Run every xtask test in both builds: `cargo test -p xtask`, with and
   without `--no-default-features` (ADR-0236).

## Acceptance criteria

- [ ] `usage::read` exists, and the first-half commands take `&Args`;
      none of them has its own flag loop.
- [ ] `main.rs` has no `//!` line holding a `cargo xtask <command>`
      synopsis.
- [ ] Guard (AGENTS.md rule 14): a test in `usage/tests` builds, for
      every `ENTRIES` entry, an argv with each synopsis flag (and a
      value where it takes one), runs it through `usage::read` and the
      command's `from(&Args)`, and fails on a panic (a read of a name
      the synopsis lacks) or on a synopsis flag nothing reads.
- [ ] Guard: `tests/cli.rs` has a table with one refused pair of flags for
      each command whose synopsis has a `|` between flags, those of 4023
      included, and a repeated flag for each command that refuses one
      today. It is written first and passes on the code before the move,
      and a command with a `|` and no row fails it.
- [ ] A second test fails if `main.rs`'s `//!` holds a
      `cargo xtask <cmd>` synopsis line.
- [ ] `crates/xtask/tests/cli.rs` keeps every user-facing refusal
      byte-identical (no expected text changed in the diff).
- [ ] The completion notes count the lines removed (`git diff --stat`).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `usage::read` on an unknown flag, a missing value, a repeated
  flag, positionals, a stray word, a single-dash flag (`update-locks -p`)
  and `--help` as a value; `at_most_one`.
- The all-entries guard and the `//!` guard above.
- Integration: `crates/xtask/tests/cli.rs`'s existing tests unchanged and
  green, and the table of refused pairs added.

## Completion notes

*(Filled in by the session that completes the ticket.)*
