+++
title = "Undo"
description = "Actions of the game's own, and a History of commands that replays to take back a move."
weight = 50
aliases = ["learn/tutorial/05-undo/", "learn/tutorial/05-undo/play/"]

[extra]
step = 5
# The files its playground edits, in their tabs' order (ticket 2820).
files = ["levels/1.map", "palette.ron", "en.ron", "keymap.ron"]
# The Rust files its playground edits in the book's Codespace, in their tabs' order (ticket 2841).
rust = ["crates/game/src/action.rs", "crates/game/src/board.rs", "crates/game/src/lib.rs", "crates/game/src/title.rs", "crates/game/src/stages.rs"]
follows = "rules-as-commands"
+++

A puzzle needs undo: one wrong push, and the level can't be won. This step adds it, in two
parts. The game needs a new action, since "undo" isn't one of the engine's six. And it needs to
remember what happened, which is where commands pay off again.

{{ try_it(name="undone") }}

| File | What changes |
| ---- | ------------ |
| `crates/game/src/action.rs` | New: the game's own actions |
| `crates/game/files/keymap.ron` | A key and a button for Undo |
| `crates/game/src/board.rs` | Keeps a history, and takes back moves |
| `lib.rs`, `title.rs`, `stages.rs`, `tests/it/main.rs` | `UiAction` becomes `Action` |
| `crates/game/files/en.ron` | The help line mentions undo |
| `crates/game/tests/board.rs` | A test of undo |

## The game's own actions

So far, your game has used `UiAction`, the engine's six ready-made moves. A game that wants more
writes its own list. Make `crates/game/src/action.rs`:

{{ snippet(step="05-undo", file="crates/game/src/action.rs") }}

That's the whole list. `shuyi::action_set!` writes an enum of the engine's six moves, then
yours, and teaches the engine about them:

- The six keep their names (`Up`, `Down`, `Left`, `Right`, `Confirm`, `Cancel`), so the
  keymap and the title still read the same. The engine's own menus take them for theirs,
  the four directions repeat while held, and Escape always cancels.
- `Undo` is yours. It means nothing to the menus, and `: repeat` says it repeats while
  held: hold the key, and moves come off one after another. Leave `: repeat` off for an
  action that should fire once, as you wouldn't want a held key to confirm ten times.
- Every action must keep a key, and the player can change each one.

{% newcomer(to="rust", topic="a macro") %}
A **macro** is code that writes code. `action_set!` is called with `!`, takes the lines in
its braces, and writes the enum and an `impl ActionSet` in their place, the trait the
engine uses to learn about actions: their names in the keymap file, which repeat, what the
menus take each for. The `///` lines are doc comments, kept on what it writes.
{% end %}

Behind the macro there's a long form: a game whose actions don't fit it (two that share a
key, one the player can leave without one) writes the `impl` by hand. [Actions, never
keys](@/learn/book/actions.md#actions-of-a-game-s-own) shows it.

Now, swap the type everywhere. Add `pub mod action;` to `lib.rs`, with
`use crate::action::Action;` below its other `use` lines.

{% newcomer(to="rust", topic="`crate`") %}
`crate` means "this crate's own code".
{% end %}

Then, replace `UiAction` with `Action` in `lib.rs`, `title.rs`, `stages.rs`, `board.rs`, and
`tests/it/main.rs`. Your editor's find-and-replace is the tool for this. Each of those files also
needs `use crate::action::Action;`, or in the test, `use game::action::Action;`. The compiler
will list each one it can't find.

This is that generic from step 1 paying off: `BasicData<Action, stages::Own>` is the same form,
filled in differently, and the whole engine now works with your actions.

Give Undo its default key in `files/keymap.ron`, inside the `keys` of the layout, and its button
in the same file's `pad`, as `"Undo": ["West"],`:

{{ snippet(step="05-undo", file="crates/game/files/keymap.ron", anchor="undo", language="ron") }}

In the board, every action now counts, so `actions` gets simpler:

{{ snippet(step="05-undo", file="crates/game/src/board.rs", anchor="actions") }}

And your help line, in `en.ron`:

{{ snippet(step="05-undo", file="crates/game/files/en.ron", anchor="board", language="ron") }}

Here's what never naming a key buys you. Change the key in the keymap, and the words follow:

{{ try_it(name="undo-key") }}

## History

How would you write undo? You could save a copy of the whole state on every move. In a small
puzzle, that would work. There's a neater way.

A **`History`** is the state a level started in, and every command since. That's all
it holds, because that's all you need: since the rules always give the same result for the same
commands, you can get any earlier moment by starting again from the beginning and replaying.

{% newcomer(to="shuyi", topic="determinism") %}
This property has a name, **determinism**, and it's why rules may have no clock, no floats, and
no `HashSet`. It's also how replays, bug reports and online play work.
{% end %}

The board keeps a history beside the puzzle:

{{ snippet(step="05-undo", file="crates/game/src/board.rs", anchor="board") }}

In `Board::new`, start it from the first state, with `history: History::new(puzzle.clone()),` before
the `puzzle,` line. You need `use shuyi::core::History;` at the top.

{% newcomer(to="rust", topic="ownership and `.clone()`") %}
`.clone()` makes a copy: the history keeps its first state forever, while the
puzzle goes on to change.

Each value in Rust has one owner, and handing a value to a function hands
over ownership: you can't use it again afterwards. So if `History::new` was given `puzzle` itself,
the next line couldn't use it. `clone` makes a second one. Here the compiler's error would tell you
"value used after being moved", and that's what it means. You'll meet that error sooner or later, so
now you know how to read it.
{% end %}

It records only the commands the rules accepted, so a walk into a wall is no move:

{{ snippet(step="05-undo", file="crates/game/src/board.rs", anchor="send") }}

Undo rewinds it, replaying every command but the last. The rules are deterministic, so this always
gives the same state:

{{ snippet(step="05-undo", file="crates/game/src/board.rs", anchor="undo") }}

{% newcomer(to="rust", topic="`checked_sub`, and `if let … && let …`") %}
`checked_sub(1)` subtracts, and gives `None` if the answer would go below zero, as it
would here with no moves made. `if let ... && let ...` needs both to succeed, so the body runs only
if there's a move to take back, and the rewind worked.
{% end %}

Pressing undo at the start just does nothing.

And the board's `update` calls it:

{{ snippet(step="05-undo", file="crates/game/src/board.rs", anchor="update") }}

Notice that this `match` lists every action, with no `_` arm. So if you add an eighth action later,
the compiler will send you here to decide what it does. A catch-all would have quietly ignored it.

To see how the undo depends on that number, take back two moves at a time:

{{ try_it(name="undo-two") }}

## The test

{{ snippet(step="05-undo", file="crates/game/tests/board.rs", anchor="test_undo") }}

This is a neat test: it keeps a copy of the first state, and after a push and an undo, the whole state
must equal it, with `assert_eq!`.

{% newcomer(to="rust", topic="`PartialEq`") %}
That's only possible since `Puzzle` derives `PartialEq`.
{% end %}

The second
`h.keys("u")` checks that undoing at the start is harmless.

## What you learned

{% newcomer(to="rust", topic="the Rust in this step") %}
In Rust: ownership and `clone`, `crate::`, and `checked_sub`.
{% end %}

{% newcomer(to="games", topic="the ideas of making games in this step") %}
In making games: determinism, and how replaying commands can rebuild any moment.
{% end %}

In Shuyi: `ActionSet` and `action_set!`, and `History`.

[Chapter 4](@/learn/book/actions.md#actions-of-a-game-s-own) has more on a game's own actions, and
[chapter 5](@/learn/book/rules-as-commands.md#history-and-undo) on history. Next: one level isn't a
game.

## Check yourself

{% check() %}
`undo` sets the puzzle to `self.history.rewind_to(last)`, where `last` is the number of
moves less one. Where does that state come from?

- [x] The history starts again from the level's first state and replays every command but the last. — The rules are deterministic, so replaying the same commands always gives the same state ([history](#history)).
- [ ] The history kept a copy of the puzzle after each move, and hands back the one before last. — A `History` holds only the first state and the commands; replaying rebuilds the rest ([history](#history)).
- [ ] It steps the player the opposite way of the last move. — That couldn't pull a pushed box back; the history replays from the start instead ([history](#history)).
{% end %}

{% check() %}
`send` pushes a command onto the history only if `apply` gave `Ok`. The player walks one
step, bumps into a wall, then presses Undo. What does Undo take back?

- [ ] The bump into the wall, so nothing seems to happen until Undo is pressed again. — Only commands the rules accepted go into the history ([history](#history)).
- [x] The step, since the bump into the wall was never recorded. — A refused command changes nothing and isn't kept, so a walk into a wall is no move ([history](#history)).
{% end %}

{% check() %}
`action.rs` says `Undo: repeat`. Which actions repeat while their key is held?

- [ ] Only Undo. — The macro gives the six what `UiAction` has too, and the four directions repeat ([the game's own actions](#the-game-s-own-actions)).
- [ ] None but the four directions, since a game's own actions don't repeat. — `: repeat` makes one of yours repeat ([the game's own actions](#the-game-s-own-actions)).
- [x] The four directions and Undo, never Confirm or Cancel. — The six repeat as `UiAction`'s do, and Undo's `: repeat` adds it, so a held key never confirms ten times ([the game's own actions](#the-game-s-own-actions)).
{% end %}

{% exercise(check="undo-two-keys", file="keymap.ron") %}
Give Undo a second key, so the player can press either.

Hint: Undo's keys are the list `"Undo": ["u"]`. Add a key no other action has: `x` and `z`
are taken, `r` isn't.
{% end %}
