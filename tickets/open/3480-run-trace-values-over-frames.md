---
id: "3480"
title: "`run --trace`: scene values read every frame, answered as a series with their jumps, drift and the frame they settle, for jitter and feel"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3480 — Values over frames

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

## Nick input

None.

## Scope

**In:**
- `RunInput` and MCP `step` gain `trace: Vec<String>` (JSON Pointers
  into the scene's data, at most 8) and `jump: Option<i64>`:
  - after the script, each of the `frames` frames is played one at a
    time and each pointer is read;
  - `RunOutput.trace` holds, per pointer:
    - `values`, by frame (`null` where nothing is there; numbers as
      read; other values as their JSON);
    - for numbers: `min`, `max`, `changes`;
    - `jumps`: frames where `|Δ|` > `jump`;
    - `reversals`: sign changes of Δ, the overshoot count;
    - `settled`: the first frame after which the value never changes
      again, or `null`.
  - All integer arithmetic. A JSON float is refused with `SH0001`
    ("trace reads integers"; the core has none, ADR-0002).
- `--trace <pointer>`, `--jump N` on `run` and `scene`.
- `skills/shuyi-perf` (feel and jitter) and `skills/shuyi-test`, and
  `docs/contract.md`.

**Out (do not do):**
- Traces over the live link (no scene there).
- Charts: a series is data; `frame-png` shows pictures.

## Implementation steps

1. Read `contract/run.rs`'s frames loop and `Session::scene`.
2. Add the fields, the per-frame loop and `Trace` with its analysis in
   `contract/run/trace.rs`, with unit tests on series.
3. Flags, schemas, `versions.json`, MCP `step`, docs.

## Acceptance criteria

- [ ] On Hello, Grid, `--keys Right --trace /hero/x --frames 10` gives
      ten values, with `changes: 1` and `settled` at the move's frame.
- [ ] A series 0, 5, 9, 11, 10, 10 gives `reversals: 1`, `max: 11`,
      `settled` at its fifth frame; with `--jump 4`, two jumps.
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
