# Embers

Shuyi Engine's idle game, on the short path (`shuyi::prelude`,
`BasicGame` and `run_game`). Matches make embers, campfires light
matches, kilns build campfires and furnaces bake kilns; bellows double
every match. At a billion embers the fire can be banked: it starts again
from nothing but its coals, and each coal makes the next one hotter. It
burns on while the game is closed, up to eight hours. A title and one
screen, played with the arrow keys, a controller or the mouse.

![Embers: a match is bought, and the embers grow](preview.png)

```
cargo run -p embers                  # from the repository's root
cargo shuyi run --watch              # from here: a text saved in files/en.ron shows
cargo shuyi web --release            # from this folder: the page in dist/web/
cargo test -p embers                 # the tests
```

Its own code is 590 lines without its tests and data (`cargo xtask
template-lines examples/embers`).

## How an idle game is made

- **Numbers past an integer.** Every count is a `BigNum`: 18 digits and
  a power of ten, in integers, the same on every machine. The texts
  write one in the player's language, `{embers, number, ::compact-short}`.
- **Time is a command.** The rules (`src/rules.rs`) are `TurnRules`, and
  `Advance(steps)` is a command beside `Buy` and `Bank`. The engine's
  `TimedTurns` sends one each frame and keeps the record, which replays
  to the same fire. The rules move once each whole second, so an hour in
  one command is an hour in many, to the last digit.
- **Time away.** The save holds when it was written. Opening the fire
  owes `TimedTurns` the seconds since (`ctx.away_since`), which it plays
  ten minutes a frame, and so does a laptop's sleep or a hidden tab
  (`input.away()`). Leaving before it is all played saves the rest.
- **A reset that keeps something.** `Bank` is a command too: it puts the
  fire back to its start but for the coals, and the screen saves at once.
- **Balance, by bots.** `cargo shuyi playtest` tends a fire for four
  hours, once by a bot that never looks away and once by one that comes
  by every ten minutes, and prints the seconds to each milestone.
  `playtest.ron` fails it when a price makes the wait too long.

## Layout

| Path | What |
| ---- | ---- |
| `src/rules.rs`, `src/rules/tests.rs` | The rules, pure (no I/O, no clock, no float): the makers, their prices, the bellows and the reset |
| `src/screens.rs` | The title; the fire, with its menu, its save and its time |
| `src/lib.rs` | The game on the short path: its files and its 50 × 15 console |
| `src/tools.rs`, `examples/tools.rs` | Its tools, the playtest's two bots and their milestones, and the tool program `shuyi` runs them in |
| `src/main.rs` | The binary (the default `window` feature) |
| `files/` | Embedded: the keymap, the palette, the English text and the font atlas |
| `shuyi.ron`, `playtest.ron` | The project file of the engine's tools, and the playtest's checks |
| `tests/golden.rs`, `tests/golden/` | The golden table: three hours of a bot's commands, replayed, with the state's hash along the way. It builds without the window (`--no-default-features`), so it runs under wasmtime too |
| `tests/it/` | The fire tended through actions only, its record, the save, the time away, the reset, the tool contract, and pictures as snapshots |

## Targets

`shuyi.ron` lists the desktop, the web and the Steam Deck, and `cargo
shuyi check --target all` passes on each.

## Art and licenses

Terminus Font 4.49.1 (the atlas in `files/font/`) is under the SIL Open
Font License 1.1: `files/font/Terminus-LICENSE.txt`. Everything else here
is the engine's own. It has no sound.
