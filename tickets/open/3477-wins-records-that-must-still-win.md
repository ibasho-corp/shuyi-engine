---
id: "3477"
title: "A play.ron scenario can replay a winning record, and verify fails when the record no longer wins"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3477 — A scenario can replay a winning record

## Context

Found by the 2026-11-28 comparison with Vitric. `vitric gate` makes a
winning recording a delivery certificate: it is replayed, must end as it
says, and is refused at ship time if it doesn't.

Shuyi has `replay`, which runs a record twice and names the first step
whose hashes differ, and golden tables of hashes (2116). Neither asks
**whether the known way through the game still wins after this change.**
A hash golden breaks on any change, even an intended one. `replay` passes
a record that now loses. A record stamped by another build is refused
(`SH3007`), so every content change strands the records.

**Changed on 2026-12-21:** this ticket planned a file `wins.ron` and an
operation `prove`. 3475 (done) has since built the place for it: a game's
`play.ron` holds scenarios, and `cargo shuyi verify` plays them, in every
game's CI already. So a win is one more kind of scenario, and there is no
second file, no second command and no second CI step.

## Nick input

None.

## Scope

**In:**
- **A `Scenario`** (`crates/cli/src/contract/verify.rs`) takes `record:
  "wins/stage-1.record"` in place of `steps:`, with:
  - `outcome: "Won"`, required with `record:`: the game's word for how
    the run ends: the whole text of `ReplayRun::outcome`, or for a turn
    game its name up to its fields (`replay` answers `Won { turn: 12 }`);
    a tick game's words are compared whole;
  - `within: 40`, optional: the most steps it may take.
  - `record:` with `steps:`, `start:` or `until:` is refused, naming the
    scenario.
- **`verify` replays it** through `GameTools::replay` with `any_stamp`.
  The stamp is reported, never refused: a win is meant to outlive
  changes. It passes when the run ends with `outcome` within `within`.
  `expect` reads the end state's data. A failure says at which step play
  ended and what it ended with.
- **Writing one:** `verify --write <record> --scenario <name>` adds the
  scenario with the outcome the record reaches now, keeping the file's
  comments (`shuyi_assets::ron_text`). The record may come from a solver
  line, a playtest try (2544) or a soak (2527).
- **Before a release:** `shuyi.ron`'s `export` part gains `wins: bool`,
  `false` by default. When true, `export --release` replays the
  scenarios with a `record:` first, and refuses on a failure with a
  problem code of its own (the first free `SH3nnn`), naming them. Nothing
  is built.
- The grid stage's `play.ron` gets the stage's solved line as such a
  scenario, and Hello, Grid keeps two. The CI that runs `verify` plays
  them with no new step.
- `verify --guide` names a record scenario. `skills/shuyi-test`,
  `skills/shuyi-ship`, `skills/shuyi-debug-replay` (a failed win is a
  record to bisect) and `docs/contract.md`.
- **Either order with 3472** (held keys, pointer and wheel steps):
  nothing passes between the two. If 3472 is done or not, a record holds
  the rules' commands, never a script's steps.
- **Either order with 3476** (`shuyi solve`): if 3476 is done, a test
  writes a scenario from its `record`, and the outcome is compared with
  its `outcome_matches`; if not, 3476 adds that test, and the comparison
  is written here, for 3476 to use.
- **Either order with 3485** (the playtest agent's skill): if 3485 is
  done, check that its text on `verify` is right about records; if not,
  nothing to do (3485 writes it when it lands).

**Out (do not do):**
- Perturbing wins to find what breaks them: 3478.
- Whole-game session records (screens, music).
- Checks in the middle of a win: the soak's invariants (2527) check every
  step.

**Estimated size:** about 600 lines (code 250, tests 250, docs and data
100).

## Implementation steps

1. Read `contract/verify.rs`, `contract/replay.rs` (`ReplayInput`,
   `turns`, `ticks`, the stamp check) and `contract/export.rs` (how
   `check --target` refuses).
2. The scenario's new fields, their checks and the replay.
3. `--write`, then the export's gate with its code and page.
4. The grid stage, Hello, Grid, the schemas, the docs and skills.

## Acceptance criteria

- [ ] Hello, Grid's two wins pass. With the goal tile made a wall in a
      test copy of the stage, the first fails, naming the step play
      stopped at and that there was no outcome.
- [ ] `outcome: "Won"` passes on Hello, Grid, whose outcome is
      `Won { turn }`.
- [ ] A record stamped by an older build plays, and its stamp shows in the
      answer.
- [ ] A scenario with both `record:` and `steps:` is refused by name.
- [ ] With `wins: true`, `export linux --release` on a game with a failing
      win is refused with the new code before building.
- [ ] `verify --write` from a playtest try's record writes a scenario that
      then passes, and leaves the file's comments.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the scenario's fields and refusals; verdicts on fake replays.
- Integration: Hello, Grid; the export's refusal on a temporary game; the
  template's gates.

## Completion notes
