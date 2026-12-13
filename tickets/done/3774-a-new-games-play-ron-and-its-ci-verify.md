---
id: "3774"
title: "A new game has a play.ron: the template writes its scenarios, its AGENTS.md says to read the guide first, and its CI runs verify"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: ["3475"]
nick_input: none
completed: 2026-12-13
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

- [x] A new blank game's `verify` passes its one scenario.
- [x] A new grid game's `verify` passes its four (the title's and the grid's three), and its CI runs it.
- [x] Its `AGENTS.md` names `verify --guide` first under *The tools*.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the template's tests (`crates/cli/tests/it/builds.rs` or
  the template job) make a blank and a grid game and run `verify`.

## Completion notes

- The base part writes `play.ron`: a placeholder `about`, empty `win`
  and `lose`, and one scenario, "the title opens". The grid stage's part
  writes its own `play.ron` (no `about`), which the template's RON merge
  adds to the base's: its `win` (`/scene/data/outcome/Won` exists) and
  `lose` (`.../Caught` exists), and three scenarios: the stage starts,
  one step, and the shortest winning line. A grid game has four, a blank
  game one; both pass on games made by `shuyi new` from this checkout.
- The winning line is `solve`'s on seed 0, 14 steps (`Right` ×3, `Up`,
  `Right` ×4, `Up`, `Right` ×2, `Up` ×3), not the first one I guessed
  (`Up` ×5, `Right` ×9), which also wins. A new test of the stage,
  `play_ron_plays_the_shipped_stages_shortest_winning_line`
  (`crates/game/tests/stage.rs`), runs `solve` and fails, printing the
  line, unless `play.ron` plays it: a changed map can't leave the
  scenario stale silently.
- The base `AGENTS.md` opens *The tools* with "read `cargo shuyi verify
  --guide` first", and lists `verify` in the tools' table and the gates;
  the base `ci.yml` runs `cargo shuyi verify` after the tests.
- The engine's `templates` CI job runs `verify` in each new game and
  checks with jq that it passed as many scenarios as the template's parts
  wrote (`SCENARIOS`: 4 for grid, 1 for blank). That is the integration
  test the ticket asks for, in the template job rather than `builds.rs`.
- `crates/cli/src/template/plans.golden` re-blessed for the new files.
- `cargo xtask template-lines --check`: ok, unchanged in kind.
- Docs: `docs/templates.md` (what the grid part writes), the book's
  *Testing* page, and the skills `shuyi-new-game` (read the guide first;
  its worked example now checks `AGENTS.md`, `verify --guide` and
  `verify`, and `cargo xtask skill-examples shuyi-new-game` passes) and
  `shuyi-gates` (verify among the gates). Guides in `docs/guides/`: none
  needed, no new direction, module or move.
- Searched the game: `gh search code --repo ibasho-corp/visions-of-shuyi
  "play.ron"` finds only a replay record of that name in its tests; the
  game isn't made from the template, so nothing in it changes.
- No break: no public item changed.

Book: updated, `site/content/learn/book/testing.md`.
Skills: updated, `shuyi-new-game` and `shuyi-gates`.
Behaviour: shuyi-cli: `shuyi new` writes a `play.ron` at a new game's root, and the new game's CI and `AGENTS.md` gates run `cargo shuyi verify`.
Follow-ups: 3784 (a private-files run keeps their text out of the public CI log, for every gate `verify` included: CodeRabbit on #911)
Coordinated: 2107 (#907 changes `plans.golden`'s `shuyi.ron` hashes: whoever lands second merges main and re-blesses it, never hand-merges)
Coordinated: 2171 (#901 adds its own section to the book's *Testing* page: whoever lands second merges main and keeps both)
Coordinated: 3772 (its `crew` jobs and this ticket's `templates` job are apart in `.github/workflows/ci.yml`)
