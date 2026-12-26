---
id: "2773"
title: "Every error of a stage's files names the file with its folder and its code in check: the grid template, Snake and Trails"
type: bug
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2773 — Every error of a stage's files names the file with its folder and its code

## Context

Found by the skill pack's authors (1134), writing `shuyi-stage-grid`'s
worked example: on a new grid game, `cargo shuyi check` lost the line,
column, code and folder of a map's errors, where `import` kept them.

**2792 (done) fixed the first half.** In the grid template,
`rules::parse_map` returns `Vec<ContentError>`, the stage's `own` names
the file with `bundle.display_path(MAP)`, and a missing map is
`ContentError::not_found` (`SH2003`). `shuyi-stage-grid`'s skill and
worked example expect `check`'s error on `files/stage.map` at its line.

**It fixed one instance of a class.** Read from the code on 2026-12-22,
six errors still name a file by its bare constant, so `check` calls one
file two names in one game, and the bare one isn't a path in the game's
folder:

| Where | Names |
| ----- | ----- |
| `prove_stage`, the two problems (`templates/shuyi-default/stages/top-down-grid/crates/game/src/stages/top_down_grid/tools.rs:112-122`) | `stage.map` |
| Snake's `own` (`examples/snake/src/lib.rs:89`) | `board.map` |
| Trails' `own`, three problems (`examples/trails/src/lib.rs:109-118`) | `arena.map`, `tuning.ron`, `tile.png` |

`Formats::load_all`, a few lines above in both examples, already names
the same files `files/…`. The tests hold the bare names in place:
`crates/game/tests/stage.rs:275`, `:296` and `:317` in the template, and
`examples/trails/tests/it/tools.rs:111`. The tutorial's steps, the site's
snippets and Hello, Grid's `loading.rs` already use `display_path`.

These errors have no code either: `Stage::new`'s problems (goals, pieces,
a piece off the floor) in the template's `own`, `Snake::new`'s,
`Arena::new`'s, the tuning's, and Trails' missing tile.

Amended 2026-12-22 (audit): the work 2792 already did is out, the fix covers
the whole class (`prove_stage`, Snake and Trails among it), and what the
tests expect follows the grid tickets that may land first.

## Nick input

None.

## Scope

**In:**
- **The template's `own`** gives `Stage::new`'s problems
  `codes::OUT_OF_RANGE` (`SH2010`).
- **`prove_stage`** takes the name to show (`file: &str`) and puts it on
  both problems. The stage's `Own` keeps the map's shown name, read in
  `own`, so the proof needs only the game's part, not the bundle.
- **Snake's `own` and Trails' `own`** name each file with
  `bundle.display_path(..)`. The rules' refusals get `SH2010`. Trails'
  missing tile keeps its text and gets `codes::MISSING_FILE` (`SH2003`).
- **The guard:** in each of the three games, a test that breaks every
  file its `own` reads, one at a time (and the proof, in the template),
  and asserts that each error's `file` starts with the layer's name and
  has a code. The proof's own two problems have no code, since they are a
  verdict on the stage, not on the file's text.
- **The tests that hold the bare name** (the table's paragraph) expect the
  shown one. The template's `tools_with` lays its map over the game's as
  a layer named `over`, so there it is `over/stage.map`.
- **A test of `check`** (the contract's, over the stage's `Tools`, as
  `tests/stage.rs` calls it) on a map with an unknown character finds its
  line, column and `SH2008`.
- **The skill `shuyi-stage-grid`:** its worked example (`example.ron`)
  expects `SH2008` and the column from `check` too, and `SH2010` for the
  second goal. *When it fails* says `SH2010` where it says "an error and
  no code", and keeps "no code" for a stage that can't be won.
- **The plans' golden file** (`crates/cli/src/template/plans.golden`),
  if the template's edit changes it: `SHUYI_BLESS=1 cargo test -p
  shuyi-cli --lib template`.
- **Either order with 4547:** if 4547 is done, a map's `SH2008` messages
  list the names and the nearest one: expect those words; if not, expect
  today's words, and 4547 changes them.
- **Either order with 4557:** if 4557 is done, the stage's tests play a
  map of their own and `tests/reload.rs` is part of `tests/stage.rs`:
  write this ticket's test of a bad map there, on that map; if not, 4557
  moves this ticket's test onto its map.

**Out (do not do):**
- Hello, Grid: its errors already name their files;
- the hex grid template part (2771 follows this ticket by its own
  clause);
- new codes: `SH2003`, `SH2008` and `SH2010` exist;
- lines for `Stage::new`'s problems: they are about the whole map (two
  goals), not one tile.

## Implementation steps

1. Write the guard test in the template, Snake and Trails. See each fail.
2. Change the template's `own`, `Own` and `prove_stage`, then its tests.
3. Change Snake's and Trails' `own`, and Trails' test.
4. Make a game with `cargo run -p shuyi-cli -- new <dir> --template grid
   --engine-path .`, break its map three ways (a character, a second goal,
   a walled-in piece), and look at `cargo shuyi check --json`'s answers.
5. Update the skill and its worked example, and run it (`cargo xtask
   skill-examples shuyi-stage-grid`). Write the golden file again.
6. Run the gates and `cargo xtask template-lines --check`.

## Acceptance criteria

- [ ] On a new `grid` game, `cargo shuyi check` answers a map's unknown
      character on `files/stage.map` with its line, column and `SH2008`,
      two goals on `files/stage.map` with `SH2010`, and a walled-in piece
      on `files/stage.map`.
- [ ] A tuning Trails refuses, and a board Snake refuses, are answered on
      `files/tuning.ron` and `files/board.map` with `SH2010`.
- [ ] The guard test in each of the three games fails when a bare
      constant is put back (tried once, said in the notes' `Guard:` line).
- [ ] 2792's checks still hold (its tests in the template's
      `top_down_grid.rs` and the reload test).
- [ ] `shuyi-stage-grid`'s worked example passes, and so does
      `check-skills`.
- [ ] The book's chapter is updated (2802), or the completion notes have
      a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the guard in the template's game crate, in Snake and in
  Trails; `check` over the stage's `Tools` on a bad map.
- Integration: CI's `templates` and `skills` jobs.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
