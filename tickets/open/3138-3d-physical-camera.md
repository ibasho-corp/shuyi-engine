---
id: "3138"
title: "A physical camera for 3D views: focal length and sensor size give the field of view, and aperture, shutter and ISO drive depth of field, motion blur and exposure"
type: feature
milestone: "Engine: 3D"
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3106", "3125", "3136", "3137"]
nick_input: none
completed:
---

# 3138 — A physical camera for 3D views

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Physical Camera (Aperture, Shutter, ISO), Cine Camera, Focal Length /
Sensor Size, EV100 Exposure.

3106's `CameraPose` has `fov_y` only. Unreal's Cine Camera and Unity's
physical camera let a scene be framed in a photographer's numbers, which
is the vocabulary people prompt with.

Amended 2026-12-22 (audit): 3125's EV100 blocks this ticket, and the
field of view is the vertical one 3106 takes, from the view's aspect.

## Nick input

None.

## Scope

**In:**
- `Lens { focal_mm, sensor_mm, f_stop, shutter, iso, focus }` in
  `shuyi-3d`, with `Lens::pose_parts()` giving the field of view, the
  depth of field's blur, the motion blur's length and an EV100 value for
  3136 and 3125. `Lens::fov_y(aspect)` gives 3106's vertical field of
  view from the sensor's width and the view's aspect.
- Named sensors (full frame, Super 35) and a few stock lenses as
  constants.
- A docs page with the same scene at 24, 50 and 135 mm.

**Out (do not do):**
- a camera rig or crane (3122);
- cinematic camera paths;
- lens breathing.

## Implementation steps

1. Read 3106, 3121, 3125, 3136 and 3137 and what they shipped (types,
   files, ADRs) before writing anything; where a name below differs from
   the shipped one, the shipped one wins.
2. Add `Lens` and its conversions.
3. Wire it into the view's effects.
4. Write the docs page.

## Acceptance criteria

- [ ] At 16:9, 50 mm on a 36 mm sensor gives a horizontal field of view
  of 39.6 degrees (a `fov_y` of 22.9 degrees) within one unit of
  `Angle16`.
- [ ] Halving the f-stop doubles the blur circle and adds two stops of
  light in a test.
- [ ] A view without a `Lens` paints as before.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each conversion against a worked value from a photography table.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
