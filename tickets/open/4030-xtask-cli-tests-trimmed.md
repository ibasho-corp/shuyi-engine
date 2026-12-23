---
id: "4030"
title: "xtask's CLI tests start the binary only for what a unit test can't show: about 200 fewer processes and 12 fewer whole-repository runs"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4030 — xtask's CLI tests start the binary only for what a unit test can't show

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (delete half the codebase without breaking anything: find the fluff (same behaviour, far fewer lines)).

`crates/xtask/tests/cli.rs` starts the xtask binary for things the unit
tests already prove in process. Read from the code on 2026-12-22:

- **Refusals of an argument.** Eight `*_takes_no_arguments` tests (for
  example `check_links` at :43) and
  `mend_merges_refuses_an_argument_and_repairs_nothing` (:546).
  `usage::tests::an_argument_to_a_command_that_takes_none_is_refused`
  (`crates/xtask/src/usage/tests.rs:39`) asserts the same text for every
  such command, `mend-merges --bad` among them.
- **A bad flag and `--help`, for every command.**
  `a_bad_flag_to_each_command_names_it_briefly` (:507) starts the binary
  twice for each of about 100 commands, one after another. `main`
  answers both in `answer_before_running`, before any command runs, so
  each start repeats one path.
  `an_unknown_flag_to_each_command_is_refused_briefly_naming_both`
  (`usage/tests.rs:25`) asserts the refusal, the flag and the 3 KB cap for
  every entry. The help half is asserted in process for `gates` alone
  (`a_commands_help_is_its_entry_alone`, :168).
- **Whole-repository checks.** Nine `*_passes_on_the_repository` tests.
  Seven have a unit test that runs the same check on the real repository:
  `links.rs:702`, `layers.rs:972`, `modules/tests.rs:360`, `pins.rs:927`,
  `devcontainers/tests.rs:316`, `toolchain.rs:538` and `no_std.rs:154`.
  CI also runs each check directly.
- **The ticket lint, seven times** (:71, :98, :108, :114, :126, :140,
  :156), reading every open and done ticket each time. Its messages have
  unit tests in `tickets/pr.rs` (:452–:510), and `tickets.rs:3546` runs
  it on the real tickets.

Amended 2026-12-22 (audit): the planned table for "takes no arguments" went, since a unit test is that table already, and the bad-flag loop, the ticket lint's repeats and `check-no-std` joined.

## Nick input

None.

## Scope

**In:**
- The nine refusal tests go. Their guard is `usage/tests.rs:39`, and the
  kept binary test below proves the exit code and the stream.
- `a_commands_help_is_its_entry_alone` loops over every entry of
  `ENTRIES`, with the 3 KB cap. The two all-entries tests of
  `usage/tests.rs` are then ticket 3787's guard: say so in their docs.
- `a_bad_flag_to_each_command_names_it_briefly` keeps its name and runs
  three commands: a light one, one marked `engine` and one of a family
  (`tickets ready`). That is seven starts, with the one of `help`, in
  place of about 200.
- The seven repository-pass tests with a unit twin go. The unit twin of
  `check-devcontainers` runs `run` alone: it gains `run_features`, which
  the command runs too.
- `check_docs_passes_on_the_repository` stays: it proves dispatch and
  that the binary finds the root from another folder.
- Two ticket-lint runs stay of the seven:
  - with `GITHUB_ACTIONS=true`: it succeeds, prints `ticket-lint: ok`, a
    `warning: ` for the skipped `game#` ids on stderr, and only
    `::warning::` lines on stdout;
  - with `GITHUB_ACTIONS` removed, `--pr-branch t9998-ghost` and
    `--pr-title "[9999] A ghost"`: it fails with one error naming both,
    which shows that both options are read, and stdout has no
    `::warning::`.
- **Behaviour:** none. Only tests change.

**Out (do not do):**
- The checks themselves, or CI's direct check runs.
- `a_parsers_refusal_names_the_command_and_its_arguments` (48 starts):
  `usage_error` reads `std::env::args()`, so a command's own refusals
  can't be called in process. 4021 and 4023 move those parsers, and both
  need this table to show that no text changed.

About 190 lines go, and about 200 process starts and 12 whole-repository
runs (seven checks, five ticket lints) for each `cargo test -p xtask`:
counted from the code. The time saved wasn't measured.

## Implementation steps

1. Widen `a_commands_help_is_its_entry_alone` to every entry, and add
   `run_features` to the devcontainers twin.
2. Cut the bad-flag test to the three commands. In the light build the
   engine command's line is `engine_line`'s, as today.
3. Delete the nine refusal tests and the seven repository-pass tests,
   after checking that each twin still runs on the real repository.
4. Replace the seven ticket-lint tests with the two above.
5. Run `cargo test -p xtask` with and without `--no-default-features`.

## Acceptance criteria

- [ ] Guard (AGENTS.md rule 14): `usage/tests.rs` asserts, for every
      entry, the refusal of an unknown flag and the help text, both under
      3 KB, and for every command that takes no arguments the refusal of
      one, so a new command is covered with no new test.
- [ ] `tests/cli.rs` runs `ticket-lint` over the repository twice, and one
      other check over it (`check-docs`).
- [ ] The PR body names the unit test that covers each deleted test.
- [ ] `cargo test -p xtask` passes in both builds.
- [ ] The completion notes count the lines removed.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the widened help test, and the devcontainers twin.
- Integration: the three-command test and the two ticket-lint runs.

## Completion notes

*(Filled in by the session that completes the ticket.)*
