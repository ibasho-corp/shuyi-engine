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

- `crates/xtask/src/usage.rs:120-146` `flags()` already reads each
  synopsis of `usage.txt` into `(flag, takes_value)`, and
  `usage.rs:173-194` `unreadable()` already refuses an unknown flag, a
  flag with no value, and any argument to a command that takes none,
  before dispatch (`main.rs:194-201`, `usage::check`).
- Then every command reads `argv` again by hand. `main.rs` has 39 uses
  of `DONT_FIT` (`grep -c DONT_FIT crates/xtask/src/main.rs`), 37 of
  them `return usage_error(DONT_FIT)` arms between lines 494 and 1432,
  and 29 modules have their own `impl Options` with a `parse`
  (`grep -rn "impl Options" crates/xtask/src`).
- `main.rs:1-80` is an 80-line `//!` list of `cargo xtask` synopses that
  copies `usage.txt` and has drifted from it: `usage.txt:140`
  `check-context [--write]` and `:646` `flaky matrices` are missing, and
  `main.rs:77` lists `seed-target --into <worktree>` while
  `usage.txt:764` has its own entry.

This ticket builds one reader and moves the first half of the commands
onto it. 4023 moves the rest.

## Nick input

None.

## Scope

**In:**
- `usage::read(args) -> Result<Args, Stop>` (from `unreadable()`), and
  `Args` with `flag`, `value`, `values` and `positionals`.
- `main()` reads once and hands `&Args` to every command.
- The commands from `adr_index` through `exercises`/`flaky`
  (alphabetical first half) read fields of `&Args`: `api`, `api_text`,
  `book_pad`, `changelog`, `changes`, `compile_times`, `conflict_report`,
  `crew`, `docs_rs`, `docs_rules`, `exercises`, and their `main.rs`
  arms (`adrs_command`, `check_context`, `roadmap`, ...).
- `main.rs:1-80` becomes one line pointing at `cargo xtask help`.
- A `print(text) -> ExitCode` helper for the repeated
  `writeln!(stdout)` match blocks in `main.rs`.
- **Behaviour:** none. Every refusal a user sees stays byte-identical.
- **Either order with 4030:** if 4030 is done, `tests/cli.rs` has one
  table test for "takes no arguments": keep it passing, and let it read
  the entries the way the all-entries guard does; if not, nothing to do
  here (4030 writes its table against this reader).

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

Before (`main.rs`, one of 37 arms):

```rust
fn check_context(root: &Path, args: &[String]) -> ExitCode {
    match args {
        [] => {}
        [flag] if flag == "--write" => match context::write(root) { ... },
        _ => return usage_error(DONT_FIT),
    }
    ...
}
```

After:

```rust
fn check_context(root: &Path, args: &Args) -> ExitCode {
    if args.flag("--write") {
        match context::write(root) { ... }
    }
    ...
}
```

The usage check already refused anything else, so the arm goes.

## Implementation steps

1. `crates/xtask/src/usage.rs`: turn `unreadable()` into
   `pub(crate) fn read(entry, rest) -> Result<Args, Stop>`. `Args` holds
   the entry, the positionals and a map flag -> values, with `flag(name)
   -> bool`, `value(name) -> Option<&str>`, `values(name) -> &[String]`
   and `positionals() -> &[String]`. Reading a name the entry's synopsis
   doesn't list is a `debug_assert!` panic.
2. `main()`: call `usage::read` once and hand `&Args` to every command.
   Commands not yet moved get `args.raw()` (the old `&[String]`) until
   4023 moves them.
3. Rewrite each first-half `Options::parse` as reads of `&Args` (a
   `from(&Args)` constructor). Keep only the semantic rules (a value
   set, a range, either-or flags) as a `validate()` that returns the
   command's usage text, as today.
4. Replace `main.rs:1-80` with one `//!` line pointing at
   `cargo xtask help`, and add `print(text) -> ExitCode`.
5. Delete these commands' unit tests of an unknown or missing flag; the
   reader's tests cover them.
6. Rerun every xtask test (`cargo test -p xtask`): `ci.yml:1018` and the
   sound give-up footprint (`tools/sound-parity/footprint.ron`) quote
   `api.rs` lines.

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
  flag, positionals, a single-dash flag (`update-locks -p`) and
  `--help` as a value.
- The all-entries guard and the `//!` guard above.
- Integration: `crates/xtask/tests/cli.rs` unchanged and green.

## Completion notes

*(Filled in by the session that completes the ticket.)*
