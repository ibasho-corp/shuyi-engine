---
id: "2758"
title: "Loot rolled from affix tables: item levels, rarities, affix tiers, uniques, monster modifiers, and a loot filter as data"
type: feature
milestone: "Engine: action RPGs"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2746", "2114"]
nick_input: none
completed:
---

# 2758 — Loot rolled from affix tables

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): genre packs moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

[ADR-0034](../../docs/adr/0034-action-rpgs-a-hero-in-real-time-loot-rolled-from-affix-tables-skills-with-cooldowns-and-packs-of-monsters.md)
§5. An item drops at a level; its rarity says how many modifiers it
rolls; each modifier (an affix) comes from a table filtered by the
item's kind and level, at a tier with a range. Uniques are fixed. The
same tables give stronger monsters their modifiers. The engine names no
affix (`AGENTS.md` rule 4): what a rolled value does is read by the
game's math.

**Who uses it** (ADR-0033 §17's bar for engine work): action RPGs,
looter shooters, MMOs, roguelikes' random artefacts, and crawlers that
want rolled gear (it lives in `shuyi-rpg`, which has no real-time part).

It builds on 2746 (`Item` with its `rolled` list, item kinds and tags)
and 2114 (weighted picks, named streams).

**Either order with 2751:** if 2751 is done, a drop table entry may be
`Rolled { level, rarity_table }` and `roll_drops` rolls it here. If
not, 2751 adds that entry kind.

The genre packs wait under D-2026-12-16.3 (`docs/decisions.md`), and this
is part of the action RPG pack: it isn't started before Nick unparks the
pack, even with every id in `blocked_by` done.

Amended 2026-12-22 (audit): an affix names its family, and the roll says what it does when a rarity asks for more affixes than the table has.

## Nick input

None.

## Scope

**In:**
- **`loot.ron`**, asset kind `LootDefs`, format `loot-ron`, in
  `shuyi-rpg`:
  - `affixes`: id, group (the game's words, such as two groups a game
    calls prefix and suffix), an optional `family` (the game's word for
    affixes that exclude each other, such as two fire affixes), tags of
    item kinds it may roll on, a weight, and tiers, each with a least
    item level and a value range (or two ranges for a "from–to" value);
  - `rarities`: id, name key, colour role, weight, and per group how
    many affixes (a range);
  - `uniques`: id, the base kind, a fixed list of affixes with ranges,
    a least level, a weight;
  - fuzz-style test and golden row.
- **Rolling**: `roll_item(defs, kind, level, rarity_table, rng) -> Item`
  picks the rarity, then affixes by weight among those allowed (2114's
  `pick_weighted` over the filtered list), the tier the level allows, a
  value in its range; `roll_unique`. An item holds at most one affix of
  a family, and never the same affix twice. Items with rolls stack only
  with equal rolls (2746).
- **Too few affixes**: when the kind, level and families leave fewer
  affixes than the rarity asks for (common at level 1), the item gets
  those there are. `roll_item` never retries and never fails for it.
  Building `LootDefs` reports a rarity whose least count for a group no
  item kind can reach at any level, naming the rarity and the group.
- **Names**: an item's shown name from its rarity and affixes, by a
  text pattern in the language pack (`{prefix} {base} {suffix}`, the
  game's). The pattern may choose words by its selection rules
  (ADR-0127), as screen text can since 3218 (done).
- **Monster modifiers**: `roll_modifiers(defs, table, level, rng) ->
  Vec<(ModId, i32)>` from the same affix tables, for 2760's packs.
  **Either order with 2760:** if 2760 is done, wire its leaders:
  `spawn_area` rolls each pack leader's modifiers through
  `roll_modifiers` from the leader's modifier table in `spawns.ron`,
  with a golden test; if not, nothing to do (2760 calls
  `roll_modifiers` itself).
- **A loot filter** as data: `filter.ron`, the player's: rules in order
  (match by rarity, kind tags, affix present, level) to `show`, `hide`
  or `style` (a colour role, a sound cue); `filter(item) -> Shown`.
  Kept per profile. A game ships its default filter as data; 2764
  puts one in the `kind-action-rpg` template part.
- Determinism: a golden table of 1000 items rolled from a fixed seed,
  equal on native and wasm32.

**Out (do not do):**
- what affixes do: the game's;
- crafting (rerolling, adding affixes): a ticket of its own if a game
  asks;
- labels on the ground (2762 draws them through the filter);
- the inventory grid (2759).

## Implementation steps

1. The format and defs, with the family rule.
2. `roll_item`, `roll_unique`, names.
3. Monster modifiers.
4. The filter format and `filter`.
5. The golden table of rolls.

## Acceptance criteria

- [ ] No rolled item holds two affixes of one `family`, one affix twice,
      or a tier above its level (a property test over 10 000 rolls).
- [ ] A rarity that asks for 4 affixes, on an item with 2 allowed, rolls
      those 2. A rarity no kind can satisfy is an error of the file.
- [ ] Rarity weights hold within 2% over 10 000 fixed-seed rolls.
- [ ] The golden table of rolls is equal on x64 and wasm32.
- [ ] A filter hides and styles items as its rules say, first match
      wins (tests).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each rule of rolling; names; filters.
- Property: the two invariants above.
- Integration: the golden table.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
