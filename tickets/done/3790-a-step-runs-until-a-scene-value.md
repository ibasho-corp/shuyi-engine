---
id: "3790"
title: A session's step can run until a value of the scene matches, within a number of frames
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-13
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

- [x] An `until` that matches stops at the matching frame, and the
      answer says so.
- [x] One that doesn't stops at `max_frames`, and the answer says so.
- [x] Two runs of the same script answer the same.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Integration: match, no match, an unknown path, on an example game.
- Property: same script, same answer.

## Completion notes

- `step` takes `until: { path, equals }` and `max_frames`: after the
  script, it runs whole frames until the scene's data at `path` (a JSON
  Pointer, read as `scene`'s `path` is, `session::at_pointer`) equals
  `equals`, at most `max_frames` (at most `run::MAX_IDLE_FRAMES`), then
  the `frames` idle frames. The value is read before each frame and after
  the last, and only while an `until` runs. The answer's `until` holds
  `met` and the `frame` it stopped at.
- A path that names no value on any frame read answers what ran, not ok,
  with `SH0005` and an error naming the path and the keys found. A path
  that isn't a JSON Pointer, `until` without `max_frames` and
  `max_frames` without `until` are refused with `SH0001`, playing
  nothing. Over the live link `until` is refused: the link carries no
  scene.
- Tests: `run_until` over a test session whose data counts its frames
  (match, no match, an unknown path, a scene that opens on the way) and a
  property that the same `until` answers the same and stops at the first
  match or at `max_frames`; the host's `step` answer and its refusals; and
  on Hello, Grid over MCP, a move that stops on the frame the hero's `x`
  is 2, the same frame after a `reset`, one that never matches and an
  unknown path.
- Deviation: the ticket wrote `until` as "a script step". It is `step`'s
  input instead, beside `frames`, in exactly the ticket's JSON
  (`{"until": {…}, "max_frames": N}`): a script's steps are
  `shuyi_platform::script::Step`, played by the Harness, the live link
  and capture plans, none of which has a scene (the CLI's `Session`
  builds it), so a step there could not read one.
- `top_screen` as a condition did not fall out naturally (it is not in
  the scene's data), so it is left out. No ticket: the ticket made it
  optional, and a later condition ticket can take it.
- The tool list's budget (`TOOLS_LIST_BUDGET`, which only goes down)
  had no room for the new fields: `until`'s and `max_frames`' schema
  words are left to `STEP`'s description, `STEP` is said shorter, and
  `Answering`'s schema words (in `step`, `scene` and `events`) are cut to
  a line each; its rustdoc keeps the whole of it.
- Contract: additive (`cargo xtask contract`: no break), `VERSION` stays
  62, with the new fingerprint's line in `schemas/versions.json`.
  `docs/contract.md`'s `step` row says it.
- Book: `tools-for-agents.md` says how to step `until` a value.
- Skills: `shuyi-test`'s live loop (step 8) shows `until`.
- Guides: none; no direction, module or move is added.
- Behaviour: shuyi-cli: `step`'s answer gains `until` when asked; no
  other answer changes.
- No break.
- Coordinated: intent sent to the sessions of 3952, 2420, 2644, 3785, 3297, 3773, 2177, 3819, 2179, 3781, 3371 and 3787
- Coordinated: 3773 (#919 and this PR share mcp.rs, schemas, contract.md, the book, `shuyi-test` and the tool list's budget, on different lines; the second to land merges main, regenerates the schemas, replaces its own fingerprint line and reruns the budget test)
- Coordinated: 3785 (shares mcp.rs, host.rs, schemas, contract.md and the budget; this PR lands first, 3785 merges after)
- Coordinated: 3781 (shares host.rs's `step` and docs/contract.md; this PR lands first, and 3781's `play -> Result` answers before the `until` runs)
- Coordinated: 3952 (both edit docs/contract.md, different sections)
- Follow-ups: none
