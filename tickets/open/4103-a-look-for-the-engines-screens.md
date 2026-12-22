---
id: "4103"
title: "A look for the engine's screens: fonts, a panel frame, a cursor, UI sounds, a backdrop and a transition over the palette themes, in a `.look.ron`, as the first form of 3235's look file"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2338", "2339"]
nick_input: none
completed:
---

# 4103 — A look for the engine's screens

## Context

Part of the sprint of 2026-12-15 (`docs/ROADMAP.md`, *The sprint of 2026-12-15*; [decision of 2026-12-14](../../docs/decisions.md#2026-12-14-a-one-week-sprint-toward-agent-made-games-that-look-finished)).

Every game's menus look like the same glyph terminal: the template's
`title.rs` draws the name in a box. A styled shell by default is the
cheapest visible improvement.

Colour roles already exist: `crates/assets/src/palette.rs`'s palette
themes, checked by `theme_problems`. This builds on them and adds what
they lack. 3235 plans "one look file restyles every engine screen";
this ticket creates the format, and 3235 (blocked by this one) grows
it rather than adding a second one.

## Nick input

`None.`

## Scope

**In:**
- A `.look.ron` asset kind: a palette theme by name, font ids, a panel
  frame (2338's nine-slice, 3249's frames), the cursor, menu sound
  names, an optional backdrop picture or tune, and a transition (2339)
  between screens.
- Read by the Options screen, the run screens and the key-bindings
  screen.
- **Either order with 3201:** if 3201 is done, its credits screen takes
  the look; if not, 3201 does.
- **Either order with 4102:** if 4102 is done, its HUD takes its colours
  from the look's palette theme; if not, 4102 does.
- **Either order with 4159:** if 4159 is done, the look file may set how
  dark the screen under the pause and the end of a run gets, and the pause
  menu's own rows take the look. If not, 4159 adds the strength where the
  look can read it.
- Three built-in looks: clean, retro and dark sci-fi.
- A `shuyi check` rule, and ADR-0007's parts: a `Format`, a fuzz-style
  test, the golden row (`look: ron`) and the fuzz registry's entry
  (`docs/formats.md`, *Fuzzing*).

**Out (do not do):**
- Per-widget styling. Layout (2329). Shaders (3237).

## Implementation steps

1. Add the asset kind in `crates/assets` with its `Format`, check rule, fuzz-style test, golden row and fuzz entry.
2. Thread the look through `Ctx` to the engine's screens.
3. Ship the three looks and goldens of each screen in each.

## Acceptance criteria

- [ ] Switching the look changes the pause, options and run-over goldens and nothing in the scene.
- [ ] A look naming a missing font fails `shuyi check` with a problem code.
- [ ] Each built-in look's text has a contrast of at least 4.5 to 1 with the colour behind it: the ratio of their relative luminances, (L1 + 0.05) / (L2 + 0.05), tested over the look's palette in integers.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

Frame-png goldens per look; a check test; a contrast unit test.

## Completion notes

*(Filled in by the session that completes the ticket.)*
