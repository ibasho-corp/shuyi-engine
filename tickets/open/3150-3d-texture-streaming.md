---
id: "3150"
title: "3D textures streamed by need: mip levels loaded as a surface comes near, under a memory budget, and a research note on virtual texturing"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3104", "3119"]
nick_input: none
completed:
---

# 3150 — 3D textures streamed by need

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Streaming, Texture Streaming, Memory Streaming, Mipmapping, Virtual
Texturing, Runtime Virtual Texturing.

ADR-0128 loads asset groups in steps and 3119 streams chunks of a scene.
Every texture of a loaded chunk is in memory at full size, so a large
place is bounded by its textures.

## Nick input

None.

## Scope

**In:**
- The pack stores a 3D texture's mip levels apart (ADR-0128's groups); a
  texture is usable from its smallest levels.
- Each frame the painter reports the level each visible texture wants
  (from distance and screen size); a streamer loads and drops levels
  under `texture_budget_bytes` from the target profile, a few per frame.
- The debug view shows the budget and what is waiting.
- `docs/research/3150-virtual-texturing.md`: whether sparse virtual
  textures and a run-time virtual texture for terrain (3155) are worth
  building here, with a recommendation and a ticket if so.

**Out (do not do):**
- building virtual texturing;
- streaming meshes (3119);
- 2D atlases (2222).

**Estimated size:** about 1,100 lines (code 650, tests 300, docs 150).

**Split:** past 1,000 lines, split off the research note into a ticket
of its own.

## Implementation steps

1. Read 3104, 3119 and ADR-0128 and what they shipped (types, files,
   ADRs) before writing anything; where a name below differs from the
   shipped one, the shipped one wins.
2. Split the levels in the pack format, with its golden row.
3. Write the wanted-level report and the streamer.
4. Add the debug lines.
5. Write the research note.

## Acceptance criteria

- [ ] Flying over the bench scene, texture memory stays under the budget
  and a near surface reaches its full level within the measured frames.
- [ ] A texture never shows nothing: its smallest level is drawn while
  the rest loads.
- [ ] The pack's bytes are the same on two builds.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the wanted level at its bounds; eviction order.
- Snapshot / integration: the fly-over's memory trace.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
