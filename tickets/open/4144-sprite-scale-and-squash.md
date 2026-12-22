---
id: "4144"
title: "Squash and stretch: a sprite item scales in x and y around its pivot, and named motion presets give anticipation, impact and follow-through"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2335", "2135"]
nick_input: none
completed:
---

# 4144 — Squash and stretch

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Squash & Stretch, Anticipation, Follow-Through, Easing Curves, Juice.

2335 adds an angle and a pivot to sprite items; its Out excludes scale
and shear beyond `dest`. So a jump cannot squash on landing without a
game computing rects by hand. Anticipation and follow-through exist only
as the `Back` and `Elastic` eases of 2109.

## Nick input

None.

## Scope

**In:**
- `scale: (x, y)` on a sprite item, in 8.8 fixed point around 2335's
  pivot, in every painter and the raster.
- `shuyi_core::ease::motion`: presets built from 2135's sequences, each
  returning a scale pair and an offset per step: `squash(amount)` (area
  kept), `stretch_by_speed`, `anticipate(then)`, `overshoot_settle`,
  `pop_in` and `pop_out`.
- 4104's juice presets may name one. They honour reduced motion by
  shortening to a cut.

**Out (do not do):**
- springs with state (4303 has chains; 3270 declines them for values);
- mesh deform (2160);
- 3D.

## Implementation steps

1. Read 2335, 2135 and 2109 and what they shipped (types, files, ADRs)
   before writing anything; where a name below differs from the shipped
   one, the shipped one wins.
2. Add the scale to the item and the painters.
3. Add the presets.
4. Add them to the platformer example's jump and the docs.

## Acceptance criteria

- [ ] `squash` at any step keeps x times y within 1 percent of one.
- [ ] A sprite scaled (2, 1) about a bottom-centre pivot keeps its feet
  on the same pixel row.
- [ ] A scale of (1, 1) paints exactly as before.
- [ ] With reduced motion on, a preset returns its end value on the
  first step.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each preset's first, peak and last step.
- Snapshot / integration: a squashed sprite's golden on the window and
  the raster.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
