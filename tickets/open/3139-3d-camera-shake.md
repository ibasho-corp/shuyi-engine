---
id: "3139"
title: "3D camera shake: 2340's trauma shakes a 3D camera in position and rotation, under the player's reduced-motion setting"
type: feature
milestone: "Engine: 3D"
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3103", "3106", "2340"]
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

3106's Out excludes camera shake in 3D. What exists for the frame (2340 and
4153, both done):

- `FrameShake` (`crates/ui/src/frame/shake.rs`) keeps the trauma, lowers
  it by `SHAKE_DECAY_PER_S` a second in whole milliseconds, and hashes a
  direction from the time inside `offset`, in whole console pixels. It has
  no frequency, seed or number of steps to set.
- `Ctx::shake` moves the whole frame, menus over a 3D view included. The
  player's shake strength and reduced motion are applied in private code
  (`Effects::play` and `scaled`, `crates/ui/src/game/effects.rs`).

1120 (behind 3103) gives the 2D world camera a shake of its own from
`FrameShake`'s maths, under the same settings, moving only the drawn view.
A 3D camera follows the same rule.

Amended 2026-12-22 (audit): the 3D shake uses `FrameShake`'s own trauma,
decay and hash, as 1120's camera does, in place of a second set.

## Nick input

None.

## Scope

**In:**
- `FrameShake::sample(axis) -> i32` in `shuyi-ui`: today's hash of the
  axis and the time, from -1000 to 1000, for as many axes as asked.
  `offset` reads it for its two, so its values don't change. The camera
  multiplies it by the square of `trauma()` and by its own reach, and
  rounds once, in `Fx12`.
- `CameraShake3 { shake: FrameShake, pos, rot }` in `shuyi-3d`'s `draw`
  part: `pos` (`Fx12`) and `rot` (`Angle16`) are how far a full shake
  moves and turns the camera. It is advanced to each step's time in whole
  milliseconds and applied to the view's `Camera3` after the rig's pose,
  never to the rig, whose state is hashed.
- The settings come through one function in `shuyi-ui` that the frame's
  shake, 1120's camera and this one share: scaled by `shake_strength`,
  none under `Motion::Reduced` or with idle motion off. If 1120 left it
  private, make it public here.

**Out (do not do):**
- `Ctx::shake`, which stays the whole frame's: a game shakes the camera or
  the frame, and the docs say which to pick;
- how `offset` rounds a small shake (4155 does it);
- presets that shake a 3D camera (4104 has none);
- cinematic camera paths;
- shake in the simulation (it is view only);
- rumble (2408).

## Implementation steps

1. Read 3103, 3106, 1120 and 2340 and what they shipped (types, files,
   ADRs), and `shake.rs` and `effects.rs` as they are then; where a name
   below differs from the shipped one, the shipped one wins.
2. Split `sample` out of `offset`, with today's snapshot of the offsets
   unchanged.
3. Add `CameraShake3` and apply it to the view's camera, under the shared
   settings function.
4. Write the docs, and add it to a 3D example if the repository has one.

## Acceptance criteria

- [ ] With reduced motion on, with idle motion off, or at a shake strength
  of 0, the camera in the view equals the rig's pose.
- [ ] The same shakes asked for at the same steps give the same camera in
  two runs, and the camera is back at the rig's pose when `trauma()` is 0.
- [ ] While the 3D camera shakes, the frame's cells over the view don't
  move.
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
