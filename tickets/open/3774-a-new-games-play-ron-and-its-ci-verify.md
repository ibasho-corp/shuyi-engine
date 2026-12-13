---
id: "3774"
title: "A new game has a play.ron: the template writes its scenarios, its AGENTS.md says to read the guide first, and its CI runs verify"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3475"]
nick_input: none
completed:
---

# 3774 — A new game's play.ron and its CI's `verify`

## Context

3475 added `play.ron` (a game's play guide: what it is, how it is won and
lost, and its scenarios) and `shuyi verify`, which plays each scenario in
a fresh game and judges its expectations (`crates/cli/src/contract/verify.rs`,
`docs/contract.md`'s *`verify`*). Hello, Grid and snake have one, and CI's
`examples` steps run it. 3475 split here, at its **Split:** point, the
part for a game made by `shuyi new`: a game made today has no `play.ron`,
so its agent has no guide to read first and its CI judges nothing.

## Nick input

None.

## Scope

**In:**
- **From 3475 (done):** the template's parts write a `play.ron` at the
  game's root (beside `shuyi.ron`), in RON as `verify` reads it
  (`act("Confirm")`, `Is("/top_screen", "stage")`):
  - the base part a starter one: its `about` a placeholder sentence, and
    one scenario, the title opens;
  - the grid stage's part (`templates/shuyi-default/stages/top-down-grid`)
    three more: the stage starts, one step, and the goal reached by the
    stage's shortest winning line, its `win` and `lose` the stage's
    outcome in the scene's data. The line is `solve`'s
    (`Solve::Solved { commands }`, `crates/core/src/search.rs`), which
    `prove_stage` drops: print it from a test of the stage, and write its
    commands as the moves' `act` steps. Parts merge their files as
    `template.ron` says: check how two parts give one `play.ron`, so a
    grid game has the base's title scenario and the grid's three, four in
    all.
- The base `AGENTS.md` gains a first line under *The tools*: "read
  `cargo shuyi verify --guide` first; add a scenario for each thing the
  game must do, and `verify` must pass".
- The base `ci.yml` runs `cargo shuyi verify` after the tests: one line
  of YAML. `cargo xtask template-lines` is unaffected; check it.
- `skills/shuyi-new-game`: a new game's `play.ron`, and the first thing
  to read.
- **Either order with 3791:** `skills/shuyi-test` says a game's CI runs
  `verify` from its template. If 3791 is done, it said no template's CI
  runs `verify` yet: say now that it does. If not, nothing to do (3791
  drops its interim sentence).
- **Either order with 3792:** 3792 slims the base `AGENTS.md` and its
  gate list. The result is the same in either order: whichever of 3774 and 3792 lands second, a new game's gate list ends with `cargo shuyi verify` (a change is done when its scenarios pass), its tool lines name it, and its CI runs it after the tests.
  If 3792 is done, add the `verify` line to its slimmer gate list and
  tool lines; if not, add them to today's, and 3792 keeps them.

**Out (do not do):**
- `until` in a scenario: 3469's.
- Scenarios from a session record (2519's records): a later ticket.

**Estimated size:** about 250 lines (data 120, tests 60, docs 70).

## Implementation steps

1. Read `crates/cli/src/contract/verify.rs`, `templates/shuyi-default/template.ron`,
   the base part's `AGENTS.md` and CI file, and the grid stage part's
   `tools.rs` (`prove_stage`).
2. Write the two `play.ron`s and the `AGENTS.md` and CI lines.
3. Run the template's gates by hand (`templates/` is outside the
   workspace's fmt), and `cargo shuyi new` a grid game and run its
   `verify`.
4. The skill and the book's *Testing* page.

## Acceptance criteria

- [ ] A new blank game's `verify` passes its one scenario.
- [ ] A new grid game's `verify` passes its four (the title's and the grid's three), and its CI runs it.
- [ ] Its `AGENTS.md` names `verify --guide` first under *The tools*.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the template's tests (`crates/cli/tests/it/builds.rs` or
  the template job) make a blank and a grid game and run `verify`.

## Completion notes
