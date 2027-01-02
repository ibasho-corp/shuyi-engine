# Accessibility

What a game does so that more people can play it, setting by setting. The
types and their rules are in the Rustdoc each section names.

## Text size

The Xbox Accessibility Guidelines (101) and the Game Accessibility
Guidelines ask that a player can make the text bigger. A game offers the
sizes, and the player picks one:

```rust
fn text_sizes(&self) -> Vec<TextSize> {
    vec![
        TextSize::new("options.value.normal", 1),
        TextSize::new("text_size.large", 2),
    ]
}
```

- `GameData::text_sizes` lists them, the first the one a new player has.
  Each is a text key for its name and a whole scale, 1 to 3: a pixel font
  blurs at any other.
- `OptionRow::text_size()` is the row in the options. It shows only where
  there are two sizes or more. The pick is `Settings::text_size`, saved
  with the engine's settings.
- The frame keeps its size in pixels, and its cells grow: a console of
  80 × 40 cells is one of 40 × 20 at scale 2. Text runs grow with the
  cells. Sprites and rectangles, placed in pixels, stay as they are.
- A one-bit screen keeps the game's own console, and shows no row. Make
  the text there bigger with `GameData::console`.

**Lay each screen out from the frame it draws in**, never from a
constant: `buf.width()` and `buf.height()`, or `ctx.console` before there
is a frame. Read them at each drawing, as the player changes the size
while the screen is open. A column written as 79 is past the edge at the
next size.

- Wrap a paragraph to the width there is, and scroll a list that is
  higher than its box.
- Give a panel the smaller of the width it likes and the width there is.
- Look at every screen at every size before you offer it, and keep a test
  that does:

```rust
use shuyi::prelude::test::{ScreenStop, check_text_sizes};

let stops = [
    ScreenStop::new("title", |_| {}),
    ScreenStop::new("options", |h| {
        h.keys("Down Enter");
    }),
];
let problems = check_text_sizes(|| game().harness(), &stops);
assert!(problems.is_empty(), "{problems:#?}");
```

`check_text_sizes` starts the game once for each stop and size, opens the
screen and lists every text cut, or printed past an edge: the screen, the
size, the cell, the text and, when one message alone gives it, its text key.
A stop whose script ends on another screen is listed too. `with_skip` leaves
out cells where text may be cut, such as the names on a map. A text your
skin cuts itself is seen only if it is cut through the buffer
(`cut_text`, `cut_styled`, `print_cut`, a `Pen`), not by the `cut` function.
To look at one frame by hand, call `watch_lost_text(true)` on its
`GlyphBuffer`, draw, and read `lost_text()`.

**A console that grows.** With `GameData::aspect` (or `BasicGame::aspect`) a
game's console may grow by whole cells where the window's shape leaves bars:

```rust
fn aspect(&self) -> Aspect {
    Aspect::expand(200, 64)
}
```

`GameData::console` is then the smallest, and 200 × 64 cells the most. The
text stays the size the smallest console gives it in that window, and the
picked text size divides the grown console. Screens laid out as above need
nothing more. `check_text_sizes` looks at such a game on its smallest,
widest, tallest and largest console at every size, and names the console
in what it finds. `Aspect::Keep`, the default, keeps the bars.

`shuyi.ron`'s `text_px` and `capital_px` (what `cargo shuyi check` holds to
a target's smallest readable text) are heights at the smallest size
offered. The others are taller, so they pass wherever it does.
