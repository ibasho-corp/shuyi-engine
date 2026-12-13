---
id: "3790"
title: A session's step can run until a value of the scene matches, within a number of frames
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3790 — A step runs until a scene value

## Context

The harness audit of 2026-12-13 (see 3945's Context), on general tools
over narrow ones. A session's `step` script
(`crates/cli/schemas/session.step.input.json`) has keys, pad, act,
wait, crank, debug and drop; nothing waits on the game's state. To reach
"the hero has landed", "the dialog closed" or "turn 5", an agent loops
`step` with a guessed `wait` and a `scene` read each round: a round trip
and an answer per guess. `scene` already reads one value by JSON Pointer
(`path`), so a condition is a small generalisation of what exists.

It stays deterministic: it runs whole frames of the headless game, and
its limit is in frames, not wall-clock.

## Nick input

None.

## Scope

**In:**
- A script step `{"until": {"path": "<JSON Pointer>", "equals": <value>},
  "max_frames": N}` (and `top_screen` as a condition, if it falls out
  naturally). It runs frames until the scene's value at `path` equals
  the value or `N` frames have run.
- The answer says which happened and at which frame; an unknown `path`
  is a problem code naming it.
- The schema, `STEP`'s description (one sentence), `docs/contract.md`,
  and the `shuyi-test` skill's loop.

**Out (do not do):**
- Conditions other than equality (a later ticket, if wanted).
- Wall-clock limits.

## Implementation steps

1. Read the script runner (`crates/cli/src/mcp/` and the harness it
   drives) and `scene`'s `path` reading.
2. The step, reading the scene each frame only when an `until` runs.
3. The schema, contract version (additive), docs, skill.

## Acceptance criteria

- [ ] An `until` that matches stops at the matching frame, and the
      answer says so.
- [ ] One that doesn't stops at `max_frames`, and the answer says so.
- [ ] Two runs of the same script answer the same.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: match, no match, an unknown path, on an example game.
- Property: same script, same answer.

## Completion notes
