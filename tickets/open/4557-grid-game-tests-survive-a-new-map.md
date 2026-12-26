---
id: "4557"
title: "A new grid game's tests play a map of their own, so its author's first new map fails one test, which says what to write"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["templates/shuyi-default/stages/top-down-grid/**", "evals/references/tic-tac-toe/**", "skills/shuyi-stage-grid/SKILL.md"]
---

# 4557 — A grid game's tests survive a new map

## Context

Found by the audit of 2026-12-22, twice, by reading. Nothing was run.

Changing `files/stage.map` is step 2 of the `shuyi-stage-grid` skill, so
it is among the first things an agent does in a new grid game. The tests
of the grid part
(`templates/shuyi-default/stages/top-down-grid/crates/game/`) hold facts
of the shipped map, though they are about something else:

| Test | What it needs of the map |
| ---- | ------------------------ |
| `tests/stage.rs:53` | open floor right of the start, a wall below that |
| `tests/stage.rs:325` | the piece at `(3,6)` after two steps |
| `tests/stage.rs:343` | the piece at x = 2 after one |
| `tests/stage.rs:436` | "12 tiles by 8, 2 piece(s)" |
| `tests/reload.rs:26` | the row `#...####...#` |
| `src/stages/top_down_grid.rs:469` | the same row |
| `src/stages/top_down_grid.rs:488` | the row `#.........>#` |

`tests/stage.rs:67` and `:108` may fail too: they always take the first
legal step on seed 5 and need an end within 500 steps. In `play.ron` the
first two scenarios hold the start tile, and the third the winning line,
so `cargo shuyi verify` fails as well.

One test is meant to fail:
`play_ron_plays_the_shipped_stages_shortest_winning_line`
(`stage.rs:250`), which prints the line to write. The others look like
broken error handling or a broken replay. The skill says nothing of them.
How many fail depends on the map: up to seven, and those two.

Two smaller things are in the same files. `let Command::Step(dir) = …` is
written out at `stage.rs:75`, `:115`, `:259` and `:410`, so a second
command gives four compile errors. And `reload.rs` is a program of its own
for one test, which links the game and the engine again at each edit.

No other ticket names the map. `tools_with(rows)` (`stage.rs:233`) already
lays a test's map over the files, so the way is there.

## Nick input

None.

## Scope

**In:**
- A constant map in `tests/stage.rs`, the shipped rows as they are today.
  `on_stage`, `on_stage_with_grid`, the run, scene, bot, crash-record and
  click tests play it through `BasicGame::over`. The bot test reads its
  map from the same game.
- `import_reads_the_stages_map` checks that the file reads as a map, not
  its size.
- The unit tests of `top_down_grid.rs` break a constant map text, not a
  row of the shipped file.
- `reload.rs`'s test moves into `stage.rs`, on the test map. The file
  goes. The tic-tac-toe reference's own `reload.rs`
  (`evals/references/tic-tac-toe/crates/game/tests/`) moves into its
  `stage.rs` the same way.
- Only these read `files/stage.map`: the map makes the stage, the stage is
  proved winnable, the import test, and `play.ron`'s line.
- `play.ron`: the first scenario drops the start tile. The second plays
  the first step of the winning line and drops the tile. The line's test
  checks the second and the third scenario, and its message prints both as
  they should be written. The test keeps its name.
- One function gives a command's key, with one `match` and no wildcard, so
  a new command is one compile error, with a comment on what to write.
- `test = false` on the base's `[[bin]]`, whose test program is empty.
- The skill's step 2 says what a new map fails, and where to write the
  line.
- **Either order with 2773:** if 2773 is done, its test of a bad map's
  line, column and code moves onto the test map too; if not, 2773 writes
  its test on the test map, and names `tests/stage.rs` in place of
  `tests/reload.rs`.

**Out (do not do):**
- Moving the stage's tools onto `BasicTools` (3762 does it).
- The tests that repeat the base's (4558 does it).
- The title's tests and the first picture (4085 does it).

## Implementation steps

1. Write the guard's CI step first, and list the tests that fail in it.
2. The constant map, then each test of the table.
3. `play.ron` and the line's test. The job's count of four scenarios
   stays.
4. The reference, `tools/imports.ron:369` if a path in it changes,
   `plans.golden` with `SHUYI_BLESS=1`, the skill.

## Acceptance criteria

- [ ] In CI's `templates` job (grid), after the gates, `files/stage.map` is
      replaced by a second valid, winnable map of another size and start.
      `cargo test --workspace --no-fail-fast` then fails exactly one test,
      the line's.
- [ ] Writing what that test prints into `play.ron` makes `cargo test` and
      `cargo shuyi verify` pass on that map. The step does this too.
- [ ] A grid game has two integration test programs, `it` and `stage`
      (three before).
- [ ] The tic-tac-toe reference still passes CI's `eval` job.
- [ ] The completion notes have a `Guard:` line naming the CI step, and
      list the test names before and after.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- The template's own tests, on the shipped map and on the second one.
- `cargo xtask skill-examples shuyi-stage-grid shuyi-test`, which change
  the same game.

## Completion notes

*(Filled in by the session that completes the ticket.)*
