---
id: "3815"
title: "A warning from a game's `check` is a warning everywhere: it prints as one, and every reader that decides pass or fail goes through one helper"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3815 — A `check` warning is a warning everywhere

## Context

Found by the retro of PRs #720–#830 (2026-12-04), reviewing #727
(ticket 2161).

2161 let a game's `check` say "not proved" without failing:
`ContentError` gained `pub warning: bool` and `as_warning()`
(`crates/assets/src/error.rs:64-68`, `:104-111`), and the grid
template's `prove_stage` marks a search stopped at its limit as a
warning (`templates/shuyi-default/stages/top-down-grid/crates/game/src/stages/top_down_grid/tools.rs:117-123`).

Only one reader acts on the flag: `contract::check` splits the list
with `partition(|problem| problem.warning)`
(`crates/cli/src/contract/check.rs:101-104`), lists the warnings apart
and answers `ok`. Everywhere else a warning is still an error:

- `ContentError`'s `Display` (`error.rs:114-124`) prints a warning as
  `file:line: message`, the same as an error. So does `ContentErrors`
  (`error.rs:131`), and so does any game or tool that prints the list.
- The grid template's `Tools::check` decides whether to run its proof
  with `if !errors.is_empty()` on `BasicTools::check`'s list
  (`tools.rs:240-246`): a warning there would skip the proof as if the
  files had failed.
- A short-path game's `own` function and the formats return
  `Result<T, Vec<ContentError>>` (`Own<T>`, `crates/ui/src/basic.rs:65`).
  `BasicData::load` fails on any problem it gathers (`basic.rs:149-150`,
  `:246`), and so does a reload (`basic.rs:118-133`). A warning returned
  there stops the game from starting, and nothing says that
  `as_warning` is meant for `GameTools::check` alone.

The grid template also tells its reader the old rule. The `check` row of
`templates/shuyi-default/stages/top-down-grid/crates/rules/AGENTS.md`
says an error on `stage.map` covers a search stopped at its limit. That
is a warning since 2161, and `check` passes (ADR-0175, point 5). An agent
that reads it may shrink a map that is fine.

So whether a game sees a warning pass depends on which reader it hits,
and each new reader has to remember to filter. Two other warning models
exist beside this flag: `check --target`'s `TargetProblem::level`
(`crates/cli/src/contract/target.rs:88`) and the one-bit check's
`onebit::Severity` (`crates/assets/src/onebit.rs:499`). They are typed
and each is read in one place, so they are left as they are (**Out**).

This hasn't been fixed before: 2161 (#727) added the flag, and
`tickets/done` has no other ticket about `ContentError` warnings
(searched for `as_warning`, `ContentError` and `warning`).

Checked against the game at its pin `81ff016f`: `gh search code --repo
ibasho-corp/visions-of-shuyi 'as_warning'` finds only
`docs/engine/pins.md` and its copy of the `shuyi-test` skill, and
`'warning: bool'` finds nothing. The game implements
`GameTools::check` returning `Vec<ContentError>`
(`crates/tools/src/game_tools.rs:317`), so that signature stays.

Amended 2026-12-22 (audit): the grid template's rules `AGENTS.md` joined the scope.

## Nick input

None.

## Scope

**In:**
- **It prints as a warning.** `ContentError`'s `Display` writes
  `warning: ` before a warning (`warning: files/stage.map: the stage
  isn't proved winnable…`), and nothing before an error. Check that no
  printer adds its own `warning:` to a `ContentError` as well (the
  contract's `Problem` has its own `Display`, `check.rs:349`, and is
  unchanged).
- **One helper.** In `shuyi_assets::error`: `ContentError::is_warning()`,
  and functions over a list (names the implementer's): one that splits
  it into errors and warnings, and one that says whether it has an
  error. Re-exported where `ContentError` is.
- **Every reader that decides pass or fail on a list a game's check can
  give uses it:** `contract::check` (`check.rs:101-104`) and the grid
  template's `Tools::check` (`tools.rs:240-246`). `grep -rn '\.warning\b'`
  over `crates/` and `templates/` finds no read of a `ContentError`'s
  flag outside `crates/assets/src/error.rs`.
- **Loads have no warnings.** `as_warning`'s docs, `Own`'s docs
  (`crates/ui/src/basic.rs:65`) and `docs/formats.md` say a warning is
  for `GameTools::check` alone: a load (`Formats::load`, a game's `own`
  function, `BasicData::load`, a reload) has no value to pass with it,
  so every problem it returns fails the load. A test shows a warning
  returned by `own` failing the load with its `warning:` text, so the
  player and the agent read why.
- **A failed load is never a check's warnings.** `BasicTools::check`
  hands a failed load's problems back as `Ok` (`crates/cli/src/basic.rs:391`,
  `self.game.data().err()`), so a load that failed only on problems
  marked as warnings would reach `contract::check` as a warnings-only
  list and answer `ok` for a game that can't start. `BasicTools::check`
  (and any `GameTools::check` reporting a load) gives a load's problems
  as errors: it clears the flag and its message says the problem was
  marked as a warning, which a load can't have. The template's proof
  runs only after a load that succeeded (it already reads the map with
  `self.map()`, which fails on a failed load), never because the list
  had no errors.
- **The template's rules `AGENTS.md`** (*Context*) says: an error on
  `stage.map` when every line was tried and none wins; a warning, and
  `check` still passes, when the search stopped at its limit first. Say it
  in about as many bytes as today: `tools/context-budget.ron` caps a new
  grid game's two `AGENTS.md` files at 8,300 together. Bless
  `shuyi-cli`'s `plans.golden`, which any edit of a template file changes.
- The docs of `ContentError::warning` and `as_warning` name the helper.
- `ContentError` stays `#[non_exhaustive]` with its public fields: no
  break. The helper's functions are additions.

**Out (do not do):**
- Letting a load pass with warnings (a value and its warnings from
  `own` or a format): that changes `Own<T>` and every format's
  signature. A game asked (Wurmvor Idle, 2026-12-20): its own part keeps
  its warnings in its value, and 3762's `with_check` hands them to
  `check`, with no change to `Own<T>`.
- Merging `TargetProblem::level` and `onebit::Severity` into this flag.
- Changing `GameTools::check`'s signature (the game implements it).
- **Either order with 3762:** if 3762 is done, the template's `check`
  is `BasicTools::check` with `with_check(prove_stage)`: put the helper
  where `BasicTools::check` decides whether to run the game's check,
  in place of the template's `Tools::check`; if not, change the
  template's `Tools::check` as above, and 3762 uses the helper in
  `BasicTools::check` when it lands. The rules `AGENTS.md` row is this
  ticket's either way, unless 3762 has put it right.

## Implementation steps

1. `crates/assets/src/error.rs`: `Display` with `warning: `,
   `is_warning`, and the list helpers, with unit tests.
2. `crates/cli/src/contract/check.rs`: the split goes through the
   helper.
3. The grid template's `Tools::check` (or `BasicTools::check`, see the
   clause) goes through the helper.
4. The docs of `as_warning`, `Own` and `docs/formats.md`, and the
   template's rules `AGENTS.md`; the test of a warning failing a load.

## Acceptance criteria

- [ ] A warning displays as `warning: <file>[:line[:column]]: <message>`,
      an error as before (unit tests, with and without a line).
- [ ] `contract::check` and the grid template's check (or
      `BasicTools::check`) decide through the helper. Each has a test
      where the game's check, after a load that succeeded, gives only
      warnings: `check` answers `ok` with them under `warnings`, and
      the template still runs its proof.
- [ ] A load that fails only on problems marked as warnings is a failed
      `check`: `BasicTools::check` gives them as errors, `contract::check`
      doesn't answer `ok`, and the template's proof doesn't run (a test).
- [ ] `grep -rn '\.warning\b' crates templates` finds no read of a
      `ContentError`'s flag outside `crates/assets/src/error.rs`.
- [ ] A warning returned by a game's `own` function fails the load, and
      the load's error text shows `warning:` (a test in `shuyi-ui`).
- [ ] `as_warning`'s docs say it is for `GameTools::check` and name the
      helper.
- [ ] The template's rules `AGENTS.md` says a search stopped at its limit
      is a warning, and that `check` passes.
- [ ] Guard: the tests above (one for each reader, and the
      `Display`'s) fail if a reader treats a warning as an error again,
      or a warning prints as an error. The completion notes' `Guard:`
      line names them.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `Display` of an error and a warning, with and without a line
  and column; the helpers on empty, errors-only, warnings-only and
  mixed lists.
- Integration: `contract::check` on a fake game whose check gives only
  warnings (`crates/cli/src/contract/fake.rs`); the template's stage
  test with a warning; a `shuyi-ui` test of a warning from `own`
  failing the load.

## Completion notes

*(Filled in by the session that completes the ticket.)*
