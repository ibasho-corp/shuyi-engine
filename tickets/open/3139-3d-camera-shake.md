---
id: "3139"
title: "3D camera shake: 2340's trauma shakes a 3D camera in position and rotation, under the player's reduced-motion setting"
type: feature
milestone: "Engine: 3D"
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3106", "2340"]
nick_input: none
completed:
---

# 3139 — 3D camera shake

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Camera Shake, Screen Shake (in 3D).

3106's Out excludes camera shake in 3D and names no follow-up. 2340
gives 2D a shake with trauma, a strength setting and reduced motion.

## Nick input

None.

## Scope

**In:**
- `CameraShake3 { trauma, pos, rot, frequency, seed }` applied to a
  `CameraPose` in the view only, from the noise 2340 uses.
- It reads the same `shake_strength` and reduced-motion settings as
  2340, and 4104's juice presets drive it in a 3D view.

**Out (do not do):**
- cinematic camera paths;
- shake in the simulation (it is view only);
- rumble (2408).

## Implementation steps

1. Read 3106 and 2340 and what they shipped (types, files, ADRs) before
   writing anything; where a name below differs from the shipped one,
   the shipped one wins.
2. Add the shake to the view's camera step.
3. Honour the settings.
4. Add it to the 3D example and the docs.

## Acceptance criteria

- [ ] With reduced motion on, the pose is unchanged.
- [ ] The same seed and frame give the same offset; trauma decays to
  zero in the configured steps.
- [ ] The state hash of a run with shake equals the one without.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the decay and both ends of the strength setting.
- Snapshot / integration: one shaken frame's golden.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
