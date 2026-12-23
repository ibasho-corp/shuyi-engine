---
id: "2797"
title: "Party battles with several players: members choose at the same time, a time to choose in steps, a member who doesn't choose defends, and members who join or leave mid-battle"
type: feature
milestone: "Engine: dungeon crawlers"
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2748"]
nick_input: none
completed:
---

# 2797 — Party battles with several players

## Context

- Nick's decision of 2026-11-28 (`docs/decisions.md`): in delve, players
  group into parties and fight from the front in rounds, "with a time to
  choose" (3604).
- 2748 (unparked by the same decision) builds `shuyi_rpg::battle`:
  `BattleState` with the phase `Choosing(member)`, one member after
  another, then `Resolving`; `BattleRules: TurnRules` with `Fight`,
  `Defend`, `Ability`, `Item`, `Run`, `Custom`, `Back` and `Next`. That
  fits one player choosing for the whole party. With several players,
  each chooses for their own member, at the same time, and nobody may
  hold the party up for ever.
- `grep -rnw` over `tickets/open` for `Choosing`, `choose_deadline`,
  `MemberControl`: 2748 (the phase this widens), 2749 (the battle screen,
  which shows whose turn it is), and 3604 (delve's battles).

**Who uses it**: any party RPG with more than one person at the
controls: an online party (delve), local co-op where each player has a
member (a couch crawler), a hot-seat game with a turn clock, and a
single-player game with a "time to choose" option for pressure.

**Time, joins and leaves are commands.** `BattleRules` is a `TurnRules`,
whose contract says a game is rebuilt by replaying its commands
(`crates/core/src/turn.rs`), and `History` keeps the first state and the
commands alone (`crates/core/src/history.rs`). A call beside `apply` that
counts time down and resolves a round would be missing from the record: a
hot-seat or single-player battle with a clock would replay to another
state. Delve would not break either way, since its world's own steps are
recorded, but it sends the same commands.

Amended 2026-12-22 (audit): the time to choose, joining and leaving are
battle commands in place of calls outside the record.

## Nick input

None.

## Scope

**In:** in `shuyi_rpg::battle`, pure.

- **Who controls a member:** `MemberControl::{Local, Player(u32), Auto}`
  per member in `BattleSetup` (2751's) or `BattleState`. `Player(n)` is
  the game's id of a person (delve's 2631 `PlayerId`); the engine only
  compares them.
- **`ChoosingMode`** in `battle.ron` (2748's format, a new field with a
  default that keeps 2748's behaviour): `InTurn` (2748's, one member
  after another) or `Together`: every able member's controller picks at
  once, in any order; the phase is `Choosing { picked: Vec<bool> }`.
- **The time to choose:** `choose_steps: Option<u32>` in `battle.ron`
  (default `None`: no limit). The battle counts it down through a new
  command, `Advance { steps: u32 }`, accepted while members choose and a
  limit is set. The game or its server sends it, from the steps of its own
  clock (a world's step, a tick game's step; never a wall clock). When the
  time runs out, every member without a pick takes `Defend`
  (`BattleEvent::TimedOut { member }`) and the round resolves. Steps left
  over count against the next round's `choose_steps`, so one
  `Advance { steps: 50 }` ends as two of 25 do, and a game may merge them
  in its record.
- **Commands carry their member:** `Pick { member, action }` replaces
  picking "the current member" when `Together`; a command for a member
  whose `MemberControl` isn't the sender is refused `NotYourMember`. The
  game passes the sender (`BattleRules::check_from(sender, command)`).
  `Back` undoes only the sender's own pick. `check_from` refuses
  `Advance`, `Join` and `Leave` from a player: they are the game's to
  send.
- **Resolving early:** when every able member has picked, the round
  resolves at once (or on `Next`, as 2748's setting says).
- **Joining and leaving mid-battle**, commands too:
  - `Leave { member }`: the member stays in the battle as `Auto`, which
    defends (a game may give it a mind: `trait MemberMind`, default
    `Defend`);
  - `Join { sheet, controller }`: a member arrives in the back row at the
    start of the next round, if the party has room (`PartyConfig`'s
    `max`, 2745);
  - events `Joined`, `Left`.
- **`legal_commands` leaves out `Advance`, `Join` and `Leave`**, and its
  doc says so, as `TurnRules`' contract allows: a bot would pick them as
  moves. 2748's property test that `legal_commands` equals what `check`
  accepts gets that one stated exception.
- **Who hears what** stays the game's (2631's `Audience`); the battle's
  events name members, and the game maps them to players.
- `BattleState`'s hash and text dump cover the new fields; 2748's golden
  rows are unchanged in `InTurn` mode (the default).

**Out (do not do):**
- The battle screen's timer bar and "waiting for others" line (2749
  shows the phase; **Either order with 2749:** if 2749 is done, add a
  bar for `choose_steps` and a mark on members still choosing to its
  `BattleScene`; if not, nothing to do here, 2749 adds them from this
  ticket's phase).
- Real-time battles (ADR-0034).
- Enemy groups shared between two parties (one battle is one party).

**Estimated size:** about 900 lines (code 400, tests 400, docs 100).

## Implementation steps

1. Read `shuyi_rpg::battle` (2748) whole, its tests and goldens.
2. `MemberControl`, `ChoosingMode`, `choose_steps`, `Advance`.
3. `Pick`, `check_from`, `Back` per sender.
4. Join and leave.
5. Tests: each case at party sizes one, three and six; bots.

## Acceptance criteria

- [ ] In `Together` mode, three players' members pick in any order and
      the round resolves when the last picks.
- [ ] With `choose_steps: 40`, a member with no pick after 40
      `Advance { steps: 1 }` defends, a `TimedOut` event names it, and the
      round resolves; one `Advance { steps: 40 }` gives the same hash.
- [ ] An `Advance` that crosses a round's end gives the same hash as the
      same steps sent one at a time.
- [ ] A `History` of a battle with a timeout, a join and a leave replays
      to the live battle's hash.
- [ ] `Advance`, `Join` and `Leave` from a player are refused and change
      no state.
- [ ] A player's `Pick` for another player's member is refused
      `NotYourMember` and changes no state.
- [ ] A member who leaves defends every later round; one who joins acts
      from the next round, and a seventh member in a party of six is
      refused.
- [ ] 2748's golden rows pass unchanged (the default is `InTurn` with no
      limit).
- [ ] 1000 seeded battles with three random-bot players each end.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each case above.
- Property: `legal_commands` agrees with `check_from` for every sender in
  every phase, the three commands it leaves out aside; any split of the
  same steps into `Advance`s gives the same hash.
- Golden: a `Together` battle of three players with timeouts, a new row
  in the crate's table.

## Completion notes
