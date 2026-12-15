---
id: "4005"
title: "The overnight eval: a one-line brief for a complete 2D action game, a 720-minute box, a rubric, and the baseline run on today's engine"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4005 — The overnight eval and its baseline

## Context

Part of the sprint of 2026-12-15 (`docs/ROADMAP.md`, *The sprint of 2026-12-15*; [decision of 2026-12-14](../../docs/decisions.md#2026-12-14-a-one-week-sprint-toward-agent-made-games-that-look-finished)).

Every task in `evals/tasks` has a 60-minute box and grades a toy
(box-pushing, snake, tic-tac-toe, and a platformer task with no
engine to make it on yet).
Nick's rule is to assume nothing about Shuyi being ahead
(*Parity with the other engines*), so the sprint measures its gap
before and after. 3716 measures orchestration over a 30-item brief; this
is one line into a whole game, and shares 3716's grader where the scores
overlap.

**Results stay private** unless Nick says a run is good enough to show
(decision of 2026-12-14). The task and rubric are committed; a run's
log, score and game are kept out of the public repository, in the
runner's output folder outside the checkout, until he signs one off
(2885). Misses are engine work and are filed as ordinary tickets.

Runs use Claude Code only for now (Codex maybe later).

## Nick input

`None.`

## Scope

**In:**
- `evals/tasks/overnight-action.ron`: the brief (an original top-down
  action game with a title, Continue and settings, a HUD with health,
  ammunition, weapon slots, an objective line and a waypoint marker,
  three levels and a boss with a health bar, particles, music, sound and
  voiced lines, playable on the web), `time_box_minutes: 720`, and checks
  through 2524's grader plus scene checks for the title, the HUD values,
  the level count and the boss event.
- A rubric for a blind vision judge over 4003's sheet (as 3432's `from`).
  The baseline runs before 4003 lands, so it is graded on the contract
  checks and on `frame_png` pictures of its title and first level; once
  4003 is done, its sheet is judged too and the baseline graded again.
  The baseline runs before 4003 lands, so it is graded on the contract
  checks and on `frame_png` pictures of its title and first level; once
  4003 is done, its sheet is judged too and the baseline graded again.
- The baseline: one run of up to 4 hours on today's `main`, by the
  release smoke test's method, through Claude Code, in a fresh folder
  outside the repository, with no input. Graded; its log kept private.

**Out (do not do):**
- The local runner (3992, from 2525). The demo recording (2863).
  Bevy, Godot and Codex arms.

**Estimated size:** about 600 lines (task and rubric 250, grader changes 200, tests 150).

## Implementation steps

1. Write the task and rubric; 2524's grader must accept them (`cargo xtask eval` dry check).
2. Run the baseline in a fresh folder with no input.
3. Grade it; keep the log (hours, tokens, tool calls, MCP calls against source reads, score) outside the repository.
4. File each miss with write-ticket, or name the existing ticket.

## Acceptance criteria

- [ ] The task parses and grades a stub game to a score.
- [ ] The baseline was run and graded. The completion notes say so and where the private log is kept, and give the score only if Nick has said the run may be shown.
- [ ] Each miss is a ticket or names an existing one.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

The eval xtask's tests on the new task file.

## Completion notes

*(Filled in by the session that completes the ticket.)*
