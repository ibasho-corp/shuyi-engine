---
id: "4312"
title: "A level in layers and pieces: named data layers a game turns on and off, and a level placed inside another as an instance"
type: feature
milestone: "Engine: real time"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["1124"]
nick_input: none
completed:
---

# 4312 — A level in layers and pieces

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Data Layers, Level Instances, World Partition / Streaming (what a layer
loads), Open World Streaming, Modular Assets.

3343 streams map levels and 2221 saves scenes with prefab instances.
Nothing lets one place have a day and a night dressing, or a house built
once and placed ten times as a level.

Amended 2026-12-22 (audit): this is about maps only, so ECS scenes (2221)
are neither in scope nor a blocker, and 3343 has an either-order clause.

## Nick input

None.

## Scope

**In:**
- `layers: [{ name, on }]` in a map: every object and tile
  layer belongs to one; a game turns a layer on or off by a command, and
  an off layer's things do not exist for the rules.
- `LevelInstance { level, at, turn }`: a level placed in another, loaded
  with it, its ids made unique by a prefix; nested to a fixed depth.
- Tiled's and LDtk's own layer and world features map onto them where
  they can (said in the docs).
- **Either order with 3343:** if 3343 is done, its level loading skips
  the layers that are off, read from the game's state and never from the
  camera; if not, nothing to do (3343 skips them).

**Out (do not do):**
- instances and nesting of ECS scenes (2221) and overrides (2294);
- named layers in ECS scenes, a follow-up of 2221 if a game asks;
- 3D scenes beyond what 3115 reads;
- editing.

**Estimated size:** about 750 lines (code 400, tests 250, docs 100).

## Implementation steps

1. Read 1124, and 3343 if it is done, and what they shipped (types,
   files, ADRs) before writing anything; where a name below differs from
   the shipped one, the shipped one wins.
2. Add layers to the formats and the command.
3. Add level instances.
4. Document both.

## Acceptance criteria

- [ ] Turning a layer off removes its things from queries and from the
  frame, and the state hash changes.
- [ ] The same house placed twice has two sets of distinct ids.
- [ ] A level that places itself is a problem code.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: id prefixing; the depth bound.
- Snapshot / integration: a town's state with a layer on and off.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
