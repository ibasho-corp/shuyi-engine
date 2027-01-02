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
- Look at every screen at every size before you offer it. To list what
  doesn't fit, call `watch_lost_text(true)` on a `GlyphBuffer`, draw the
  screen in it, and read `lost_text()`: the text printed past an edge.

`shuyi.ron`'s `text_px` and `capital_px` (what `cargo shuyi check` holds to
a target's smallest readable text) are heights at the smallest size
offered. The others are taller, so they pass wherever it does.
