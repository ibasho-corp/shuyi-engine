---
id: "4103"
title: "A look for the engine's screens: fonts, a panel frame, a cursor, UI sounds, a backdrop and a transition over the palette themes, in a `.look.ron`, as the first form of 3235's look file"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5 / gpt-6.1-terra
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
this is that file's first form, and 3235's note says it grows this
file rather than adding a second one.

## Nick input

`None.`

## Scope

**In:**
- A `.look.ron` asset kind: a palette theme by name, font ids, a panel
  frame (2338's nine-slice, 3249's frames), the cursor, menu sound
  names, an optional backdrop picture or tune, and a transition (2339)
  between screens.
- Read by the Options screen, the run screens, the key-bindings screen,
  3201's credits and 4102's HUD colours.
- Three built-in looks: clean, retro and dark sci-fi.
- A `shuyi check` rule and a golden row.

**Out (do not do):**
- Per-widget styling. Layout (2329). Shaders (3237).

## Implementation steps

1. Add the asset kind in `crates/assets` with its check rule and golden row.
2. Thread the look through `Ctx` to the engine's screens.
3. Ship the three looks and goldens of each screen in each.

## Acceptance criteria

- [ ] Switching the look changes the pause, options and run-over goldens and nothing in the scene.
- [ ] A look naming a missing font fails `shuyi check` with a problem code.
- [ ] Each built-in look meets the text-contrast bound 4003 uses.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

Frame-png goldens per look; a check test; a contrast unit test.

## Completion notes

*(Filled in by the session that completes the ticket.)*
