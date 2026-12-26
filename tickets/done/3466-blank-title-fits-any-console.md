---
id: "3466"
title: "The `blank` template's title lays its rows out from the console's height, so a game with a short console keeps it"
type: feature
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-11-29
---

# 3466 — The `blank` title fits any console

## Context

Found by 2921's research (`docs/research/2921-where-snakes-lines-go.md`).
The `blank` template's title
(`templates/shuyi-default/base/crates/game/src/title.rs`) draws its box at
row 8, the name at 9, the subtitle at 12 and the play line at 15: rows of
the default console. `examples/snake`'s console is 15 rows (`ConsoleSpec::
text(50, 15)`, to fit the Playdate at scale 1), where row 15 is off the
screen, so snake rewrote the whole title (44 code lines) to move the rows
to 3, 4, 7 and 10, and to add one line on steering. A game on any short
console (a Playdate game, a game in a small window) does the same.

## Nick input

None.

## Scope

**In:**
- `title.rs`: the rows from `buf.height()`: the block (box, subtitle,
  play line) centred in the height, the help on the last row, as today on
  the default console (its snapshot unchanged there).
- A test that on a console of 15 rows every line is inside the buffer.
- `tools/line-budget.ron`: the `blank` cap stays (the change is a few
  lines); if the count passes it, the line moves into the engine instead
  (`AGENTS.md` rule 6).
- `examples/snake` keeps the base's title and adds its steering line
  (`title.steer`) as one row; its title snapshot may move by a row, which
  the PR shows.

**Out (do not do):**
- A title screen in the engine.

## Implementation steps

1. Lay the rows out from the height; keep the default console's picture.
2. Add the short-console test.
3. Move snake onto the base's title.

## Acceptance criteria

- [x] The template's title snapshot on its default console is unchanged.
- [x] On 15 rows, every line of the title is inside the buffer (a test).
- [x] `examples/snake/src/screens.rs`'s title is the base's plus its one
      line.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the 15-row layout.
- Snapshot: the default console's title, unchanged.

## Completion notes

- The `blank` template's title (`title.rs`) lays its rows out from the
  console's height: `block_top` centres the block (the box, the name, the
  subtitle and the play line, 8 rows) in the height, and the help stays on
  the last row. On the default console (48 × 24) the box is at row 8 and
  the play line at 15, as before; on 15 rows the box is at 3.
- Tests, in the template's `tests/it/main.rs`:
  `the_title_keeps_its_rows_on_the_default_console` (the rows of the name,
  subtitle, play line and help on 48 × 24, unchanged: 9, 12, 15, 23) and
  `every_line_of_the_title_is_inside_a_console_of_15_rows`. Run on games
  made with `shuyi new --template blank` and `--template grid` (the grid
  one has a play line).
- `examples/snake`'s title draws the base's layout, plus `title.steer` two
  rows under the play line. On its 15 rows the rows come out where they
  were (3, 4, 7, 10, 12), so its title snapshot didn't move.
- Deviation: the template has no title snapshot file; the default
  console's picture is held by the new rows test and the existing key
  colour test (play at row 15 of 24).
- The line budget: the `blank` cap (220) stays; a `blank` game counts 218 code
  lines (`cargo xtask template-lines`).

Book: none, the book's first chapter builds its own copy of the title (`site/tutorial/01-new`, plain strings and fixed rows to teach `y`), not the template's file, on the same 48 × 24 console.
Skills: none, no skill names the title's rows; a game's skills read its `title.rs`.
Behaviour: templates: a new game's title puts its block in the middle of the console's height, so a console shorter or taller than 24 rows moves it; on 24 rows it is where it was.
Follow-ups: none
