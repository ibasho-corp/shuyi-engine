---
id: "3480"
title: "`watch`: scene values read on every frame of a step or run, answered with their changes, jumps and the frame they settle, and each game event with its frame, for jitter and feel"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["3469"]
nick_input: none
completed:
---

# 3480 — Watching values over frames

## Context

Arcane's live debug session (`runtime/testing/debug.ts`, v0.26.0) uses
`debugScript().holdKey("d",60).release().measure("post-stop",180,"camera")`
with the analysers `detectJumps`, `maxDrift` and `isStable`. Its
changelog says it turned a 150-line camera-jitter test into about 30
lines.

Shuyi's agent sees:
- a value now (`scene --path`);
- a picture over time (`frame-png --every --count`, 2514);
- frame times (`perf`).

It has no number over frames. "Does the camera overshoot when the hero
stops? Does the score ever go down? When does the cursor settle?" each
needs a Rust test.

Amended 2026-12-22 (audit): one input, `watch`, covers the script's frames
and the idle ones, and the frames of game events came here from 3469.

## Nick input

None.

## Scope

**In:**
- **`watch: Vec<String>`** on `RunInput`, `scene`'s input and MCP `step`
  (at most 8 JSON Pointers into the scene's data), with
  `jump: Option<i64>`. Each frame of the script and each idle frame is
  looked at through 3469's `Session::play_each`. The answer's `watched`
  holds, per pointer:
  - the value before the step, and each change as `{frame, value}` (at
    most 600 changes in all; `watched_dropped` counts the rest);
  - for integers, `min`, `max`, `changes`, `reversals` (sign changes of
    the delta, the overshoot count) and `settled` (the first frame after
    which the value never changes again, or `null`);
  - `jumps`, the frames where |delta| > `jump`, when `jump` is given.
  All integer arithmetic. A JSON float is refused with `SH0001` ("watch
  reads integers"; the core has none, ADR-0002). Flags: `--watch
  <pointer>`, `--jump N`. `answer: "new"` leaves `watched` as it is.
- **Game events with their frames:** while a step plays frame by frame, a
  game event first seen after frame N gets `frame: N`
  (`session::Event::Game` gains `frame: Option<u32>`, left out when
  unknown; check the Rust side with `cargo xtask api`).
  `events_by_frame: true` turns frame by frame on for this alone. Without
  `watch`, `events_by_frame` or an event condition, a step plays as today.
- `skills/shuyi-perf` (feel and jitter) and `skills/shuyi-test`, and
  `docs/contract.md`.

**Out (do not do):**
- Watching over the live link.
- Charts: a series is data; `frame-png` shows pictures.
- Keeping the game's events across calls (4533 does it).

## Implementation steps

1. Read 3469's `Session::play_each`, `contract/run.rs`'s frames loop and
   `Session::scene`.
2. Add the fields and the look at each frame, with the analysis in
   `contract/run/watch.rs` and unit tests on series.
3. The events' frames.
4. Flags, schemas, `versions.json`, MCP `step`, docs.

## Acceptance criteria

- [ ] On Hello, Grid from `--stage --seed 0`, `--keys "Enter Right
      Enter" --watch /hero/x --frames 10` gives the value before and one
      change, on the frame a hand-walked Harness gives (the worker first
      checks that these keys move the hero from the stage's opening
      scene).
- [ ] A series 0, 5, 9, 11, 10, 10 gives `reversals: 1`, `max: 11`,
      `settled` at its fifth frame, and with `--jump 3` two jumps.
- [ ] A script with a `debug` or a `drop` step plays under `watch`.
- [ ] With `events_by_frame: true`, Hello, Grid's game events each have a
      frame, and the frames never fall.
- [ ] A pointer naming nothing gives `null`s and a limit line, not an
      error.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the analysis on fixed series.
- Integration: Hello, Grid through `run` and MCP `step`.

## Completion notes
