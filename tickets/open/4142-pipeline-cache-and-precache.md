---
id: "4142"
title: "Shaders ready before they are needed: the wgpu renderer keeps a pipeline cache on disk, and a game's pipelines are made during loading from a recorded list"
type: feature
milestone: "Engine: in-house platform"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3325", "2327"]
nick_input: none
completed:
---

# 4142 — Shaders ready before they are needed

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Shader Caching, PSO Precaching.

3325 makes its own pipelines at start. With 2327 a game adds shaders,
and each new pipeline is compiled the first time it is drawn, which is a
hitch in play. Nothing caches compiled pipelines between runs.

## Nick input

None.

## Scope

**In:**
- A pipeline cache file per adapter and driver in the platform's cache
  folder, loaded at start and saved on exit, through wgpu's pipeline
  cache where the backend has one; a stale or corrupt file is dropped,
  never trusted.
- `shuyi run --record-pipelines` writes the list of pipeline keys a play
  session made into the game's folder; the pack carries it, and loading
  (ADR-0128's steps) makes them before the first frame, a few per step.
- A hitch counter: a pipeline made after loading is logged once with its
  key, and `shuyi perf` shows the count.

**Out (do not do):**
- the miniquad backend;
- the web (the browser caches for itself; say so in the docs);
- shader variants pruned at build.

**Estimated size:** about 800 lines (code 450, tests 250, docs 100).

## Implementation steps

1. Read 3325, 2327 and ADR-0128 and what they shipped (types, files,
   ADRs) before writing anything; where a name below differs from the
   shipped one, the shipped one wins.
2. Add the cache file with its validity check.
3. Add the recording and the precache step.
4. Add the counter and the docs.

## Acceptance criteria

- [ ] A second start with a warm cache makes its pipelines in less than
  half the first start's measured time on the CI runner.
- [ ] A cache file from another driver version, and a truncated one, are
  ignored with one log line.
- [ ] After a recorded list is packed, a replay of that session logs
  zero late pipelines.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the cache key; the validity check.
- Snapshot / integration: the late-pipeline count of a replay.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
