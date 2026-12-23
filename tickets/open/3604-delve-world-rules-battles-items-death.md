---
id: "3604"
title: "delve's world rules, part two: monsters that come back, party battles in rounds with a time to choose, drops, items, abilities, the town's shop, inn and temple, levels and death"
type: feature
milestone: "Engine: examples"
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3603", "2797", "2746", "2750", "2751", "2752"]
nick_input: none
completed:
---

# 3604 — delve's world rules, part two

## Context

- Nick's decision of 2026-11-28 (`docs/decisions.md`), delve's design
  (3601), and part one of its rules (3603: places, characters, parties,
  moving, views, the loop).
- This ticket adds what makes it an RPG, as the design says, on the
  engine's `shuyi-rpg`:
  - 2748 and 2797: `BattleRules` with `ChoosingMode::Together`,
    `choose_steps`, `MemberControl::Player`, and the commands `Advance`,
    `Join` and `Leave`;
  - 2746: `Item`, `Inventory`, `Equipment`, unknown names, identifying,
    curses;
  - 2750: abilities with costs by charges or a pool, learned by level;
  - 2751: encounter tables per area, fixed encounters by mark, drop
    tables;
  - 2752: `ShopRules`, stock as data, services that restore pools, end
    conditions or apply level-ups for a price.
- **In a shared world**, each of these runs inside delve's
  `WorldRules`: a battle belongs to one party in one cell, its members'
  players choose together with a time to choose counted in world steps,
  and the world goes on around it (other parties walk past; they can't
  join another party's battle).

## Nick input

None.

## Scope

**In:** in `examples/delve`, `world` feature, pure.

- **`files/`**: `enemies.ron` (2748), `encounters.ron` and `drops.ron`
  (2751), `items.ron` (2746), `abilities.ron` (2750), `shop.ron` (2752)
  and `battle.ron` with `choosing: Together` and `choose_steps: 40` (ten
  seconds at four steps a second), from 3601's tables.
- **Monsters in the world:** each area of a floor has an encounter
  table (2751); a party's step rolls it with the world's `SimRng`, as
  the design's chance says; fixed guardians stand on their marks and come
  back each cycle (3603's loop); an area cleared stays quiet for its
  respawn timer (`world.ron`).
- **Battles:** a party's battle is a `BattleRules` in delve's state,
  keyed by the party; each member's `MemberControl::Player(id)`; the world's
  `step` sends the battle `Advance { steps: 1 }`; commands `Battle(Pick)` from a
  member's player; the battle's events go to the party (2631's
  `Audience::Some`), and a "fighting" mark on the cell to others who see
  it. A member whose player departs mid-battle gets a `Leave` (defends);
  the party can't move until the battle ends.
- **After a battle:** `Won` shares experience and rolls drops (2751) into
  a chest in the cell; opening it is the design's (a trap or not, the
  example's own code, ADR-0033 §17); gold and items go to who takes them.
  `Ran` moves the party one cell back. `Lost`: every member falls.
- **Death:** a fallen character lies in their cell as a body others can
  see; a party mate can `Carry` it (it follows the party); in town, the
  temple's service (2752) raises it for gold, with the design's chance
  of failing; a body left for the design's time is taken to the temple by
  itself, and the player finds their character there on their return.
- **Town:** the shop (2752's buy, sell, identify, uncurse), the inn
  (rest: pools restored, level-ups applied, for gold), the temple
  (raise, cure).
- **Items and abilities:** equip, unequip, use, give to a party mate in
  the same cell, drop; abilities in and out of battle where 2750 says
  each works.
- **The view** (3603's) gains the battle (enemy groups as known or
  unknown, the members' picks so far, steps left to choose), the
  character's items, and bodies in seen cells.
- **Tests:** one battle at party sizes one and six with players timing
  out; a death, a carry and a raise; a body taken to the temple; the
  shop; goldens re-recorded with monsters (`tests/golden/delve.ron`,
  20 bots that fight) and a property that 30 random players over 2,000
  steps never leave the world in a state where a character is in two
  places.

**Out (do not do):**
- Trading between players beyond giving an item in one cell (a market,
  auctions): the design may want it later; a follow-up ticket then.
- Player-against-player battles.
- Screens (3605).

**Estimated size:** about 1,500 lines (code 750, tests 550, data 200).

**Split:** past 1,000 lines, split off death (bodies, carrying, the
temple's raise and the timer) into a new ticket that 3605 then also
waits for; until then a fallen character wakes in the temple.

## Implementation steps

1. Read 3603's `world.rs` and the `shuyi-rpg` pieces above.
2. The data files from 3601's tables.
3. Encounters and guardians; battles in the world; the time to choose.
4. After battles: experience, drops, chests.
5. Death.
6. The town's services; items and abilities.
7. The view's new parts; tests, goldens.

## Acceptance criteria

- [ ] A party of three players fights; one never chooses and defends
      after 40 steps; the round resolves.
- [ ] A member whose player departs mid-battle defends until it ends;
      the party can't move during a battle.
- [ ] A party of one wins, runs and loses battles in three tests.
- [ ] A fallen character's body can be carried to town and raised; a
      body left for the design's time appears in the temple.
- [ ] Buying, selling, identifying and uncursing work and change gold
      as `shop.ron` says.
- [ ] Another party's player never receives this party's battle numbers
      (a test reads their bytes).
- [ ] The golden with fighting bots passes on wasm32 too.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not (2871).
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (2870).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: battles in the world, death, the town, items.
- Property (proptest): no character in two places; gold never below
  zero; a battle always ends.
- Golden: as above.

## Completion notes
