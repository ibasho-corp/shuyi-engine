+++
title = "A level on the board"
description = "A level as a text file, read through the format registry, held as the rules' state and drawn by the grid skin."
weight = 20
aliases = ["learn/tutorial/02-board/", "learn/tutorial/02-board/play/"]

[extra]
step = 2
# The files its playground edits, in their tabs' order (ticket 2820).
files = ["levels/1.map", "palette.ron", "en.ron", "keymap.ron"]
# The Rust files its playground edits in the book's Codespace, in their tabs' order (ticket 2841).
rust = ["crates/game/src/level.rs", "crates/game/src/rules.rs", "crates/game/src/board.rs", "crates/game/src/stages.rs", "crates/game/src/lib.rs"]
follows = "assets-and-formats"
+++

By the end of this step, pressing Confirm on the title opens a real level:

{{ try_it(name="board") }}

You can't move yet. This step is about three questions every game has to answer:
where does a level come from, how does the game hold it in memory, and how does it
get onto the screen? In Shuyi, each of those has its own file, and keeping them apart
is most of what makes a game easy to change.

| File | Is it new? | What it does |
| ---- | ---------- | ------------ |
| `crates/game/files/levels/1.map` | New | The level, as text |
| `crates/game/src/level.rs` | New | Reads that text |
| `crates/game/src/rules.rs` | New | What can change in the puzzle |
| `crates/game/src/board.rs` | New | The screen that shows it |
| `crates/game/src/stages.rs` | Changed | Tells the title to start the board |
| `crates/game/src/lib.rs` | Changed | Names the three new modules |
| `crates/game/files/palette.ron`, `en.ron` | Changed | The new colors and words |
| `Cargo.toml`, `crates/game/Cargo.toml` | Changed | Adds `serde` |
| `crates/game/tests/board.rs` | New | A test of the board |

Your project should end up like
[this step's copy](https://github.com/ibasho-corp/shuyi-engine/tree/main/site/tutorial/02-board).

## The level's file

{% newcomer(to="games", topic="data kept apart from code") %}
Keep a game's **data** apart from its **code**. If a level is a text
file, then changing one never means changing code, and a level designer needs no
programmer. It also means a player could make their own.
{% end %}

Make the folder `crates/game/files/levels/`, and in it the file `1.map`:

{{ snippet(step="02-board", file="crates/game/files/levels/1.map", language="ron") }}

This is the engine's `.map` format. Below the `---` line, each character is a
**tile**, one square of the level. Above it, the header says what those characters
mean. `legend` says that `.` is floor, `#` is wall, and `o` is a target, a square a
box should end up on.

`features` says what else stands where. Tiles are counted like cells: `(x, y)`, from
the top left, starting at 0. So `(2, 2): Start` is the third column of the third row,
where the player begins, and `(3, 2): Box` is the square right beside them.

This is so readable that you can already play with it. Here is the room made twice as
wide and twice as tall:

{{ try_it(name="level-double") }}

Once you've finished this step, try that, then put it back. Doing it right now would
give you an error, since nothing reads this file yet.

## Getting ready: `serde`

The rules' state has to be able to turn into text and back, for saves and replays.

{% newcomer(to="rust", topic="serde") %}
Rust has a well-known library for that called **serde**.
{% end %}

Add **serde** to your game's
dependencies. In the top `Cargo.toml`, under `[workspace.dependencies]`, add the
line `serde = { version = "1", default-features = false, features = ["derive", "std"] }`, and in
`crates/game/Cargo.toml`, under `[dependencies]`, add `serde.workspace = true`.

{% newcomer(to="rust", topic="`default-features = false`") %}
A library's **features** are parts you can turn on. `derive` writes the code that turns your
types into text; `std` is the part that needs a computer's standard library. Turning off the
default ones and naming these two asks for exactly what the engine already uses, so Rust builds
**serde** once, for the engine and your game together, and not a second time with other parts.
{% end %}

Then, in `crates/game/src/lib.rs`, name the three files you're about to write:

{{ snippet(step="02-board", file="crates/game/src/lib.rs", anchor="mods") }}

(Your game won't compile again until all three exist. That's fine: you'll finish them
all before you run it.)

## Reading it: `level.rs`

Make `crates/game/src/level.rs`. It starts by saying what it uses:

{{ snippet(step="02-board", file="crates/game/src/level.rs", anchor="uses") }}

{% newcomer(to="rust", topic="`{ }` in a `use`") %}
Those `{ }` in a `use` take several names from one place at once.
{% end %}

Then, give each
kind of ground a name, and each kind of thing that stands on it:

{{ snippet(step="02-board", file="crates/game/src/level.rs", anchor="terrains") }}

{% newcomer(to="rust", topic="`const`, tuple structs and arrays") %}
`const` makes a fixed value. `TerrainId(0)` is a **tuple struct**: a struct
whose fields have no names, here just wrapping a number, so that a terrain can never
be mixed up with some other number. `&["floor", "wall", "target"]` is an **array** of
three pieces of text, borrowed: `&str` is borrowed text, as opposed to the owned `String`.
{% end %}

`TerrainNames` is the engine's table of those names, in the order of the numbers:
`"floor"` is `TerrainId(0)`, so it is `FLOOR`. The level's legend writes these words,
and the table turns each back into its terrain.

{% newcomer(to="rust", topic="`Option`") %}
`TERRAIN_NAMES.named("wall")` gives an `Option<TerrainId>`: `Some(WALL)`, or `None`
if there's no such word, as for `"lava"`. An `Option` is how Rust says "maybe a value",
and you can't use what's inside without saying what happens when there's nothing.
{% end %}

{% newcomer(to="rust", topic="`enum`") %}
`enum Feature` lists all the things a tile may hold, `Start` or `Box`. Enums are how
you say "one of these, and nothing else", and you'll write a lot of them.
{% end %}

`impl MapFeature for Feature {}` promises the engine's `.map` format that `Feature` is
a thing a tile can hold. The trait asks for no functions of its own, so the `{}` is
empty. And the `derive` line now has `Serialize, Deserialize`: those come from serde,
and let this enum be written out and read back.

Next comes the reading itself:

{{ snippet(step="02-board", file="crates/game/src/level.rs", anchor="read") }}

{% newcomer(to="shuyi", topic="the format registry") %}
Everything a game reads from a file goes through
three parts. A **kind** is what you want (here `Level`). A **format** knows how to read
one kind from one sort of file (`MapText` reads `.map`). And the registry, `Formats`,
holds all the formats, and finds the right one for a file. Your code just says "load
me a `Level` from this file", and never cares what's in the file. So a game could
switch to a different level editor later, and only the format changes.
{% end %}

{% newcomer(to="shuyi", topic="the bundle") %}
The **bundle** is your game's files, the ones `shuyi::files!` put inside it.
{% end %}

{% newcomer(to="rust", topic="`Result`") %}
`Result<Level, Vec<ContentError>>` is the other type you'll see everywhere.
`Option` says "maybe a value". `Result` says "a value, or what went wrong": it's
either `Ok(value)` or `Err(problem)`. The `?` at the end of the `load` line says: "if
this is an `Err`, stop here and pass it up to whoever called; if it's `Ok`, carry on
with what's inside". `?` passes a problem up in a single character, and you'll use it
constantly.
{% end %}

`|n| TERRAIN_NAMES.named(n)` is a closure: what `MapText` asks of each word in a
legend, the terrain it names.

{% newcomer(to="rust", topic="the turbofish and `let _`") %}
`load::<Level>` fills in a generic by hand, to say which kind you want, a form of
writing people call the "turbofish". `let _ = ...` means "I know this gives something
back, and I don't need it".
{% end %}

If a level makes no puzzle, say there's no start, `read` reports it as a problem with
that file, along with every other problem, as the game loads. So you hear about a bad
level straight away, with its file name, and not when a player reaches it. Try it after
this step: remove `(2, 2): Start,` from the level, and run `cargo shuyi check`.

## What can change: `rules.rs`

Here's the most important file of your game. Make `crates/game/src/rules.rs`:

{{ snippet(step="02-board", file="crates/game/src/rules.rs", anchor="uses") }}

{{ snippet(step="02-board", file="crates/game/src/rules.rs", anchor="state") }}

{% newcomer(to="games", topic="the state") %}
The **state** is everything that's true right now, and could change.
In this puzzle, that's only where the player and the boxes are. The walls never move,
so the state just keeps a copy of the tiles. Whatever isn't in the state doesn't exist
as far as the rules are concerned.
{% end %}

Look at the top of the file: it uses no screens, no keys, no colors. That's on purpose.
In step 3, you'll see why this matters so much.

`Pos` is a position, an `x` and a `y`, and `Grid<TerrainId>` is the engine's
two-dimensional grid of terrains.

{% newcomer(to="rust", topic="a set") %}
`BTreeSet<Pos>` is a **set**: a collection with no
duplicates, which is just what boxes are, since no two share a tile.
{% end %}

Why `BTreeSet`, and not the better-known `HashSet`? A `BTreeSet` always keeps its
items in the same order, while a `HashSet`'s order differs from one run to the next.
Shuyi's rules must do exactly the same thing every time, on every computer. You'll see
what that buys you in step 5 and step 9. So in rules, always use `BTree`.

Now to build a `Puzzle` from a level:

{{ snippet(step="02-board", file="crates/game/src/rules.rs", anchor="new") }}

This function goes through the level's features, and checks that they make a puzzle.

{% newcomer(to="rust", topic="`Self` and `new`") %}
Reading it will show you a lot of Rust at once.

`Self` means "the type this `impl` is for". `Puzzle::new` is the usual way of
writing a function that makes a new one: `new` isn't special, it's just a habit.
{% end %}

{% newcomer(to="rust", topic="a `for` loop") %}
`for (&pos, feature) in &level.features` is a **loop**, running once for each feature,
and calling its parts `pos` and `feature` each time.
{% end %}

{% newcomer(to="rust", topic="`match`") %}
**`match`** is like an `if` for all the possibilities of a value. It tries each arm
from the top, and the compiler refuses to compile a `match` that misses a possibility.
This is one of the best things about Rust: add a new kind of `Feature` later, and the
compiler will take you to every `match` that needs to think about it.
`Feature::Start if player.is_some()` is an arm with an extra condition.
{% end %}

{% newcomer(to="rust", topic="`ok_or` and `?`") %}
`let player = player.ok_or("no start")?;` turns the `Option` into a `Result`: a `None`
becomes the error "no start", which `?` returns.
{% end %}

And then a few small functions that let others read the state:

{{ snippet(step="02-board", file="crates/game/src/rules.rs", anchor="getters") }}

{{ snippet(step="02-board", file="crates/game/src/rules.rs", anchor="targets") }}

Notice that `tiles`, `player` and `boxes` in the struct aren't `pub`, so no other file
can change them. These functions let others look, and only look. That's how it stays
true that only the rules can change the rules' state.

## Drawing it: `board.rs`

In step 1, you met the idea that graphics are a skin. Now you'll use it. Make
`crates/game/src/board.rs`:

{{ snippet(step="02-board", file="crates/game/src/board.rs", anchor="uses") }}

First, how much of the frame the level may use. A `Rect` is a rectangle: left, top, width,
height. This one leaves the top and bottom rows free for text:

{{ snippet(step="02-board", file="crates/game/src/board.rs", anchor="area") }}

### What a terrain looks like

{{ snippet(step="02-board", file="crates/game/src/board.rs", anchor="looks") }}

A `TerrainLooks` is the skin's half of the terrains: their names from `level.rs`, and
a look for each. Each row here is one terrain, in the order `level.rs` numbered them.
Each tile takes up *two cells*, side by side, because a cell is twice as tall as it is
wide, so two make a square. Floor is two spaces, a wall is two blocks, and a target is
`<>`. Then come two names from the palette, for the text color and the background.
There must be one row for each name: with one too few or too many, the game doesn't
compile.

Try changing a wall's look. Only the first part of the row changes:

{{ try_it(name="wall-look") }}

The names stay in `level.rs`, beside the rules, which read a level without ever
drawing it; the looks stay here, with the screen. To paint a terrain, the engine's
skin asks `TERRAINS` for its look.

### The skin

{% newcomer(to="shuyi", topic="the grid kit, scenes and skins") %}
The **grid kit** (`shuyi::prelude::grid`) paints maps for you. You build a
**scene**, plain data saying which terrain and which pieces are where, and a **skin**
paints it. A `GlyphSkin` paints with characters, and a sprite skin paints with pictures.
They take the same scene. So your rules and your scene are already ready for art.
{% end %}

{{ snippet(step="02-board", file="crates/game/src/board.rs", anchor="glyphs") }}

This names the palette's colors the skin uses for things this game won't draw (a path, a
cursor, a threat), and how fast a piece glides.

{% newcomer(to="programming", topic="a float") %}
`8.0` is a **float**, a number with a
fractional part.
{% end %}

Floats are fine here, as this is only how something looks. They are never
allowed in the rules: floats can round differently on different computers, and rules must
be the same everywhere.

### The pieces

Now the things that stand on the tiles. Each is described as data:

{{ snippet(step="02-board", file="crates/game/src/board.rs", anchor="piece") }}

`MapUnit` is the trait that tells the kit what it needs to know about a piece.

{% newcomer(to="rust", topic="an enum holding data, and `type Id`") %}
An enum's possibilities can hold data: `Who::Box(usize)` is a box with a number.
`type Id = Who;` fills in a blank the trait left, like a generic.
{% end %}

Then the code that paints the pieces:

{{ snippet(step="02-board", file="crates/game/src/board.rs", anchor="pieces") }}

It takes each piece, picks its characters and its color, finds its cell with
`glyph::cell_of`, and writes the characters there.

{% newcomer(to="rust", topic="`..cell` in a struct") %}
`Cell { glyph, fg, ..cell }` makes a
new cell with this character and text color, and everything else, like its background,
from the old one.
{% end %}

{% newcomer(to="rust", topic="a lifetime") %}
The `'a` in `Pieces<'a>` is a **lifetime**. A struct that holds a borrow (the `&`)
has to say so, so the compiler can check the borrowed thing lives long enough. You'll seldom
need to write these yourself: when you do, the compiler tells you what to put.
{% end %}

So the player's character is one small piece of data:

{{ try_it(name="player-look") }}

### The screen

The screen holds the state, and the name to show:

{{ snippet(step="02-board", file="crates/game/src/board.rs", anchor="boardview") }}

{{ snippet(step="02-board", file="crates/game/src/board.rs", anchor="board") }}

{{ snippet(step="02-board", file="crates/game/src/board.rs", anchor="new") }}

Starting it reads the level from the game's data, and builds the puzzle.

{% newcomer(to="rust", topic="`panic!`") %}
`unwrap_or_else(|e| panic!("{e}"))` says: if this is an error, **panic**, stop the
program with that message. A panic is for things that can't happen if the game is right.
{% end %}

The panic can't happen here, as `read` already checked this level when the game loaded. The comment
says so.

Then it builds its scene:

{{ snippet(step="02-board", file="crates/game/src/board.rs", anchor="scene") }}

The scene is built new every frame, from the state. That's a good habit: there's only one
copy of what's true, so what's on screen can never disagree with it. The **camera** picks
which part of the level is in view, here centred on the player.

{{ snippet(step="02-board", file="crates/game/src/board.rs", anchor="view") }}

{{ snippet(step="02-board", file="crates/game/src/board.rs", anchor="view_tiles") }}

The screen's jobs are the ones you saw on the title. For now, its only action is Cancel,
which goes back to the title with `Transition::Pop`:

{{ snippet(step="02-board", file="crates/game/src/board.rs", anchor="screen_top") }}

And `draw` puts it all together:

{{ snippet(step="02-board", file="crates/game/src/board.rs", anchor="draw") }}

`print(1, 0, ...)` prints the level's name at the top left, and the help goes on the last
row. `GLYPHS.paint(...)` then paints the scene in `AREA`.

The very last function of the file is what lets a test find this exact screen on the
stack, by asking "are you a `Board`?". Every screen you want a test to look inside
needs it:

{{ snippet(step="02-board", file="crates/game/src/board.rs", anchor="as_any") }}

Close the `impl` with a final `}`.

## Joining it up

`crates/game/src/stages.rs` is the file that was empty in step 1. It now names your stage,
reads your own data, and answers the title's question of what comes first. Replace the whole
file with this:

{{ snippet(step="02-board", file="crates/game/src/stages.rs") }}

{% newcomer(to="shuyi", topic="`Own`") %}
`Own` is the game's own part of its data, which `BasicData` carries for you
alongside the words and the keys, in `ctx.game.own`.
{% end %}

`game()` in `lib.rs` already
passes `stages::own` to `BasicGame::with_own`. That's why step 1 could say `Own = ()`,
a value that holds nothing, and you could change it here with no other change.

{% newcomer(to="rust", topic="`Box<dyn Screen>`") %}
`Box<dyn Screen<Data>>` means "a box holding some type that implements
`Screen`, and which type isn't known until the game runs". That is how a stack can hold
a title, a board and a menu all at once. You'll keep seeing it, and you can read it as
"any screen".
{% end %}

Now the words and the colors it asked for. In `files/en.ron`, add this before the last `}`:

{{ snippet(step="02-board", file="crates/game/files/en.ron", anchor="board", language="ron") }}

and in `files/palette.ron` add the game's own colors:

{{ snippet(step="02-board", file="crates/game/files/palette.ron", anchor="game", language="ron") }}

## Run it

```bash
cargo run
```

{% newcomer(to="programming", topic="reading the compiler's errors") %}
If the compiler has complaints, read them from the *top* down, as one mistake can cause
many later messages. Fix the first and run it again.
{% end %}

Compare with
[this step's copy](https://github.com/ibasho-corp/shuyi-engine/tree/main/site/tutorial/02-board)
when you're stuck.

Press Enter on the title, and you'll see the picture from the top of this page. Note that
the title now shows a line saying how to play: it appeared because `stages::names()` isn't
empty any more. Backspace goes back. That's `Transition::Pop`, taking the board card off the
stack, and showing the title that was underneath, unchanged.

Colors work like they did before, for your own colors as much as the engine's:

{{ try_it(name="box-blue") }}

## A test

Make `crates/game/tests/board.rs`.

{% newcomer(to="rust", topic="the `tests/` folder") %}
Each file in `tests/` is a separate little program.
{% end %}

{{ snippet(step="02-board", file="crates/game/tests/board.rs") }}

`on_board` and `board` are two helpers, used by every test from now on. This test checks that
the level's name is on screen, that the puzzle has one box, and that Cancel closes the
board. Run `cargo test --workspace`.

Notice that it reads the state (`puzzle.boxes()`) and not the picture. Tests of what happened
read the state. So you could repaint the entire game, and this test would never notice.

## What you learned

{% newcomer(to="rust", topic="the Rust in this step") %}
In Rust: `const`, tuple structs and arrays, `Result`, the `?` operator, `match`, `for`,
`Self`, `panic!`, and lifetimes when you can't avoid them, `dyn`, and why `BTreeSet`.
{% end %}

{% newcomer(to="games", topic="the ideas of making games in this step") %}
In making games: tiles, state, and data apart from code.
{% end %}

In Shuyi: `.map` files, the format registry and the bundle, `Own`, the grid kit, scenes and
skins, and cameras.

For another take on the same ideas, [chapter 3](@/learn/book/assets-and-formats.md) explains the
registry, and [chapter 2](@/learn/book/frame-and-skins.md) the skins. Next, you'll walk.

## Check yourself

{% check() %}
In `1.map`, where on the board is `(3, 2): Box`?

- [x] In the fourth column of the third row, counted from the top left. — Tiles are counted like cells, `(x, y)` from the top left, starting at 0 ([the level's file](#the-level-s-file)).
- [ ] In the third column of the second row. — Counting starts at 0, so 3 is the fourth column and 2 the third row ([the level's file](#the-level-s-file)).
- [ ] In the fourth column of the third row, counted from the bottom left. — `y` counts from the top, downward, as cells do ([the level's file](#the-level-s-file)).
{% end %}

{% check() %}
A level's `features` has `Start` twice. In `Puzzle::new`, the arm
`Feature::Start if player.is_some() => return Err("two starts".to_owned())` comes before
`Feature::Start => player = Some(pos)`. What happens?

- [ ] The second start replaces the first, and the player begins there. — The guarded arm comes first, so the second start never reaches `player = Some(pos)` ([what can change](#what-can-change-rules-rs)).
- [x] The second start returns the error "two starts", which `read` reports with the level's file as the game loads. — `match` tries each arm from the top, and the guarded arm takes a start once there is a player ([what can change](#what-can-change-rules-rs)).
- [ ] The game panics when the player reaches that level. — `read` checks each level when the game loads, so you hear of it straight away ([reading it](#reading-it-level-rs)).
{% end %}

{% check() %}
The rules keep the boxes in a `BTreeSet<Pos>`, not a `HashSet<Pos>`. Why?

- [ ] A `HashSet` may hold the same position twice. — Both are sets, with no duplicates; the difference is the order ([what can change](#what-can-change-rules-rs)).
- [ ] A `HashSet` can't be saved by serde. — The reason given is the order, which must be the same on every computer ([what can change](#what-can-change-rules-rs)).
- [x] A `BTreeSet` keeps its items in the same order on every run, and the rules must do the same thing every time. — A `HashSet`'s order differs from one run to the next ([what can change](#what-can-change-rules-rs)).
{% end %}

{% exercise(check="second-box", file="levels/1.map") %}
Add a second box to level 1, and a target for it to go on.

Hint: A box is a feature, like the one there: `(3, 2): Box`. Add another, on a floor tile,
then turn one more `.` into an `o`. Every box needs a target, so the game refuses a level
with more boxes than targets, and says so under *Problems*.
{% end %}

{% exercise(check="blue-walls", file="palette.ron") %}
Make the walls blue: both of their colors, `wall_fg` and `wall_bg`.

Hint: A color is `#` and three pairs of digits, for red, green and blue, each from `00` to
`ff`. Blue is a last pair well above the first two, like `#2040c0`.
{% end %}
