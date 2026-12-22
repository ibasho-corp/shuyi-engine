---
id: "3160"
title: "3D animation retargeting: a clip made for one skeleton plays on another by a bone map and the two rest poses, at bake time"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["3110"]
nick_input: none
completed:
---

# 3160 — 3D animation retargeting

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Retargeting.

Free animation libraries come on one skeleton and a game's characters on
another. No ticket moves a clip across.

## Nick input

None.

## Scope

**In:**
- `shuyi bake --retarget <clip> --from <skeleton> --to <skeleton> [--map
  file]`: maps bones by name with common aliases (a table in the tool)
  or by the map file, converts rotations through the rest poses, scales
  the root's travel by leg length, and writes a clip for the target.
- A report of unmapped bones.
- The humanoid alias table covers the names glTF exporters commonly
  write (listed in the docs).

**Out (do not do):**
- retargeting at run time;
- fixing foot slide after it (3158's foot placement helps);
- 2D rigs.

**Estimated size:** about 750 lines (code 400, tests 250, docs 100).

## Implementation steps

1. Read 3102 and 3110 and what they shipped (types, files, ADRs) before
   writing anything; where a name below differs from the shipped one,
   the shipped one wins.
2. Write the mapper and the rest-pose conversion.
3. Add the command and its report.
4. Document it.

## Acceptance criteria

- [ ] A clip retargeted onto its own skeleton is equal to the source
  within one unit.
- [ ] A T-pose clip lands as the target's T-pose even when the rest
  poses differ (A-pose to T-pose).
- [ ] An unmapped bone is reported by name and keeps its rest pose.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the rest-pose conversion on a two-bone chain.
- Snapshot / integration: a retargeted clip's golden hash.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
