---
id: "4815"
title: "check --target measures the smallest text by the height of its capitals when a game says it"
type: feature
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2027-01-01
---

# 4815 — check --target measures the smallest text by the height of its capitals when a game says it

## Context

A request from a game on the engine.

1. **The game ticket:** game#0903. It is not a blocker of this one.
2. **The job in one sentence:** the check says whether a player can read
   the text, not how tall the font's box is.
3. **No friction review:** a check that passes what a store may refuse.
4. **The generic shape:** `TargetSetting::text_px`
   (`crates/cli/src/project.rs`) is the font's cell height, and
   `check --target` (`crates/cli/src/contract/target.rs`) compares it,
   scaled, with the profile's `min_text_px` and `good_text_px`. A cell of
   16 pixels may hold capitals of 10 and small letters of 7, and passes as
   16. The `steam-deck` profile's 9 comes from Valve's own page
   (<https://partner.steamgames.com/doc/steamdeck/compat>, read on
   2026-12-28), which asks that the smallest font character on screen is
   never under 9 pixels high at 1280 × 800: a character's height, not a
   cell's.
5. **An example from another genre:** any game with a pixel font that has
   room above and below its letters.

## Nick input

None.

## Scope

**In:**
- `TargetSetting` gains `capital_px: Option<u16>`, the height of a capital
  letter of the smallest text, in logical pixels. When it is given, the
  text's check measures it in place of `text_px`, and the message says
  "capitals of 10 px".
- `capital_px` over `text_px` is an error: a letter isn't taller than its
  cell.
- **Without it** the check is as today, and the answer's limits get one
  line: the cell's height was measured, not the letters', and which field
  says it.
- **The tools find it for the game** where they can: when the game's tools
  hand over its font atlas, the limit's line names the height of its `H`,
  read from the glyph's ink.
- The profiles' numbers stay. `docs/contract.md` and the `steam-deck` and
  `desktop` pages say what they measure.
- The templates' `shuyi.ron` gives `capital_px` for their font.
- Additive: an optional field on a `#[non_exhaustive]` type. No
  dependency. The game's PR that moves the pin follows this one.

**Out (do not do):**
- Small letters without a tail: no store's page gives a number for them.
- Changing what `text_px` means, which would fail games that pass today.
- Reading a frame's text to find the smallest.
- The game's scale against the target's: 3242.

## Implementation steps

1. The field, its error and the check.
2. The `H` of the atlas, through `GameTools::font_atlas`, which `check`
   already asks for; no line without one.
3. The templates, their blessed plans, and the docs.

## Acceptance criteria

- [x] On `steam-deck`, `text_px: 16, capital_px: 10` at scale 1 is a warning (10 is under 12), and `capital_px: 8` an error.
- [x] The same with no `capital_px` passes as before, with the new limit line.
- [x] `capital_px: 20` with `text_px: 16` is an error naming both.
- [x] A new game made from each template passes its targets.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the cases above, at a whole and a fractional scale.
- Snapshot: the check's text output with and without the field.

## Completion notes

`TargetSetting::capital_px` is the height `check --target` measures, over
`text_px`. A `capital_px` over `text_px` is one error, and the cell is
measured beside it. Without it the answer's `limits` gets one line naming
the targets, and, when `GameTools::font_atlas` gives an atlas that records
its ink, the height of its capitals.

Deviations:

- The limit's height is the atlas's recorded capitals' ink (`FontInk`,
  the rows most capitals share): the atlas's definition holds no pixels, so
  the `H` alone isn't read. An atlas that records no ink gets no height.
- A new game's 10 px capitals are under the 12 px `desktop` and `web`
  recommend, so `check --target all` on a new game now warns once on each.
  It still passes. The profiles' numbers stay, as the ticket says.
- The book's project and snippet give `capital_px` as the template does.

Game: game#0903

Behaviour: shuyi-cli: a new game's `check --target all` warns that its font's capitals, 10 px, are under the 12 px `desktop` and `web` recommend
Behaviour: shuyi-cli: `check --target` adds a line to `limits` for the targets that give no `capital_px`

Coordinated: no peers told (the conductor's instruction)

Follow-ups: none
