---
id: "4005"
title: "The first scores: box-pushing, snake and one finished-looking grid game, each made by an agent and graded"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: sign-off
completed:
---

# 4005 — The first scores

## Context

The sprint of 2026-12-15 was to measure how far an agent gets with today's
engine, before and after. It ended with no such run. On 2026-12-21 the
`eval-results` branch holds two runs of tic-tac-toe and nothing else.
Box-pushing and snake wait for no ticket, have references that pass every
check, and were never run there. The only other run by a real agent is the
release smoke test (`evals/smoke/91fefa9b.md`).

This ticket was first a 12-hour brief for a top-down action game. Its shots,
waves and boss are parked (D-2026-12-16.6), so such a run would measure what
the engine doesn't have yet. The first release is for turn-based and grid
games (D-2026-12-01.6), so the long run makes one of those. The action brief
is kept as a second task that waits.

What decides how a run is made and shown:

- The agent eval runs Claude Code on Nick's plan, started by hand
  (D-2026-12-14.14 and the rules beside it). Tic-tac-toe's run cost an
  estimated $3 of the plan and took 8 minutes.
- The long run follows D-2026-12-14.8: its log, score and game stay private
  unless Nick says it is good enough to show. The task file is committed.

## Nick input

**Sign-off** before each run, as it uses their plan. Ask once for all three:

> May three agent runs go on your Claude plan? Two short ones (a box
> pusher and a snake, an hour each at most), whose results go on the
> eval page like tic-tac-toe's. And one long one, up to 4 hours: a
> complete grid game from a short brief, kept private.
>
> - **Yes, all three (recommended).**
> - **Only the two short ones.**
> - **No.**

Nick may also start the two short ones: *Actions*, *Agent eval*, *Run
workflow*, `task` the id, `runs` 1.

## Scope

**In:**
- **Two short runs** of `agent-eval.yml` on `main`, `box-pushing` and
  `snake`, one each, with their records on `eval-results`.
- **`evals/tasks/finished-grid-game.ron`**, a new task: an original
  turn-based game on a grid that looks finished. It has a title with
  Continue and settings, a HUD, three levels and a last foe, music and
  sound, and a web build. `time_box_minutes: 240`. The prompt names each
  action, screen and piece of scene data a check reads. The checks are the
  grader's own: the gates, the web build, and scene checks for the title,
  the HUD's values, the level's number and the last foe's defeat.
- **`evals/tasks/action-game.ron`**, the brief this ticket had (a top-down
  action game with weapons, waves and a boss), with `reference: None` and
  `waits_for: ["3610", "2187"]`, so it is listed and never graded.
- **One long run** of the first, in a fresh folder outside the repository,
  by the release smoke test's method, with nobody answering. It is graded
  with `eval-grade`, and with `frame_png` pictures of its title, its first
  level and its last one. Its log and its game stay in the runner's output
  folder.
- **Each miss names a ticket**, an open one or a new one (`write-ticket`).

**Out (do not do):**
- A judge that scores the look, and grading the run again with it: 4257.
- The local runner (3992), a page on the site (2885), a demo recording
  (2863), and another engine or another agent (2935, 3432).
- `cargo xtask eval-run` on Nick's machine.

**Estimated size:** about 300 lines (the two tasks 170, tests 80, docs 50).

## Implementation steps

1. Ask Nick.
2. Start the two short runs, wait for their records, and read their misses.
3. Write the two task files. `cargo xtask eval-grade` on a plain game from
   the task's template must parse the long one and fail its scene checks.
4. Make the long run, grade it and take the pictures.
5. File or name a ticket for each miss.

## Acceptance criteria

- [ ] `eval-results` holds a run of `box-pushing` and one of `snake`, and
      the notes give their verdicts.
- [ ] Both new tasks parse. A plain game fails every scene check of
      `finished-grid-game`, and `action-game` is listed as waiting.
- [ ] The long run was made and graded, or Nick said no to it and the notes
      say so. The notes say where its private folder is, and give its score
      only if Nick has said the run may be shown.
- [ ] Every miss of the three runs names a ticket.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- The eval's tests over the task files (they read every one).

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
