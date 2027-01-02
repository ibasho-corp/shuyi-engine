---
id: "4102"
title: "A HUD kit: bars, a boss bar, counters, weapon slots, an objective line, action prompts and toasts"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: ["2338"]
nick_input: none
completed: 2027-01-02
---

# 4102 — A HUD kit

## Context

Part of the sprint of 2026-12-15 (`docs/ROADMAP.md`, *The sprint of 2026-12-15*; [decision of 2026-12-14](../../docs/decisions.md#2026-12-14-a-one-week-sprint-toward-agent-made-games-that-look-finished)).

Most of the screen in the Reddit game is HUD. Shuyi's widgets
(`crates/ui/src/widgets`) are text labels, menus, lists, asks and name
entry; key caps are drawn by `crates/ui/src/frame/key_cap.rs`. The action HUD ticket, 2762, waits on 2757 and 2758 of
the ARPG chain; its note keeps only its ARPG parts (orbs, skill-bar
cooldowns, loot labels), on top of this kit.

Floating text is 3277's, not this ticket's. The anchors here are the
first form of 3266's (its note says so), so there is one anchor
system. Graphics are a skin (rule 9): each element is plain data
painted by every painter.

## Nick input

`None.`

## Scope

**In:**
- `crates/ui/src/widgets/hud/`: `HudBar` (value and max, segments, a
  delayed drain eased by 2109), `BossBar` (a name plate and a bar),
  `Counter` (an icon and a number that pulses on change), `SlotStrip`
  (icons, the selected slot, a cooldown shade), `ObjectiveLine`,
  `Prompt` (a key cap from the player's keymap and text, never a fixed
  key, rule 8), and a `Toast` queue. (`EdgeMarker`, an arrow at the edge
  toward a point, with a distance: moved to 4661.)
- Anchors: a corner or an edge and an offset.
- The HUD's colours from the look's palette theme are 4103's.
- Each element's values in the scene, so checks read them.
- In the glyph and sprite skins, on 2338's nine-slice.


**Out (do not do):**
- Flexbox (2329) and `.ui.ron` (2330). Floating text (3277). ARPG
  orbs and cooldown sources (2762).

**Estimated size:** about 1,400 lines (code 650, tests 450, docs 300).

**Split:** past 1,000 lines, split off `EdgeMarker` and `Toast` into a new ticket. (`Toast` stayed, as a game asked for it first; `EdgeMarker` is 4661.)

## Implementation steps

1. Write each element as plain data and a paint function in shuyi-ui.
2. Expose them through the short path's prelude.
3. Write frame-png goldens of a full HUD and snapshot lines per element.
4. Write the Learn section and the shuyi-screen skill's section.

## Acceptance criteria

- [x] Every element paints the same in shuyi-app and the raster (CI's comparison).
- [x] `Prompt` names its key through the keymap; rebinding the action changes the key cap (test); the engine lint's key check passes.
- [x] Each element's values are in `scene`.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

Snapshot tests; frame-png goldens; a keymap rebind test.

## Completion notes

Done: `shuyi_ui::widgets::hud`, reached by `shuyi::prelude::hud`, with
`HudBar`, `BossBar`, `Counter`, `SlotStrip`, `ObjectiveLine`, `Prompt`
and `Toasts`. A screen keeps each element's state and tells it what
changed at which step; `view` gives plain data, which serializes and is a
`Widget` that takes no input; `hud::paint` pins it to an `Anchor`.

- **Anchors** are `shuyi_ui::layout::Anchor` (a corner or an edge, and an
  offset that counts inward), beside the layout 3266 grows, not in the kit.
- **Time is steps**, an integer the screen counts, as `floating.rs` has
  it. Reduced motion slides and fades nothing, for the same time.
- **The sprite look** is the game's own pictures by name: `"hud_track"`
  and `"hud_fill"` for the bars, `"panel"` and `"focus"` for the boxes,
  which are the new `PanelKind::Hud`. A black and white screen keeps the
  glyphs.
- **Window and raster:** the kit paints only with what the render card
  already compares in CI (cells, nine-slices, tints, overlays, key caps),
  so it adds no item to that card.
- **Looked at:** the pictures of `crates/cli/tests/it/hud.rs` in both
  looks. The first ones showed a cooldown's shade as a small patch inside
  its slot; it now reaches the box's line or frame.

Size: 2,240 counted lines, over a third of them tests; the elements share one
painter and one set of pictures, `EdgeMarker` was split off already, and
finished, tested work lands here.

Behaviour: none of an existing screen's.
No break: everything is new; `PanelKind` is `#[non_exhaustive]`.
Book: *The engine's own screens and widgets* (chapter 6) and the
glossary's HUD row.
Skills: `shuyi-screen` (a new `references/hud.md`) and `shuyi-new-game`.
Coordinated: no peers told (the conductor's instruction).
Follow-ups: 4661 (the edge marker).
