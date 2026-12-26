---
id: "2745"
title: "The shuyi-rpg module: a party of one or more, rows, a fixed member, and members' numbers as data (stats, pools, conditions and levels)"
type: feature
milestone: "Engine: dungeon crawlers"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: xhigh
status: todo
blocked_by: ["2003", "2116", "2142", "2618", "2790"]
nick_input: none
completed:
---

# 2745 — The shuyi-rpg module: a party of any size, numbers as data

> **Waits for trails online** (Nick, 2026-12-21, `docs/decisions.md`, D-2026-12-21.7): delve pauses until trails, the small online game, runs on a real server (2618) and is played from its title screen (2790).

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`: "our next example game I want is a MUD type game, but first person and with graphics"): delve (3601–3609) needs it, after trails. It is tier 2 (`docs/decisions.md`, 2026-11-28, *the tiers*).

## Context

Nick, 2026-10-22 (`docs/decisions.md`): "what I would want most is a
single player party blobber (i.e. 1 character only not 4 or 6 party)
but anyway support for any character amount is ok".
[ADR-0033](../../docs/adr/0033-dungeon-crawlers-a-labyrinth-of-cells-and-walls-a-view-as-plain-data-skins-from-lines-to-3d-and-a-party-of-any-size.md)
§1 and §7. `shuyi-rpg` doesn't depend on `shuyi-crawl`: a top-down
party RPG uses it alone, and its sheets serve the action RPGs of
[ADR-0034](../../docs/adr/0034-action-rpgs-a-hero-in-real-time-loot-rolled-from-affix-tables-skills-with-cooldowns-and-packs-of-monsters.md)
too.

**`AGENTS.md` rule 4 is the hard part.** The engine names no stat, pool,
condition, calling or lineage. A game's `sheet.ron` names them, and its
formulas live behind a trait (`PartyMath`, 2748). The module holds the
order of things and the bookkeeping, never the numbers.

What it builds on: turn rules and `SimRng` (ADR-0003 §2), formats as
plugins with golden rows (ADR-0007, 2116), module duties (ADR-0009 §4,
2003), the layers file (ADR-0032).

**From 2142:** stats, pools and conditions are `shuyi_core::stats`'s:
its ids, its `StatDefs` and its `Stats`. A condition is a 2142 effect:
one that lasts n rounds is `For(n)`, one that ends at rest or when hit
lists that trigger, one that lasts to a cure is `UntilRemoved`, and a
worse one `replaces` a lighter one. So this ticket has no second
parser, checker, id or clock for them. It adds what a party RPG needs on
top: which of the game's tags mean a member can't act, levels,
experience and the party.

Items are 2746, making characters and the roster 2747, battles 2748,
the battle screen 2749, abilities 2750, encounters and drops 2751, the
hub 2752.

**Who uses it** (ADR-0033 §17's bar for engine work): dungeon crawlers, top-down party RPGs (early Dragon Quest and Final Fantasy), roguelikes with one hero, tactics games with a roster, and action RPGs' heroes (ADR-0034).

Amended 2026-12-22 (audit): `sheet.ron` embeds 2142's stats file in place of defining stats, pools and conditions again, and the estimate is smaller for it.

## Nick input

None.

## Scope

**In:**
- **The crate** `crates/rpg` (`shuyi-rpg`), with ADR-0009 §4's
  duties: depends on `shuyi-core` and `shuyi-assets` only; an empty
  `draw` feature (2747, 2749, 2752 fill it); metadata `kind`/`party-rpg`,
  `serves` every perspective; its `tools/layers.ron` line (pure); the
  `rpg` feature of `shuyi`; the catalog row in `docs/modules.md` set
  to building, keeping the tickets it lists;
  the `party-rpg` answer in `docs/modules.ron` (2003 wrote it parked)
  set to building (`shuyi_cli::catalog::Status::Building` exists); the
  README's first two sections; the `shuyi-rpg`
  skill (**from 1134, done**): `skills/shuyi-rpg/SKILL.md` in the pack's
  form, saying what this ticket built. It has no worked example yet, so
  its `metadata` has `waits_for: "2754"`: 2754 gives it its worked
  example and drops its id.
- **`sheet.ron`**, asset kind `SheetDef`, format `sheet-ron`:
  - `defs`: the struct of 2142's `stats.ron`, as a named field (not
    `#[serde(flatten)]`, which doesn't work with `deny_unknown_fields`),
    built with `StatDefs::build`: the game's stats, pools, conditions
    (2142's effects) and tags;
  - `refill_at_rest`: the pools 2750's `rest` fills;
  - `cannot_act`, `cannot_be_targeted`, `counts_as_down`: for each, the
    tags that mean it, as the engine names no tag;
  - `at_rest` and `when_hit`: the game's names for the two triggers the
    module sends (2750's `rest`, and harm in 2748's battles), each
    optional;
  - `levels`: an experience table (the experience to reach each level),
    and per level which stats rise by how much as a range (rolled from
    the seed) or a fixed number. A pool grows through the stat that is
    its most (2142's `Most::Stat`);
  - each name resolves to 2142's id when the def is built, so a typo is
    a build error with file and line;
  - fuzz-style test and golden row in `crates/rpg/tests/golden/formats.ron`.
- **`Sheet`** in `shuyi_rpg::sheet`: a 2142 `Stats`, the level, the
  experience, and the member's own tags (the game's words, for example a
  calling, used by item requirements). It hashes and dumps as text with
  the names from the def.
  - `sheet.gain_xp(def, xp, rng) -> Vec<LevelUp>`: a level rises only
    when the game says (Wizardry rises at the inn), so it returns what
    is due and `apply_level_up` applies one;
  - `sheet.stats()` and `sheet.stats_mut()` give the `Stats`: a
    condition is put on with `apply`, a round is `advance(1)`, a cure is
    `remove` or `remove_tagged`. `sheet.rest(def)` and `sheet.hit(def)`
    send the two triggers, and `rest` fills the pools that refill;
  - `sheet.can_act(def)`, `sheet.can_be_targeted(def)` and
    `sheet.is_down(def)`, read with `has_tag` from the def's lists.
- **`party.ron`**, asset kind `PartyConfig`, format `party-ron`: `max`
  (1 to 8, default 6), `front` (how many stand in the front row; ignored
  for a party of one), `fixed_member: bool` (the first member never
  leaves), `inventory: per_member | shared` and its limits (used by
  2746).
- **`Party<M>`** in `shuyi_rpg::party`, generic over the game's member
  type `M: Member` (a trait with `sheet()`, `sheet_mut()` and `name()`),
  so a game keeps its own fields beside the sheet:
  - order, rows (`row_of(index)`), `swap(a, b)` and `move_to(a, i)`
    refused for the fixed member's place if it is fixed;
  - `add` refused past `max`, `remove` refused for the fixed member;
  - `able()` (members who can act, in order), `beaten()` when none can;
  - with `max: 1` there are no rows, and every method still works.
- **Party commands** as a small `TurnRules` piece (`PartyCommand::{Swap,
  MoveTo}`) a game's rules call, so changing the order replays.

**Out (do not do):**
- stats, modifiers, effects, pools and their file's checks (2142);
- items (2746), making characters and the roster (2747), battles (2748),
  abilities (2750), encounters and drops (2751), the hub (2752);
- any stat, pool or condition named by the engine, and any formula;
- drawing a party panel (2749).

**Estimated size:** about 1,300 lines (code 600, tests 500, docs 200).

**Split:** past 1,000 lines, split off the party commands (`PartyCommand`) and `party.ron` into a new ticket that 2746, 2748 and 3603 then also wait for; until then a party is built in code.

## Implementation steps

1. The crate and its duties.
2. The `sheet-ron` format and `SheetDef::build` over
   `StatDefs::build`, with its errors.
3. `Sheet`: its `Stats`, the tag lists, the triggers, levels, the text
   dump.
4. `party-ron`, `Member`, `Party<M>` and the party commands.
5. Tests at `max: 1` and `max: 6` for every method.

## Acceptance criteria

- [ ] A party of one and a party of six pass the same suite of party
      tests (one parameterised test).
- [ ] The fixed member can't be removed or moved from the front.
- [ ] One fixture's stats, pools and effects give equal `StatDefs`
      through `stats.ron` and through `sheet.ron`'s `defs`, and
      `crates/rpg` defines no stat, pool or condition id.
- [ ] A member with an effect whose tag is in `cannot_act` can't act,
      and can again when it ends; `rest` and `hit` end the effects that
      list their trigger, and `rest` fills exactly the pools in
      `refill_at_rest`.
- [ ] Level-ups are rolled from the seed: the same seed gives the same
      stats, and a pool whose most is a raised stat grows with it.
- [ ] An unknown stat, pool or tag name in a def is an error naming file
      and line.
- [ ] The golden rows pass on x64 and wasm32.
- [ ] `grep` finds no stat, pool or condition name in `crates/rpg/src`
      beyond test fixtures.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: def building, sheet methods, the tag lists and triggers, levels,
  party methods.
- Property: a party never holds more than `max` members; `able()` is a
  subsequence of the order.
- Integration: the golden table on native and wasm32.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
