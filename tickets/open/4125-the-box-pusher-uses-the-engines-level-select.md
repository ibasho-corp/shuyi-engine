---
id: "4125"
title: "The box pusher uses the engine's level select"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: in-progress
blocked_by: ["4123"]
nick_input: none
completed:
---

# 4125 — The box pusher uses the engine's level select

## Context

Split off 4123 at its **Split** point (steps 4 and 5): 4123 built
`LevelSelect`, `LevelWon`, `LevelProgress` and their view and painter in
`crates/ui/src/screens/levels.rs` (817 counted lines with their tests),
and this ticket moves the book's project onto them.

The release smoke test's task asks for "a menu of the levels"
(`evals/tasks/box-pushing.ron`), and the outside review of 2026-12-16
found the result long for a Sokoban. In the reference
(`site/tutorial/10-ship`), the level menu and the progress it keeps are
140 of 975 code lines: `levels.rs` (101) and `progress.rs` (39). The
engine's `LevelSelect` does both: a game hands it a level count and a
function that opens a level, the board pops with the engine's
`LevelWon`, and the select keeps the furthest level as a `LevelProgress`
under the storage key `progress` (`saves-and-settings.md`, *How far the
player got*; `games-and-screens.md`, *The engine's own screens and
widgets*).

**Beside it:** 4124 (an `action_set!` macro) also edits steps 05 to 10's
`action.rs`, `options.rs` and `stages.rs` and their patches; it was
further along on 2026-12-16 and lands first, and this ticket
re-records the steps on top of it (edit each step's folder, then
`cargo xtask tutorial-steps --record NN` in order). If 4124 isn't on
`main` when this starts, base the branch on `t4124-action-set-macro`
and say so in the PR. Chapters 06 and 07 keep within the book's word
caps where `cargo xtask check-book` holds them, or a raised cap says
why on its row.

## Nick input

None.

## Open questions

- Q1 [technical] What does the book's chapter 07 (saves) teach once the engine keeps the progress? | default: what `LevelSelect` keeps and where (`saves-and-settings.md`, *How far the player got*), and a game's own `SaveFormat` shown in prose with a link to that page. Step 07 adds no `progress.rs` | settled by agent: the default; step 07's code is its tests alone (the furthest level kept and a new select starting there, a damaged save read as none), and the chapter reads them
- Q2 [technical] Does step 06 keep a level menu of its own to teach results between screens, or teach them on the board's `LevelWon` alone? | default: the board's `LevelWon` and the engine's `uncovered`, read in `LevelSelect`'s docs; the chapter's *A result* section keeps its anchor | settled by agent: the default
- Q3 [fact] Is 4124 on `main`? | settled by doc: no, its PR (#1020) is open; this branch is based on `t4124-action-set-macro` with `main` merged in (for 4123), as *Beside it* says
- Q4 [fact] The criterion's 975: is it still the reference's count? | settled by doc: 3464's *From 4124 (done)* line: 4124 took it to 898, so the criterion reads "at least 110 fewer than 898"
- Q5 [technical] Step 07 added `ron` for `progress.rs`; with that file gone, where does `ron` come in? | settled by agent: in step 09, whose `tools.rs` is the first code to read RON itself; the lock groups follow (`LOCK_GROUPS` in `crates/xtask/src/tutorial_steps.rs`), as a step whose dependencies change moves to a group of its own
- Q6 [technical] What becomes of the try `all-open`, which edited the menu's `levels.rs`? | settled by agent: it goes, with its pictures; no line of the game's code locks the levels any more. Chapter 08, which showed the menu's Options item, follows too (`with_options`)

## Scope

**In:**
- The book's steps 06 to 10 use `LevelSelect`: `levels.rs` and
  `progress.rs` go, the board pops `shuyi::ui::screens::levels::LevelWon`,
  `stages.rs`' first screen and screen list push
  `LevelSelect::new(count, open).with_options(option_rows)` (from step
  08, where the options come in), and the levels' English stays in
  `en.ron` under the engine's keys (`levels.title`, `levels.level`,
  `levels.options`, `levels.help`). Patch steps 06 and 07, and
  re-record 06 to 10 (`cargo xtask tutorial-steps --record 06` and so
  on).
- The project's tests (`tests/board.rs`, `tests/it`) read the engine's
  `LevelSelect` (`focus(ctx)`, `furthest(ctx)`) and
  `LevelProgress::furthest(storage, "progress")`.
- Chapters `06-levels.md` and `07-save.md` rewritten, keeping their
  anchors or moving them, with their checks and exercises; the
  playgrounds' `rust` lists and `site/tutorial/tries.toml` follow the
  files that go.
- `tools/eval-lines.ron`'s box-pushing row, if 3464 is done.

**Out (do not do):**
- Any change to `LevelSelect` itself (4123): a gap found in it is a
  ticket of its own.
- Level to level with checkpoints, and save slots: 3611 and 3276.

**Estimated size:** about 650 lines (the patches 250, the project's
tests 80, the chapters 300, the tries and the eval row 20).

## Implementation steps

1. Read `crates/ui/src/screens/levels.rs` and its tests, the project's
   `levels.rs`, `progress.rs`, `stages.rs`, `board.rs` and
   `tests/board.rs` at each step, and chapters 06 and 07.
2. Step 06: drop `levels.rs`, the board pops the engine's `LevelWon`,
   `stages.rs` pushes `LevelSelect`. Record it, then edit and record
   07 to 10 in turn, each keeping its own additions (07's progress test,
   08's options and sounds, 09's tools, 10's app info).
3. Rewrite chapters 06 and 07 and their checks; move the `try_it`
   pictures that showed the menu's code.
4. `cargo xtask tutorial-steps --check`, the project's tests at each
   step, and `cargo xtask tutorial-tries`.

## Acceptance criteria

- [ ] `site/tutorial/10-ship` has no `levels.rs` and no `progress.rs`,
      and its code lines are at least 110 fewer than 898 (4124's count;
      Q4).
- [ ] The smoke task's checks still pass on the reference
      (`cargo xtask eval-reference --all` in CI).
- [ ] `cargo xtask tutorial-steps --check` passes. If 3464 is done,
      box-pushing's row is lowered.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Snapshot / integration: the tutorial's `tests/board.rs` and `tests/it`
  walk-through pass at every step; winning level 1 opens level 2 and a
  new `LevelSelect` over the same storage starts there.

## Progress

- Orient done (Q1 to Q6 settled); branch on 4124's with `main` merged. Next: step 06.
- Steps 06 to 10 on `LevelSelect`, recorded; `ron` moved to step 09 with the lock groups; chapters 06 to 08, the glossary and the tries' list rewritten. Each step's fmt, clippy and tests pass, `tutorial-steps --check` passes. Next: render the tries, gates.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
