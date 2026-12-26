---
id: "2921"
title: "Research: where Snake's 1,300 lines go, which of them an engine part would take, and the number \"few lines\" means for it"
type: research
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-11-28
---

# 2921 — Research: where Snake's lines go

## Context

The end goal (2026-10-19, `docs/decisions.md`): an agent makes a game
"in under an hour and in few lines", and "every new API is judged
against it" (2524). Snake is that goal's own game: `evals/tasks/snake.ron`
asks for it with a 60-minute time box, and its reference is
`examples/snake` (2739).

The outside review of 2026-11-28 (2873's *Context*) put it plainly:
"'Few lines' isn't there yet. … The reference Snake is about 1,300
lines of game code before tests." Checked on `origin/main` at
`049b8cf6`: `examples/snake`'s Rust outside `tests/` and `#[cfg(test)]`
is about 1,340 lines, comments and blanks included (`src/screens.rs`
514, `src/rules.rs` 390, `src/tools.rs` 242, `src/lib.rs` 144, the rest
47). The `blank` template a new game starts from is capped at 220 code
lines (`tools/line-budget.ron`, 2512). Nobody has said which of the
other thousand or so an author should have to write, so "few" has no
number.

Places that look like more than snake's own rules, from the item list
alone (the research checks each):

- `screens.rs`: `Title`, `Pause` (with `PAUSE_ITEMS` and `dialog`) and
  `Over` are screens most small games write in the same shape;
  `Glyphs`, `Piece`, `Part` and `scene` paint units on a `MapScene`.
- `tools.rs`: `StageData`, `scene`, `events`, `session_of`, `seed_of`
  and the `GameTools` impl hand the game to the contract.
- `lib.rs`: `Own`, `own` and `game` load the game's own part.
- `rules.rs`: the terrain constants, `MapFormat` and `turns_of` beside
  `Snake`'s own `TickSim`.

Related: 2511 (the short path), 3413 (names agents guess), 2787 (the
arcade template part, which a real-time grid game will start from).

**Either order with 2787:** if 2787 is done, count over the `arcade`
base `evals/tasks/snake.ron` then names, and say what 2787's part
already took; if not, count over `blank`, as the task does today, and
mark which rows 2787's part will take, so that its session can check
its part against them.

**Either order with 3464:** if 3464 is done, write the target this
research sets in the comment above snake's row in
`tools/eval-lines.ron`; if not, nothing to do (3464 records today's
count, and copies the target from this research if it is done by
then).

## Nick input

None.

## Scope

**In:**
- `docs/research/2921-where-snakes-lines-go.md`: a table of every item
  in `examples/snake`'s Rust outside tests, with its code lines (by
  `template_lines::count`, the counter 2512 uses) and one of four
  labels:
  - **game**: snake's own rules or looks, which any engine leaves to
    the author;
  - **real-time grid**: what any game on a grid in real time writes
    (2787's part, or a kit);
  - **every game**: what any game writes in the same shape (an engine
    part, as 2511 did for the short path);
  - **tools**: what hands the game to the contract and the eval.
- For each group of **real-time grid**, **every game** and **tools**
  rows, the engine change that would take it, and whether an open
  ticket already plans it (`grep -rnw '<name>' tickets/open`).
- A follow-up ticket, in the same PR, for each change no open ticket
  plans, each small enough for one PR.
- A target: snake's code lines over its base once those changes land,
  and the same for `box-pushing` and `tic-tac-toe`'s references
  (`evals/references/`) where the same groups apply.

**Out (do not do):**
- Changing `examples/snake` or the engine. This ticket measures and
  writes tickets.
- The arcade part itself (2787).
- Data files (`files/*.ron`): the eval counts them, but they are
  written in the engine's formats and not code. The research names
  them in one line with their total.
- Lines in tests: Snake's tests are the engine's proof, not an
  author's cost.

## Implementation steps

1. Count `examples/snake` with `template_lines::count` per file, then
   per item (a short script, kept in the research doc's appendix).
2. Label each item, reading the code. Where a label is a judgement,
   say why in a few words.
3. For each non-**game** group, search `tickets/open` and the engine's
   crates for what already does it or plans it.
4. Write the follow-up tickets with the `write-ticket` skill, each
   naming this research.
5. Write the target, with the arithmetic shown.

## Acceptance criteria

- [x] The research doc's table covers every item in `src/`,
      `build.rs` and `examples/tools.rs`, and its line total equals
      `template_lines::count` over the same files.
- [x] Each non-**game** group names an open ticket or a follow-up
      ticket written in this PR.
- [x] The target for snake is a number with its arithmetic, and the
      other two references have one each or a line saying why not.
- [x] `docs/README.md` links the research doc (`check-docs`).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- None: a research ticket. The counting script is in the doc's
  appendix, so a later session can run it again.

## Completion notes

`docs/research/2921-where-snakes-lines-go.md`: every top-level item of
`examples/snake`'s Rust outside tests (63 rows), its code lines by a copy
of `template_lines::count` (the appendix's script, which fails unless each
file's sum is the counter's), its label, what takes it, and what is left.

- **937 code lines**, not about 1,300: the review's and the ticket's
  figures counted comments and blank lines. 313 are snake's own (game),
  223 real-time grid, 240 every game, 161 tools.
- **Target:** 410 code lines over the `arcade` base with 2787, 3255 and
  the seven new tickets; about 510 over `blank` without 2787; about 898
  today. Box-pushing about 920 of its 971; tic-tac-toe none, and why.
- Data files: 171 lines in 9 files, named in one line.

Deviations:

- 2787 isn't done, so the rows are counted over `blank` and the rows its
  part will take are marked `2787` in the table; 2787's clause on 2921
  became a **From 2921** line naming them, and it gained clauses with
  3273 and 3274.
- 3464 isn't done: nothing written in `tools/eval-lines.ron` (it doesn't
  exist yet). 3464's clause on 2921 became a **From 2921** line with the
  targets to copy.
- Rows the `blank` template already gives (its `lib.rs` shape, `main`,
  `build.rs`, `examples/tools.rs`) are marked **base** (2511, done)
  rather than an open ticket: nothing is left to plan for them.
- `docs/README.md` already covers the doc: the map links the folder
  `research/`, which `check-docs` accepts for every file in it.
- **Left** is an estimate per row, read from the code; the sums are exact.
- 2558 gained a clause with 3465, and 2351 one with 3275.

Book: none, a research page and tickets; no public API changes.
Skills: none, no schema, template, format or problem code changes.
Guides: none, no new direction, module or move.

Follow-ups: 2162, 2298, 3273, 3274, 3275, 3465, 3466
