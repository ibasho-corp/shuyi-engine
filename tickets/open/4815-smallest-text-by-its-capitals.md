---
id: "4815"
title: "check --target measures the smallest text by the height of its capitals when a game says it"
type: feature
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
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

- [ ] On `steam-deck`, `text_px: 16, capital_px: 10` at scale 1 is a warning (10 is under 12), and `capital_px: 8` an error.
- [ ] The same with no `capital_px` passes as before, with the new limit line.
- [ ] `capital_px: 20` with `text_px: 16` is an error naming both.
- [ ] A new game made from each template passes its targets.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the cases above, at a whole and a fractional scale.
- Snapshot: the check's text output with and without the field.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
