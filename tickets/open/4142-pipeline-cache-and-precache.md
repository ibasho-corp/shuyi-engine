---
id: "4142"
title: "Shaders ready before they are needed: a game's pipelines are made while it loads, from a recorded list"
type: feature
milestone: "Engine: in-house platform"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["3325", "2327"]
nick_input: none
completed:
---

# 4142 — Shaders ready before they are needed: a game's pipelines are made while it loads

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Shader Caching, PSO Precaching.

3325 makes its own pipelines at start. With 2327 a game adds shaders,
and each new pipeline is compiled the first time it is drawn, which is a
hitch in play. Making them during loading, from a list recorded in an
earlier play, removes the hitch on every backend.

A cache of compiled pipelines on disk is not in this ticket:

- As far as we know, wgpu's pipeline cache works on Vulkan alone and is
  made through an `unsafe` function. (Not checked against the pinned
  version: step 1 does.) 3325 forbids `unsafe` in `shuyi-gpu`, and
  ADR-0136 §3 tries DX12 first on Windows.
- The slow start that was measured is elsewhere: 4.0 s of DX12's 4.4 s
  first start went to the surface and the adapter, and later runs took
  1.6 s (`docs/research/3034-replacing-macroquad.md`).

So the term Shader Caching is met by the driver's own cache, and the docs
say so.

Amended 2026-12-22 (audit): the cache file is out, the list is recorded
where the game is really drawn, and a count replaces the timed criterion.

## Nick input

None.

## Scope

**In:**
- **The list.** `shuyi run --watch --record-pipelines` writes the keys of
  the pipelines a play in the window made into the game's folder. It
  needs `--watch`: a plain `run` is headless and makes none, so the flag
  alone is refused, saying why.
- **A key** is data that holds on any adapter and driver: the shader's id
  and the hash of its text, the blend, and whether it draws to the screen
  or to a target. The screen's own format is filled in at load, as it
  differs by adapter. A key whose shader changed or is gone is skipped
  with one log line.
- **Loading.** The pack carries the list, and loading (ADR-0128's steps)
  makes the pipelines before the first frame, a few per step.
- **A late count.** A pipeline made after loading is logged once with its
  key, and `perf`, on a build the session is attached to, shows how many
  there were.

**Out (do not do):**
- a cache of compiled pipelines on disk (Context). Look at it again only
  if the late count is 0 and a measured load still spends over 100 ms on
  pipelines;
- the miniquad backend;
- the web (the browser caches for itself; say so in the docs);
- shader variants pruned at build.

**Estimated size:** about 450 lines (code 230, tests 150, docs 70).

## Implementation steps

1. Read 3325, 2327 and ADR-0128 and what they shipped (types, files,
   ADRs) before writing anything; where a name below differs from the
   shipped one, the shipped one wins. Check in the pinned wgpu's docs
   which backends its pipeline cache serves and whether it needs
   `unsafe`, and write the answer in the notes. If it is safe and serves
   DX12, write a ticket for the cache file.
2. Add the key and the recording.
3. Add the loading step.
4. Add the late count and the docs.

## Acceptance criteria

- [ ] With the recorded list packed, a replay of that session makes 0
  pipelines after loading; without the list, the same replay makes at
  least 1. It plays where `shuyi-gpu` draws (the capture mode in the
  `render` job), not in a headless `run`.
- [ ] A list recorded with one screen format loads with the other.
- [ ] A list naming a changed shader, and one naming a missing shader,
  load with one log line for each key skipped.
- [ ] `run --record-pipelines` without `--watch` is refused, saying why.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the key; a changed and a missing shader; random bytes as a list
  never panic.
- Snapshot / integration: the late-pipeline count of a replay, with the
  list and without.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
