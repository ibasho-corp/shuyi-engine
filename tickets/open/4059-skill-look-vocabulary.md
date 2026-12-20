---
id: "4059"
title: "A shipped skill for how a game looks: the lighting and composition vocabulary, each term tied to the engine's data an agent would change"
type: feature
milestone: After MVP
tier: 2
model: fable-5.2 / gpt-6.3-astra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4059 — A shipped skill for how a game looks

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Practical Lights, Motivated Lighting, Three-Point Lighting, Rim Light,
Bounce Card / Fill Light, Kelvin Color Temperature (as a choice),
Environmental Storytelling, Composition, Leading Lines, Value Hierarchy,
Color Scripting, Silhouette Readability, Scale Reference, Set Dressing,
Clutter / Props, Juice.

These terms of the list are not engine features: they are what an art
director says. No skill or guide in `skills/` or `docs/guides/` teaches
any of them; lighting comes up once, in `shuyi-stage-grid`. An agent
told to make a level read well has no page that turns the words into
edits.

## Nick input

None.

## Scope

**In:**
- A shipped skill, `skills/shuyi-look/`: a short `SKILL.md` and
  reference pages, one per group (light, composition, colour, dressing).
  Each term gets two or three sentences on what it means and then what
  to change in a Shuyi game today: the map's named `light` and a light
  per tile (3286), palette roles, world layers and parallax, the
  placeholder art kit, `frame_png` to look at the result.
- Where a term needs something not built yet, the page says which ticket
  (2328, 2369, 4137, 3117 and so on) and what to do until then; `cargo
  xtask check-links` keeps those ids alive.
- A worked example: one small stage before and after, with the edits
  listed and both pictures made by `frame_png`.
- The skill's entry in the pack's index and in `shuyi docs`' search.

**Out (do not do):**
- engine features;
- a lint for any of it (4060);
- modelling advice (4061).

## Implementation steps

1. Read the `document` skill, `skills/shuyi-stage-grid/SKILL.md`,
   `skills/shuyi-import-art/SKILL.md` and `docs/guides/`.
2. Write the skill and its pages, each term checked against what the
   engine can do now.
3. Make the worked example and its pictures.
4. Run `cargo xtask docs-rules`, `check-links` and `check-context`.

## Acceptance criteria

- [ ] Every term this ticket takes has a heading in the skill with at
  least one concrete edit or a named ticket.
- [ ] `shuyi docs "rim light"` finds its page.
- [ ] The worked example's two pictures are made by a command in the
  page, and the skill examples gate runs it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- The skill examples gate (the `run-gates` skill) on the worked example.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
