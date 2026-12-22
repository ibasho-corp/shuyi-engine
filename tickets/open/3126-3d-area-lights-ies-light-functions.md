---
id: "3126"
title: "3D area lights and shaped lights: rect and disc lights by linearly transformed cosines, IES profiles, and a light function on any light"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3116", "3117"]
nick_input: none
completed:
---

# 3126 — 3D area lights and shaped lights

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Point / Spot / Rect / Area Lights (the rect and area part), LTC Area
Lights, IES Light Profiles, Light Functions / Gobos / Cookies (light
functions).

3117's Out excludes area lights and names no follow-up. It gives spot
and directional lights a cookie image, but no light can run a function
over time, and no light reads a maker's IES file.

## Nick input

None.

## Scope

**In:**
- `Light::Rect { size }` and `Light::Disc { radius }`, shaded with
  linearly transformed cosines (the lookup tables baked by `shuyi bake`
  from the published fit, MIT; checked with `cargo deny` if a crate
  carries them).
- An `ies` asset kind as a format plugin (ADR-0007): the IESNA LM-63
  text file read into a 1D or 2D profile image, with a fuzz-style test
  and a golden row.
- `function: Some(id)` on a light: a WGSL material function of 3123's
  kind that scales the light by position and time, with flicker and
  pulse built in as data for targets without custom shaders.
- Each is plain view data painted by `shuyi-app-3d` in a fixed order,
  with a CPU reference in 3103's raster where cheap and an entry in the
  target profile's `limits` (3017) otherwise.

**Out (do not do):**
- shadows from area lights (3127 takes soft shadows);
- area lights in the software raster beyond a point-light stand-in,
  listed in `limits`;
- 2D lights (4137).

**Estimated size:** about 1,150 lines (code 600, tests 350, docs 200).

**Split:** past 900 lines, split off IES profiles (the second bullet)
into a new ticket.

## Implementation steps

1. Read 3116, 3117 and 3123 and what they shipped (types, files, ADRs)
   before writing anything; where a name below differs from the shipped
   one, the shipped one wins.
2. Bake the LTC tables and add the two light kinds.
3. Add the IES format, its fuzz test and golden row (`docs/formats.md`,
   *Fuzzing*).
4. Add light functions and the two built-in ones.
5. Write the docs page.

## Acceptance criteria

- [ ] A rect light over a rough and a smooth floor matches its golden;
  the highlight keeps the light's shape on the smooth one.
- [ ] An IES file with a narrow beam lights a wall in the profile's
  shape; a malformed file is a problem code, not a panic.
- [ ] A flicker function with a seed gives the same intensities on every
  run.
- [ ] A profile without area lights lists them in `limits`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the LTC lookup, the IES parser.
- Property: the IES reader never panics on arbitrary bytes.
- Snapshot / integration: goldens of each light kind.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
