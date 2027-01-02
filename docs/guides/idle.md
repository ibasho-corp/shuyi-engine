# Idle or management, played on panels

- **Covers:** `kind/idle`
- **Status:** planned
- **Tickets:** 3614

A game that is all menus, panels and numbers, with no board, no map and
no stage: an idle or incremental game, a management sim, a trading game,
a deck builder's collection screens. The player reads pages of cards and
lists and presses buttons, often with the pointer alone, and the numbers
grow between presses. The engine hands the time the game was closed to
the rules as one command, and holds a large number in integers
(`BigNum`). A template part will make `shuyi new
--kind idle` write such a game: a frame with a side menu and a header, a
page of cards, a number that grows each step, and the gains of the time
away (ticket 3614). That ticket writes this guide in full.

Such a game has no perspective, so it picks none. Its kind can share a
game with another: a tactics game can keep its workshop on panels.

## Until then

**What starts it.** The engine's template with no perspective, its
`blank` short name: one screen, the title, ready for the rest.

```bash
shuyi new my-game --template blank --name "My Game"
```

`--kind idle` fails until its part is built, naming these tickets.

**The rules.** `blank` writes no rules crate. Add one of the game's own,
over [`shuyi-core`](../../crates/core/), and keep every number in it:

- Implement `TurnRules`, the turn path. One step of the game's time is
  one command, and so is a press: buy, upgrade, reset. The same seed and
  the same commands then play the same game, so a save, a replay and a
  bot work as in any turn game.
- Hand the time away to the rules as one command too. The save holds when
  it was written (`ctx.wall_time()`), and at the load
  `ctx.away_since(written, limit)` gives the seconds since, capped, as an
  `AwayFor` ([the book, *The time
  away*](../../site/content/learn/book/saves-and-settings.md#the-time-away)).
  The time a running game missed (a laptop asleep, a hidden tab) is
  `input.away()` in one update: `away.limited_to(limit)` is the same
  `AwayFor`, for the same command.
  Don't read a clock in the game or its rules, and don't loop one step a
  second for a week away: work the gains out from the count, or spend the
  hours in slices over several frames, as `TimedTurns` does.
- Move the time with `shuyi::ui::timed_turns::TimedTurns`, in the screen: it sends one
  advance command a frame, the player's commands between, and steps owed
  (`owe`) in slices, with the progress for a bar. Its record keeps the
  advances in a row as one.
- Keep the numbers integers. Past what `i64` holds, count in
  `shuyi_core::BigNum`: 18 digits and a power of ten, the same on every
  target, with the arithmetic, powers and serde
  ([ADR-0330](../adr/0330-a-large-number-is-18-digits-and-a-power-of-ten.md)).
  It cuts what its digits can't hold, so the order of a sum may show in
  its last digit: step a whole second at a time, as Embers does, and an
  hour in one command is the same hour in many. A price that grows is
  `base * growth.pow(bought)`, and a reset's gain can follow
  `made.power()`.
- Show a number or a time as the player's language writes it, cut and
  never rounded up: `{gold, number, ::compact-short}` and
  `{left, duration}` in a text, `ctx.number` and `ctx.duration` where
  there is none ([`docs/formats.md`](../formats.md), *A language's
  numbers*).
- Keep what the game sells, makes and finds as tables of rows, whose rows
  name each other by id (`shuyi_assets::table`,
  [ADR-0270](../adr/0270-tables-of-rows-keyed-by-id.md)): a misspelled id
  is an error at its line, and the rules keep a small number.
- Don't keep a count in the screen: what the player owns is the rules',
  so a save holds it.

**The panels.** The engine's widgets today are `Menu`, `PopupMenu` (a menu beside an entry
that flips to stay in the frame), `ListCursor`,
`Ask`, `NameEntry` and the wrapping and column helpers, and a `layout`
places them in rows and columns (the
`shuyi-screen` skill, *The engine's own screens and widgets*). The frame
itself is a `PageHost` (`shuyi::ui::screens::pages`): a side menu and a
header that stay while the page beside them, an ordinary screen, swaps,
with a hook run every frame for the rules' time. A buy button and a
pressable card are `Button` and `Card`, and a menu entry takes a picture
(`MenuItem::with_picture`). The engine's own screens (options, key
bindings, profiles) are used and left with the pointer alone. The rest
of what a panel game needs is ticketed. Until a ticket lands, the screen
paints that piece itself, as a view its skin draws, and its painter
records a `Hit` for each area the pointer can press:

| What | Ticket |
| ---- | ------ |
| Grids of tracks, and nodes anchored to a corner | 3266 |
| Toggle, slider, choice, scroll panel, tab bar, tooltip | 3234 |
| A slot grid for a long list | 4131 |
| A scroll bar | 4135 |
| Toasts | 4102 |
| Floating text that rises and fades | 3277 |
| A statement that a game is played with the pointer alone, for `check --target` | 2432 |

A game that paints one of these now keeps it behind a view of its own,
so the engine's widget replaces the painter and not the screen.

Every press is still an action (the `shuyi-input` skill): the screen
turns a click on a hit into the action a key would give, so the rules
never learn which it was.

## What not to use

- **The grid stage** (`--template grid`, `--perspective
  top-down-grid`): its kit is a map of tiles, a cursor and pieces. A
  page of cards is not a board, and laying panels out as tiles fights
  the kit.
- **`TickSim`'s real-time stages**: fixed ticks are for a world that
  moves many times a second while the player steers. An idle game's
  numbers move in steps the rules count, and most of its time passes
  while it is closed.
- **`shuyi-rpg`**, parked: its stats, levels and inventory are a
  party's. A game's upgrades and generators are its own rules.

## Which example to read

[Embers](../../examples/embers/README.md): generators that make each
other, upgrades, a prestige reset kept in the save, and the time away in
slices, on one screen around a `Menu`. Its `playtest` says when two bots
reach each milestone, which is how to balance such a game.
[`examples/hello-grid`](../../examples/hello-grid/) shows a rules crate
over `TurnRules`, and the [top-down grid](top-down-grid.md) guide's *What it
uses* names the parts of `shuyi-core` a panel game shares: `TurnRules`,
the seeded `SimRng`, and the timers in turns.
