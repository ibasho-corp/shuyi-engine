---
id: "3817"
title: "The .dlg walk tells a step's block part, and texts_with_ids_mut tells a line from a caption"
type: feature
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-11
---

# 3817 — The `.dlg` walk tells a step's block part, and `texts_with_ids_mut` tells a line from a caption

## Context

1. **The game ticket:** game#1476
   (`github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1476-dlg-walk-part-index-and-line-texts.md`),
   found by game#1408's engine-friction review after it moved the game's
   `.dlg` checks onto 2289's `ParsedScene::walk` and `Scene::texts_mut`.
2. **The job:** a check that follows a scene's branches needs to know
   whether a step plays when an `@if` holds or in its `@else`; a pass that
   changes the lines' texts and keeps something per line needs to tell a
   line from a caption.
3. **The friction numbers** (the game's `docs/engine/friction.md`, the
   1408 row): estimate 30, measured 146 added (−181 removed), a refactor
   with no ratio; outcome 2 (engine ergonomics) for both. The game compares
   each step's line with the line of the `@else`'s first step, and tells a
   line from a caption by the address of its text.
4. **The generic shape:** `StepAt` says which part of its innermost
   block a step is in; a sibling of `Scene::texts_mut` gives each text with
   its line id, `None` for a caption.
5. **A game that isn't tactics:** a farming game's check that a
   villager's `@if met_mayor` `@else` lines never name the mayor wants the
   part; its voice plan or a translation memory kept by line id wants the
   lines alone.

## Nick input

None (Nick agreed to the engine change in the game session, 2026-12-11).

## Scope

**In:**
- `StepAt::part: Option<usize>`: a `@choice`'s option by its place, an
  `@if` block's first part 0 or its `@else` 1; `None` at depth 0.
  `StepAt` is `#[non_exhaustive]`, so the field breaks nothing.
- `Scene::texts_with_ids_mut(|id: Option<&LineId>, text: &mut String|)`:
  `texts_mut`'s order, with each line's id and `None` for a caption.
- The `shuyi-dialogue` skill names both.
- The game's PR that moves the pin follows this one.

**Out (do not do):**
- A callback on entering each part: the part index on every step is
  enough, and a walk that wants the change sees it on the part's first step.

## Implementation steps

1. The field and the method in `crates/assets/src/dialogue/walk.rs`.
2. Tests in `crates/assets/src/dialogue/tests/walk.rs`; the skill.

## Acceptance criteria

- [x] A walk of a nested scene gives each step the part it is in.
- [x] `texts_with_ids_mut` gives each line its id, in the order of
      `Scene::lines`, and each caption `None`, even where a caption's text
      equals a line's.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `walk_tells_which_part_of_its_innermost_block_each_step_is_in`,
  `texts_with_ids_mut_gives_each_line_its_id_in_the_order_of_lines_and_a_caption_none`,
  and the method's doctest.

## Completion notes

Added `StepAt::part` and `Scene::texts_with_ids_mut`, with two tests and a
doctest; the `shuyi-dialogue` skill names both. The game's PR for game#1476
moves the pin and drops its two `engine-friction: 1476` workarounds (its
dialogue tests pass unchanged against this change).

Breaking: none (a field on a `#[non_exhaustive]` struct and a new method).

Book: no chapter covers the walk; the `shuyi-dialogue` skill does.

Skills: `shuyi-dialogue` updated.

Game: game#1476 moves the pin and adopts both.

Follow-ups: none.
