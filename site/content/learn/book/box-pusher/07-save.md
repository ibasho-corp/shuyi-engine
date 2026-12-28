+++
title = "Saving progress"
description = "The furthest level reached, which the engine's level select keeps in the player's storage, with a version so a later build can read it."
weight = 70
aliases = ["learn/tutorial/07-save/", "learn/tutorial/07-save/play/"]

[extra]
step = 7
# The files its playground edits, in their tabs' order (ticket 2820).
files = ["levels.ron", "levels/1.map", "levels/2.map", "levels/3.map", "levels/4.map", "levels/5.map", "palette.ron", "en.ron", "keymap.ron"]
# The Rust files its playground edits in the book's Codespace, in their tabs' order (ticket 2841).
rust = ["crates/game/src/stages.rs", "crates/game/src/board.rs"]
follows = "saves-and-settings"
+++

The player shouldn't have to start again each time. The level select from the last step already sees to
that: it remembers the furthest level reached, and the levels past it can't be chosen yet:

{{ try_it(name="locked") }}

Levels not reached are dim. Win the first, and the next lights up:

{{ try_it(name="reached-two") }}

This step writes no new screen. It looks at what the select keeps and where, at why it's careful,
and it proves it with tests, which is how you'd check any save, the engine's or your own.

| File | What changes |
| ---- | ------------ |
| `crates/game/tests/board.rs` | Tests of saving |

## Where saves go

A game never opens a file itself. It goes through **storage**, which the platform hands it:
a file on a computer, the browser's storage on the web, and only memory in a test.

{% newcomer(to="shuyi", topic="why a game goes through storage") %}
So the same code saves on every machine the game runs on, and a test needs no disk. It's the same idea
as actions, and as `ctx` itself: the game asks for a thing, and doesn't care how it's done.
{% end %}

Storage keeps small named texts, and that's all. `ctx.storage` has `read` and `write`, and a key names
each text, just as a key names each line of your words. It belongs to the player's profile, so two
people sharing a computer each keep their own.

## What is kept

{% newcomer(to="games", topic="a save's version") %}
Always write the *version* of your save's format into the save. Some day you'll change
what a save holds, and a player will still have an old one. A later build has to be able to tell what it's
reading, or it will read it wrong.
{% end %}

The select keeps a `LevelProgress` under the key `progress`: two numbers, written as RON, the text
format your files are in, `(version: 1, furthest: 1)`.

`furthest` is the furthest level reached, counted from 0, and `version` is the version of that shape.
`LevelProgress` has the engine's `SaveFormat`, which gives a save its name and its version, raised
whenever the shape changes. A `SaveHeader` reads only the version of a save, even one whose other fields
can't be read any more. So the engine can tell "this is from another version" apart from "this is
damaged".

Reading it has three answers, and the select keeps them apart. A save it could read gives a level. No
save it can use, none at all, one from another version, or a damaged one, counts as no progress: the
first level. And a storage that couldn't be read at all, a file another program holds or a browser
refusing once, means nobody knows what's kept.

What the select shows can fall back to the first level, and never fails. What it writes can't. It
writes when a level is won, and only a level further than the one kept. Had it taken a failed read for
"level 0", winning level 1 would write level 1 over a save that held level 4. So a read that fails
writes nothing.

Keep the two apart in any game: a value you show can fall back to a default, but a value that decides a
write must be one you actually read.

## Using it

The select reads what's kept the first time it's drawn, so a new select over the same storage, as on
the next run of the game, starts where the player got to. It's careful with what it reads: no further
than the last level, so an old save can't point past the end, if a later version has fewer levels.

A write can fail too, on a full disk. Then the player loses only their progress, and that's no reason to
stop their game: the select writes a warning in the game's log, and plays on.

You can read it yourself, for a title that says how far the player got:
`LevelProgress::furthest(&ctx.storage, PROGRESS_KEY)`. `PROGRESS_KEY` is `"progress"`, and a game
with a second list of levels keeps that one apart with `.kept_as("bonus")`.

A save of your own, a game's whole state say, is a type with `SaveFormat`, kept with the
engine's `KeptSave`, which takes the same care: it writes nothing over a save it couldn't read.
[Chapter 7](@/learn/book/saves-and-settings.md#a-save) shows one, piece by piece.

## The test

The Harness has a storage of its own, in memory, which starts empty for every test. At the top of
`tests/board.rs`, the `use` of the select names two more things, and the storage's trait comes in:

{{ snippet(step="07-save", file="crates/game/tests/board.rs", anchor="uses") }}

{% newcomer(to="rust", topic="naming a trait to use it") %}
You have to name a trait to call its functions. `Storage` is the trait that has `write`.
{% end %}

{{ snippet(step="07-save", file="crates/game/tests/board.rs", anchor="test_save") }}

It makes a brand new select to stand in for the next time the game starts, without any disk at all. And
since bad saves are the sort of thing players really do have, it's worth testing that those count as
nothing:

{{ snippet(step="07-save", file="crates/game/tests/board.rs", anchor="test_damaged") }}

{% newcomer(to="rust", topic="`&mut`") %}
`&mut h.ctx_mut().storage` is the changing kind of borrow, as writing changes it.
{% end %}

Now play this step in your browser from the button at the top of this page. Win a level, reload the page, and
the menu remembers. That save is in the browser's storage, and your code didn't need to know.

## What you learned

{% newcomer(to="rust", topic="the Rust in this step") %}
In Rust: `&mut` again, and that a trait must be named to use it.
{% end %}

{% newcomer(to="games", topic="the ideas of making games in this step") %}
In making games: versions in saves, treating a bad save as no save, and never writing over a save
you couldn't read.
{% end %}

In Shuyi: `Storage`, `LevelProgress`, `SaveFormat` and `SaveHeader`.

[Chapter 7](@/learn/book/saves-and-settings.md) has more on saves. The game is now whole. Next: the things that
make it pleasant.

## Check yourself

{% check() %}
The text under `progress` was written by a build whose `LevelProgress` has another version.
What does `LevelProgress::furthest` answer?

- [x] 0, the first level, as if nothing were saved. — A save of another version counts as no progress ([what is kept](#what-is-kept)).
- [ ] An error that says the save is from another version. — `furthest` never fails: it returns a plain number ([what is kept](#what-is-kept)).
- [ ] The level it holds, read as well as it can be. — Reading a save of another shape is how a game reads it wrong. `SaveHeader` reads the version first ([what is kept](#what-is-kept)).
{% end %}

{% check() %}
The player wins a level, and the disk is full. What does the select do?

- [ ] It stops the game with the error, so the player knows. — Losing the progress is no reason to stop a game ([using it](#using-it)).
- [x] It writes a warning in the log, and the game goes on: the player loses only their progress. — A write that fails loses only what it would have kept ([using it](#using-it)).
- [ ] It tries again every frame until the write works. — It writes when a level is won, once ([what is kept](#what-is-kept)).
{% end %}

{% check() %}
Level 4 is saved. The storage fails to read once, and the player then wins level 1. What does
the select write?

- [ ] Level 1, as the read gave nothing. — A failed read isn't taken for "nothing saved" ([what is kept](#what-is-kept)).
- [ ] Level 4 again, to be safe. — It couldn't read the 4, so it has nothing to write back ([what is kept](#what-is-kept)).
- [x] Nothing, so level 4 stays saved. — A read that fails writes nothing ([what is kept](#what-is-kept)).
{% end %}

{% check() %}
The select reads no further than the last level. What does that guard against?

- [ ] A save from another version of the format. — That already counts as no progress ([what is kept](#what-is-kept)).
- [ ] A player who has won every level. — Winning the last level keeps the furthest on the list already ([using it](#using-it)).
- [x] A save that names a level past the last one, from a version of the game with more levels. — An old save can't point past the end of a shorter list ([using it](#using-it)).
{% end %}

{% exercise(check="yard-first", file="levels.ron") %}
Make The yard, `levels/5.map`, the first level of the game, and keep all five.

Hint: The order of `levels.ron`'s list is the order of play. Your progress counts levels from
the top of that list, so a level you reached may now be a different one.
{% end %}
