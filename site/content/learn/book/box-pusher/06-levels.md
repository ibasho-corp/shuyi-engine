+++
title = "Levels and a menu"
description = "A level list as a file, the engine's level select, and a result handed back to it when a level is won."
weight = 60
aliases = ["learn/tutorial/06-levels/", "learn/tutorial/06-levels/play/"]

[extra]
step = 6
# The files its playground edits, in their tabs' order (ticket 2820).
files = ["levels.ron", "levels/1.map", "levels/2.map", "levels/3.map", "levels/4.map", "levels/5.map", "palette.ron", "en.ron", "keymap.ron"]
# The Rust files its playground edits in the book's Codespace, in their tabs' order (ticket 2841).
rust = ["crates/game/src/level.rs", "crates/game/src/stages.rs", "crates/game/src/board.rs"]
follows = "games-and-screens"
+++

One level isn't a game. This step adds four more, a list of them, and a menu to choose from:

{{ try_it(name="level-menu") }}

The stack of screens gets a third card too, so you'll see how screens talk to one another.

| File | What changes |
| ---- | ------------ |
| `crates/game/files/levels/2.map` to `5.map` | New: four more levels |
| `crates/game/files/levels.ron` | New: the list of levels |
| `crates/game/src/level.rs` | Reads the list, and every level on it |
| `crates/game/src/stages.rs` | `Own` holds every level, and the title starts the engine's level select |
| `crates/game/src/board.rs` | Starts on a chosen level, and hands back a result |
| `crates/game/files/en.ron` | The menu's words |
| `crates/game/tests/board.rs` | `on_board` goes through the menu, and new tests |

## The levels

Add these to `crates/game/files/levels/`. Designing levels is half of making a puzzle game, and
you're welcome to change them once the step works. These four were each checked to be winnable.
Step 9 has a test that proves it.

`2.map`:

{{ snippet(step="06-levels", file="crates/game/files/levels/2.map", language="ron") }}

`3.map`:

{{ snippet(step="06-levels", file="crates/game/files/levels/3.map", language="ron") }}

`4.map`:

{{ snippet(step="06-levels", file="crates/game/files/levels/4.map", language="ron") }}

`5.map`:

{{ snippet(step="06-levels", file="crates/game/files/levels/5.map", language="ron") }}

Here's how the second looks, when you reach it. The camera has more to frame, but no code had to
change for that:

{{ try_it(name="level-two") }}

## The list

Name them in `crates/game/files/levels.ron`, in the order they're played:

{{ snippet(step="06-levels", file="crates/game/files/levels.ron", language="ron") }}

A list in a file means the order is data too. Swap the first and last, and level 5 comes first,
with no code changed:

{{ try_it(name="levels-order") }}

The list is a kind of asset of the game's own, read as RON. In `level.rs`:

{{ snippet(step="06-levels", file="crates/game/src/level.rs", anchor="list") }}

It's the three parts from step 2 again. `LevelList` is a new **kind**, a plain type with a name for
error messages (that's all `AssetKind` asks). `Ron::<LevelList>::new()` is its **format**, which the
engine provides for any type. Add it to the **registry**, in `formats()`, below the other:

{{ snippet(step="06-levels", file="crates/game/src/level.rs", anchor="register") }}

{% newcomer(to="rust", topic="a struct around a `Vec`") %}
`Vec<String>` is a list of texts, and `pub struct LevelList(pub Vec<String>)` wraps it in
a type of its own. `#[serde(transparent)]` tells serde to read the file as just the list inside.
You get to it as `.0`, the first field.
{% end %}

`read_all` shows a good habit: it doesn't stop at the first bad level. It tries them all, gathering
every problem into `errors`, so when you run `cargo shuyi check` you see everything that's wrong at
once.

It also refuses a list with no level at all. The game starts on the first level, `Board::new(ctx, 0)`,
and an empty list has no first: without that check the game would crash on the player's machine. With
it, an empty `levels.ron` is one more problem `cargo shuyi check` names, on the file it's in. Whenever a
screen will take an item of a list by its place, check there that the list has it.

{% newcomer(to="rust", topic="`extend`") %}
`errors.extend(...)` adds a whole list to a list.
{% end %}

Now `Own` holds them all. In `stages.rs`, the `level` field becomes `levels`:

{{ snippet(step="06-levels", file="crates/game/src/stages.rs", anchor="own") }}

and the board takes which one:

{{ snippet(step="06-levels", file="crates/game/src/board.rs", anchor="new") }}

{% newcomer(to="rust", topic="indexing with `[]` and `usize`") %}
`ctx.game.own.levels[level]` picks one item from a list by its position, counted from 0.
A position past the end panics, and the `# Panics` part of the comment warns of that. `usize` is the
kind of number used for positions.
{% end %}

Also add `pub level: usize,` to the top of `struct Board`.

## The menu

{% newcomer(to="shuyi", topic="the engine's screens and widgets") %}
Before you write a screen, look for it in the engine. `shuyi::ui::widgets` has menus, lists
and question boxes, and `shuyi::ui::screens` has whole screens: options, key bindings, and a
level select.
{% end %}

A menu of levels is the same in most games with levels: a title, a row a level, the focus moved with
the keys, a level opened with Confirm, and Cancel back to the title. So the engine has it, ready-made:
`LevelSelect`. All it asks of your game is two things, how many levels there are and how to open one.
In `stages.rs`:

{{ snippet(step="06-levels", file="crates/game/src/stages.rs", anchor="uses") }}

{{ snippet(step="06-levels", file="crates/game/src/stages.rs", anchor="levels") }}

`LevelSelect<Data>` is a screen of your game, as `Board` is. Its first closure counts the levels on the
list, and its second makes the screen that plays level `n`, counted from 0: a board.

{% newcomer(to="rust", topic="a closure as a function") %}
Neither closure uses anything from around it, only what it's handed, so Rust can pass each as a plain
function, which is what `LevelSelect::new` asks for. `Box::new(...)` puts the board in a box, as
`first` has done since step 1.
{% end %}

Then the title starts the select rather than the board, and the select goes on the list of screens:

{{ snippet(step="06-levels", file="crates/game/src/stages.rs", anchor="first") }}

{{ snippet(step="06-levels", file="crates/game/src/stages.rs", anchor="screens") }}

{% newcomer(to="rust", topic="`_` for a parameter") %}
`first(_: &mut Ctx<Data>)` takes the context the title hands it, and `_` says it doesn't need it.
{% end %}

The select's words are keys of the engine's, and your `en.ron` says them in your game's words: its
title, a level's row with `{n}`, counted from 1 since people count from 1, and the help line:

{{ snippet(step="06-levels", file="crates/game/files/en.ron", anchor="levels", language="ron") }}

{{ try_it(name="menu-words") }}

Up and Down move the focus, wrapping round, with the engine's sounds, and the pointer works too. If a
level is chosen, the select pushes your board. If the player cancels, it pops back to the title. So
only the title ever leaves the game, and only where the platform allows it, which means nothing here
can leave a browser tab frozen.

Only Level 1 is bright for now. The select opens a level once the one before it is won, and it
remembers that: [step 7](@/learn/book/box-pusher/07-save.md) says where.

## A result

Now the stack has three cards: title, menu, board. What should happen when a level is won? The menu
should move on to the next level. But the board doesn't know about the menu, and shouldn't: it's only
a board. So how does the news get across?

A screen that finishes can hand a value to the one below it. It pops with a **result**,
and the one below hears it in `uncovered`. Neither has to know what the other is, beyond the type
of the value that they agree on.

The select and your board agree on the engine's `LevelWon`, which carries the level won. In `board.rs`:

{{ snippet(step="06-levels", file="crates/game/src/board.rs", anchor="result") }}

When the level is won, Confirm pops the board with what happened. In the board's `update`, above
`Action::Cancel`:

{{ snippet(step="06-levels", file="crates/game/src/board.rs", anchor="won") }}

The board's help lines in `en.ron` should now say so, and that Cancel goes back to the levels:

{{ snippet(step="06-levels", file="crates/game/files/en.ron", anchor="board", language="ron") }}

{% newcomer(to="rust", topic="a match guard") %}
`Action::Confirm if ... =>` is a **match guard**, an arm that counts only if its condition is
true too. If it's false, `match` goes on to try the next arm, which here is the plain `Action::Confirm
=> {}`. So a Confirm on a level not yet won does nothing.
{% end %}

The select hears it in its own `uncovered`. It asks the result whether it is a `LevelWon`,
`result.and_then(ScreenResult::take::<LevelWon>)`, and if so opens the next level and moves its focus
there, stopping at the last. A screen of your own hears a result of your own the same way:
[chapter 6](@/learn/book/games-and-screens.md#asking-the-screen-below) shows one.

## The tests

`on_board` in `tests/board.rs` needs another Enter now, and the stack has grown:

{{ snippet(step="06-levels", file="crates/game/tests/board.rs", anchor="on_board") }}

Every test that uses it keeps working. That's why it was a helper. Now a test of the whole flow:

{{ snippet(step="06-levels", file="crates/game/tests/board.rs", anchor="test_result") }}

It wins level 1, and checks that the board has gone, the select's focus moved on, and that Enter opens
level 2. `h.screen::<LevelSelect<game::Data>>()` finds the select on the stack, and `focus` asks it
where its focus is.

## What you learned

{% newcomer(to="rust", topic="the Rust in this step") %}
In Rust: `Vec`, a closure passed as a function, match guards, and indexing with `[]`.
{% end %}

In Shuyi: the engine's `LevelSelect`, `AssetKind` and `Ron`, and results between screens.

[Chapter 6](@/learn/book/games-and-screens.md) explains screens and their results. Next: the game should
remember how far you got.

## Check yourself

{% check() %}
You swap the first and last names in `levels.ron`. What has to change in the code for
level 5 to come first?

- [x] Nothing: the order of the list is data, read from the file. — The list names the levels in the order they're played ([the list](#the-list)).
- [ ] `Board::new` needs the new order of the levels. — The board takes a position on the list, and the list comes from the file ([the list](#the-list)).
- [ ] The select's rows must be written again in the new order. — The select counts the levels on the list, whatever its order, and makes a row for each ([the menu](#the-menu)).
{% end %}

{% check() %}
Two of the maps on the list are broken. What does `read_all` do?

- [ ] It stops at the first broken level and reports that one. — It tries them all, so you don't fix one problem only to find the next ([the list](#the-list)).
- [x] It tries every level and gathers each problem into `errors`, so `cargo shuyi check` shows them all at once. — `errors.extend(...)` adds each level's problems to the list ([the list](#the-list)).
- [ ] It leaves the broken levels out and loads the rest. — The problems are gathered and reported, not hidden ([the list](#the-list)).
{% end %}

{% check() %}
`levels.ron` holds `[]`. What happens?

- [ ] The game starts with no level, and the menu is empty. — The board starts on the first level, which an empty list doesn't have ([the list](#the-list)).
- [x] `read_all` returns a problem on `levels.ron`, which `cargo shuyi check` shows. — It refuses a list with no level ([the list](#the-list)).
- [ ] The game crashes when it opens the first level. — It would without the check: `read_all` refuses the list before any screen asks for a level ([the list](#the-list)).
{% end %}

{% check() %}
The board pops with `LevelWon(1)`, and the select hears it in `uncovered`. What does the
player see?

- [ ] The board of the next level, pushed by the select at once. — `uncovered` opens the next level and moves the focus there. Enter pushes its board ([a result](#a-result)).
- [ ] The select with its focus where it was, as it can't know which board was won. — The two agree on the type `LevelWon`, which carries the level ([a result](#a-result)).
- [x] The select, with the focus on Level 3, ready for Enter to start it. — `LevelWon(1)` is the second level, counted from 0, and the focus moves on to the next ([a result](#a-result)).
{% end %}

{% check() %}
The game has five levels. What does the code you wrote tell `LevelSelect` about them?

- [x] How many there are, and how to open one: a board on level `n`. — Its two closures, in `levels()` ([the menu](#the-menu)).
- [ ] Their names, so it can list them. — Its rows say `levels.level` with `{n}`, from your `en.ron` ([the menu](#the-menu)).
- [ ] Which of them are open, from the levels' files. — The select opens a level once the one before it is won ([the menu](#the-menu)).
{% end %}

{% exercise(check="three-boxes", file="levels/2.map") %}
Give level 2 a third box and a third target, and keep it a level that can be won. The game
tries every way of playing it to check.

Hint: A box needs room around it: one against a wall can only slide along it, and one in a
corner can't move at all. Put the third box in a row of its own, with a target to its right.
{% end %}
