---
id: "4102"
title: "A HUD kit: bars, a boss bar, counters, weapon slots, an objective line, action prompts, edge markers with a distance, and toasts"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2338", "4103"]
nick_input: none
completed:
---

# 4102 — A HUD kit

## For 0.3.0: what changes here (2027-01-01)

Nick, 2027-01-01 (`docs/decisions.md`, D-2027-01-01.2). Times in brackets are the video's of [`docs/research/first-hour.md`](../../docs/research/first-hour.md). **Where this section and the text below differ, this section holds.**

Answers [12:42], [23:45] and [43:45]: one huge number, a key on a cap, a list of who ate whom.

- In: `HudBar`, `Counter`, `Prompt`, `Toast`, `Feed`, `GoalCard`, `Stats`, `EdgeMarker` without its distance, and the anchors. `BossBar` and the slot strip go to a new, later ticket, written when this one starts.
- `Feed`: three lines, such as who beat whom, each gone after 5 s, names in their colours.
- `GoalCard`: "2 of 6", a title, one line with its key from the keymap, and the reward. It reads `QuestLog` and hides when all are done; a finished goal uses `Toast`.
- `Stats`: 3 to 5 numbers with labels, painted as boxes from `RunOverView.lines` (`crates/ui/src/screens/run/view.rs`). Three of the five games we measured end on such a panel.
- `Toast`: a big line in the display font and a small one under it. Two in one step are shown one after the other, 1.8 s each, and never overlap (test).
- `Counter` draws its number in the look's display font and grows for 150 ms on a change, counting up to its new value. Its digits are at least 8 % of the picture's height (test).
- The grid start's "Turn n" line becomes a `Counter`, and its help line a `Prompt` that takes its key from the keymap.

**Done when**, besides the criteria below for the parts that are in: a counter costs one line of game code. **Guard:** rebinding a key changes the cap, and one golden of all of them in each skin.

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
  key, rule 8), `EdgeMarker` (an arrow at the edge toward a point, with
  a distance; either order with 1120: once 1120 is done the point comes
  through its camera), and a `Toast` queue.
- Anchors: a corner or an edge and an offset.
- **Either order with 4103:** if 4103 is done, the HUD takes its colours
  from the look's palette theme; if not, 4103 does.
- Each element's values in the scene, so checks read them.
- In the glyph and sprite skins, on 2338's nine-slice.


**Out (do not do):**
- Flexbox (2329) and `.ui.ron` (2330). Floating text (3277). ARPG
  orbs and cooldown sources (2762).

**Estimated size:** about 1,400 lines (code 650, tests 450, docs 300).

**Split:** past 1,000 lines, split off `EdgeMarker` and `Toast` into a new ticket.

## Implementation steps

1. Write each element as plain data and a paint function in shuyi-ui.
2. Expose them through the short path's prelude.
3. Write frame-png goldens of a full HUD and snapshot lines per element.
4. Write the Learn section and the shuyi-screen skill's section.

## Acceptance criteria

- [ ] Every element paints the same in shuyi-app and the raster (CI's comparison).
- [ ] `Prompt` names its key through the keymap; rebinding the action changes the key cap (test); the engine lint's key check passes.
- [ ] Each element's values are in `scene`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

Snapshot tests; frame-png goldens; a keymap rebind test.

## Completion notes

*(Filled in by the session that completes the ticket.)*
