# Idle or management, played on panels

- **Covers:** `kind/idle`
- **Status:** ready
- **Tickets:** 3614

A game that is all menus, panels and numbers, with no board and no map:
an idle or incremental game, a management sim, a trading game, a deck
builder's collection screens. The player reads pages of cards and lists
and presses buttons, often with the pointer alone, and the numbers grow
between presses.

Such a game has no perspective. `shuyi new` picks none for it when its
kind is the only one named and no perspective is.

## What starts it

The engine's template, with the kind `idle`:

```bash
shuyi new my-game --no-input --kind idle --name "My Game"
```

It writes a small idle game, complete: honey in big digits over a menu of
two pages, three things that make it, each a card with a button, an
improvement for each, the save, and the gains of the time away. Enter on
the title starts it, and from there it plays by keys or by the pointer
alone (a title that takes a click is ticket 4083). Make it yours from the
outside in:

| File | What it holds |
| ---- | ------------- |
| `crates/game/files/en.ron` | Every name and line: bees, hives and honey are only words here |
| `crates/rules/src/lib.rs` | The rules: the tables of prices and of what each source makes, then the state and its commands |
| `crates/game/src/stages/idle_panels.rs` | The frame: the time, the save, the header, the last line, and the list of pages |
| `crates/game/src/stages/idle_panels/page.rs` | A page of cards, which both pages are; `SOURCES_PAGE` and `IMPROVE_PAGE` list their rows |
| `crates/game/src/stages/idle_panels/big.rs` | The number in big digits |
| `crates/game/playtest.ron` | The longest a bot may take to each milestone |

After a price changes, `cargo shuyi playtest` says how many seconds a bot
takes to a thousand, a million and a hundred million, and the game's tests
hold the first two.

A game has one rules crate, and both this part and the grid stage write
it, so `--kind idle` with `--perspective top-down-grid` is refused. A
tactics game that wants a workshop on panels starts from `grid`, and adds
a `PageHost` screen of its own.

## What it uses

All of it is in the default engine: no module to turn on.

**The rules**, in the game's rules crate over
[`shuyi-core`](../../crates/core/):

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

**The panels**, in [`shuyi-ui`](../../crates/ui/):

- `PageHost` (`shuyi::ui::screens::pages`): a side menu and a header that
  stay while the page beside them, an ordinary screen, swaps, with a hook
  run every frame for the rules' time. Its Back mark lets the pointer
  alone leave.
- `Card` and `Button`: an area pressed as one, and a button on it. Each
  keeps its hover and press, so the page holds them from frame to frame.
- `Menu`, `ListCursor`, `Ask` and the engine's own screens (options, key
  bindings, profiles), used and left with the pointer alone (the
  `shuyi-screen` skill, *The engine's own screens and widgets*).

Every press is still an action or a click on a widget (the `shuyi-input`
skill), and sends the rules the same command, so they never learn which it
was.

Until these tickets land, a screen paints the piece itself, as a view its
skin draws, so the engine's widget replaces the painter and not the
screen:

| What | Ticket |
| ---- | ------ |
| Grids of tracks, and nodes anchored to a corner | 3266 |
| Toggle, slider, choice, scroll panel, tab bar, tooltip | 3234 |
| A slot grid for a long list, such as many improvements | 4131 |
| A scroll bar | 4135 |
| Toasts | 4102 |
| Floating text that rises and fades | 3277 |
| A statement that a game is played with the pointer alone, for `check --target` | 2432 |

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

The game `--kind idle` writes, first. Then
[Embers](../../examples/embers/README.md): generators that make each
other, upgrades, a prestige reset kept in the save, and the time away in
slices, on one screen around a `Menu`. Its `playtest` says when two bots
reach each milestone, which is how to balance such a game.
[`examples/hello-grid`](../../examples/hello-grid/) shows a rules crate
over `TurnRules`, and the [top-down grid](top-down-grid.md) guide's *What it
uses* names the parts of `shuyi-core` a panel game shares: `TurnRules`,
the seeded `SimRng`, and the timers in turns.
