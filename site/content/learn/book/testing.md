+++
title = "Testing"
description = "The Harness plays a game with no window, bots play its rules, records replay with a hash per step, and a frame is text or a PNG."
weight = 80

[extra]
part = "chapters"
chapter = 8
+++

{% newcomer(to="programming", topic="what a test is") %}
Once a game is more than a few screens, you can't check it all by playing it after every
change. A **test** is a small program that plays part of your game and checks what
happened, and you run hundreds of them in seconds, every time, with no effort. When you
break something by accident, a test tells you right then, and names the line.
{% end %}

A game on Shuyi Engine is tested with no window and no sound card. Its rules are plain
functions of their state. The game runs headless in the engine's **Harness**, frame by
frame. A frame is text a test can read, and a PNG a person can look at. Tests are the
review: a change is done when a test proves it.

Which test to write depends on what changed:

| What changed | Its test | Reads |
| ------------ | -------- | ----- |
| A rule | a unit test of the rules | the state and the events |
| Something true of every input | a property test | the state |
| A screen, a flow between screens | a Harness test | the screens, a screen's view |
| What the tools answer | a test calling the contract | the answer |
| A look | a text snapshot of the frame, or a picture | the frame |

{% newcomer(to="rust", topic="`#[test]` and `assert_eq!`") %}
A test is a function with `#[test]` above it, which `cargo test` finds and
runs. A test passes if it reaches its end. `assert_eq!(a, b)` stops it, as failed, if `a`
and `b` differ, and `assert!(x)` does if `x` is false. Tests usually sit in a `mod tests`
at the end of a file, or in the game's `tests/` folder.
{% end %}

## The rules

A rule's test builds a state, applies commands and reads what happened
([chapter 5](@/learn/book/rules-as-commands.md#turnrules)). The same seed and the same
commands always give the same state, so such a test never **flakes**, passing one run and
failing the next.

A test you write checks the cases you thought of. A **property** is something that should
hold for any input, and a property test tries hundreds of random ones for you. If one
fails, it shrinks it down to the smallest input that still fails. With `proptest` among
the dev-dependencies (crates only the tests use):

{{ snippet(file="src/testing.rs", anchor="property") }}

{% newcomer(to="rust", topic="`proptest!`, a range and a closure") %}
`proptest!` is a macro from that crate, so what's inside has its own form.
`seed in any::<u64>()` means any 64-bit number, and `commands in
prop::collection::vec(0..3_u8, 0..40)` means a list of up to 39 numbers, each 0, 1 or 2.
`0..3` is a **range**, including its start and not its end. `let run = || { ... };` keeps
a small nameless function that takes nothing, so the test can run the same play twice.
`&n` takes the number out of the reference the loop gives, and `[...][usize::from(n)]`
picks item `n` of a list, after turning `n` into the type used for counting.
{% end %}

## The Harness

On the short path, `game().harness()` starts the game at its first screen with no window,
in frames of 1/60 of a second. A test drives it and reads it:

- `keys("Enter Right")` presses and releases each key chord in turn, by the names of the
  game's default keys; `pad("South")` presses a controller button by its place,
  `act(action)` whatever key the player bound to an action, `hold(chord, seconds)` holds a
  key, and `wait(seconds)` lets time pass;
- `screens()` is the stack, `top_screen()` its top's name, `screen::<T>()` the screen of
  type `T` (one whose `as_any` gives it), `ctx()` the context, `sounds()` the sounds asked
  for, `quit_requested()` whether the game asked to quit, and `snapshot()` the frame as
  text.

[Chapter 6](@/learn/book/games-and-screens.md#a-test-of-it) has a test of the flow, and
[chapter 2](@/learn/book/frame-and-skins.md#why-tests-read-the-view) one that reads a view.

## Many tests at once

`cargo test` runs your tests on every core. Each Harness is a game of its own, so they
share nothing. A debug build also counts your game's memory for `cargo shuyi run --perf`, in
your tests too: a few nanoseconds for each allocation, on every core as on one. If your
tests don't need the count, turn it off in `.cargo/config.toml`:

```toml
[target.'cfg(all())']
rustflags = ["--cfg", "shuyi_no_heap_count"]
```

`perf` then shows no heap, and `bench` can't count instructions.

## A look

Most tests shouldn't care how the game looks, so that a new color breaks nothing. A test of
a look is the exception: it compares `h.snapshot()` with a file kept in the repository,
which it writes only when asked (an environment variable the test reads). Read the new file
before keeping it. For a picture:

```bash
cargo shuyi frame-png garden.png --keys "Enter Right Enter" --scale 2
```

That command makes this:

{{ try_it(name="book-frame-png") }}

`--keys`, `--pad`, `--act` (an action by name, pressed by its key) and `--wait` are the steps, `--scale` the size, and `--target <id>` a
target's display. The picture is for people; tests read the state.

Motion needs more than one picture. `--every 0.05 --count 8` paints 8 frames, the first
right after the steps and then one every 0.05 seconds, as one sheet with each frame under
its time (`+50ms`); `--columns` sets how many go in a row. `--apng` writes them as an
animated PNG instead, for a README or a store page, and `--gif` as a GIF, for the places
that take only a GIF; its colours are exact, so a frame of more than 256 colours is refused
rather than dithered. In the MCP session, `frame_png` takes
the same `every` and `count` and answers the sheet.

An animated picture in your README can be kept current like any other file a tool makes.
Write the arguments in a `preview` part of `shuyi.ron`, as you would type them after the
file's name (`preview: (args: ["--keys", "Enter", "--every", "0.05", "--count", "40",
"--apng"])`), and `cargo shuyi frame-png --preview` writes `preview.png` beside it. One test,
`shuyi_cli::frame_png::preview::check(&project, &MyTools)`, then fails when what your game
shows has changed and the picture hasn't, and says the command that remakes it. Hello,
Grid's README shows its own.

Still pictures of your game, for its docs or a page about it, are kept the same way. Name
each in a `shots` part of `shuyi.ron`, with its arguments (`shots: {"title": (args:
["--scale", "1"])}`), and `cargo shuyi frame-png --shots` writes each to
`shots/<name>.png` (`--shot <name>` writes one). The test is
`shuyi_cli::frame_png::kept::check_shots(&project, &MyTools)`: it names the first pixel
that differs, and fails on a file in `shots/` that no shot names too. This book's pictures
of Hello, Grid are its shots.

That picture is the raster's, painted in software. To check that your window draws the same
pixels, give your game a `capture` feature (`capture = ["shuyi-app/capture"]`) and a plan, a
RON file of the same steps with captures between them:

```ron
(
    steps: [
        wait(1),
        capture("title"),
        keys("Enter"),
        wait(0.25),
        capture("garden"),
    ],
)
```

```bash
SHUYI_CAPTURE=capture/frames.ron cargo run --features capture
```

The game runs the plan frame by frame, with no saves read or written and no sound, compares
each capture's window with the raster, writes both pictures and `capture.txt` under
`target/capture`, and exits 0 when they match, 1 when one doesn't (with a picture of where)
and 2 when the plan can't run. A plan's `tolerance` (`(channel: 2, pixels: 0)` unless it
says) is how far the window may be from the raster. On Linux CI it runs under `xvfb-run`, as
this engine's own `render` job does.

## Bots

{% newcomer(to="games", topic="a bot") %}
A **bot** is a player made of code: it picks the next command from the state. Why would you
want one? It can play your game a thousand times while you watch, finding the rule that
never ends, or telling you how often a player can win.
{% end %}

`shuyi_core::play` lets bots play a game to its end, or to a turn limit:

{{ snippet(file="src/testing.rs", anchor="bot") }}

`check` is what the rules offer to say whether a command would be allowed, without changing
anything.

{% newcomer(to="rust", topic="implementing a trait") %}
`impl Bot<Garden> for Gardener` keeps the promise of the trait `Bot`, for the
garden's rules, with one function: `choose`.
{% end %}

{% newcomer(to="rust", topic="a tuple, `dyn` and a panic") %}
`&mut [((), bot)]` lends a list of who plays: each a **tuple** of a side and a bot. The
garden has one player, whose side is `()`, a value holding nothing. `&mut dyn Bot<Garden>`
means "lend me some type with this trait". `.unwrap_or_else(|e| panic!("{e}"))` opens a
`Result`, and on an error stops the program with its message. A **panic** like this is for
what should never happen, and here that's a game that can't even start.
{% end %}

`RandomBot` picks one of the legal commands from a seed of its own, and the core has bots
that plan on copies of the game. A test then holds the game to how often a bot should win:

{{ snippet(file="src/testing.rs", anchor="test_bot") }}

{% newcomer(to="rust", topic="an iterator chain") %}
`(0..50).map(...).filter(...).count()` plays 50 seeds, keeps the wins, and counts
them. `(10..50).contains(&wins)` asks whether `wins` is in that range. In the text `"{wins}
wins in 50"`, `{wins}` is filled in with its value, printed if the test fails.
{% end %}

In a game whose tools give a playtest (a `grid` game's do), `cargo shuyi playtest --tries 20`
plays each of its named bots 20 times on every core: how each try ended, a record of each
with `--json` for `replay`, and, when the game gives checks, whether each bot wins as often
as the game wants. Twenty or a hundred tries are a sample, so each share comes with its 95%
interval (`band 50–75% · 95% 40–58%` for 49 wins in 100): a bot is marked too hard or too easy
only when the whole interval misses the band, and `~ maybe` when the share misses but the
interval still reaches it. Every report also gives a measure's p10, p50 and p90 over the tries
(nearest rank), and a `Quantile` check holds one inside a band ("the slow tenth reach the mark by
turn 80"), which a game tuned by its pacing keeps in CI. A `grid` game starts with one bot and no
checks, a plain bot run.

A game that steps in time has no commands to pick, so its bots are **pilots**: each gives its
seat's input every step. `RandomPilot` taps an action at random; `LookaheadPilot` tries each of
a few moves on a copy of the game, a little way ahead, and plays the one your score likes
best. Snake's `cargo shuyi playtest` has both play a minute 20 times, and its `playtest.ron`
says the one that looks ahead eats more (`examples/snake/src/tools.rs`).

## Proving a level winnable

A bot tells you how often a player wins. For a puzzle, you want more: that a level *can* be won
at all. `shuyi_core::solve` tries every line of play, shortest first, until one reaches
an outcome you ask for:

{{ snippet(file="src/testing.rs", anchor="solve") }}

`solve(&start, goal, limits)` takes the start, which outcomes count (`goal`), and how far to look
(`Limits::DEFAULT` keeps 100 000 states, with no limit on a line's length). It answers one of three:

- `Solve::Solved { commands, .. }`: a shortest line from the start that wins. Its commands,
  applied to the start, win, so it doubles as a replay.
- `Solve::Exhausted`: every line was tried, and none wins. That proves the level can't be won,
  but only if `legal_commands` lists every command the game allows.
- `Solve::LimitReached`: the search stopped at its limit first. It proves nothing either way. A
  state that counts its turns, as the garden's does, is never the same as one of another turn,
  so a player who can walk forever never runs out of new states, and a level with no win ends
  here, not in `Exhausted`.

`solve` compares whole states. A game with no luck whose state counts its turns says what to
compare instead: it implements `SearchKey`, whose `search_key` gives everything its rules read
and nothing they don't (not the turn), and calls `solve_keyed` with the same arguments. Each
place is then searched once, and the line found is still a shortest one. Two states with equal
keys must have the same legal commands, children and outcome, since the search keeps only the
first: a turn limit `outcome` reads belongs in the key, and so does an RNG the rules draw from.
The book's box pusher does this ([chapter 9](@/learn/book/box-pusher/09-test.md)). The garden
draws luck every turn, so its key would differ at every step, and it is searched with `solve`.

An `Err` is a bug in the game, not in the level: a command its own `legal_commands` listed that
`apply` refused.

The garden has luck, and the search plays the state as it stands, its RNG included. So *a line
is a line for that seed*: on another seed the same commands may wilt a seed and lose. That's
right for a puzzle and its seed, and it says nothing about other seeds.

{{ snippet(file="src/testing.rs", anchor="test_solve") }}

A game proves its levels in its tools' `check`, so `cargo shuyi check` fails on a level that
can't be won: a `grid` game's tools do, with a `ContentError` on the stage's map. A search that
stops at its limit is a warning there instead (`ContentError::as_warning`): `check` lists it
under `warnings` and still passes, since nothing in the files is shown wrong.

## Proving a level has no dead end

A level that can be won along one line can still trap a player beside it: a box pushed into a
corner, a key spent on the wrong door. That is a **dead end**: a state the game hasn't ended,
from which no line wins any more. A bot, a fuzzer or a playtester only finds one if it happens
to play into it, and can never show there is none. `shuyi_core::check_no_dead_ends` can, by
making every state the level can reach:

{{ snippet(file="src/testing.rs", anchor="dead_ends") }}

It takes what `solve` takes, and answers one of three:

- `Liveness::Live`: every reachable state was made, and from each one the game hasn't ended,
  the goal can still be reached.
- `Liveness::DeadEnd { commands, dead, cut, .. }`: a proven dead end. `commands` is the
  shortest line from the start into one, the same every run, so it replays straight into the
  trap; `dead` counts the dead ends found. When `cut` is 0 no line into any dead end is
  shorter. When a limit cut some states, a shorter line may lead to a state that reaches only
  cut ones, which might still win: that state is never reported.
- `Liveness::LimitReached`: no dead end proven, but a limit cut the search. Never a pass.

A state with an outcome is an ending, never a dead end: the game told the player. So a goal
of winning asks "can the level always still be won, unless the game has said it's lost?",
and `|_| true` asks "can the game always still end?", a softlock check. The solver's rules
hold: a game whose state counts its turns calls `check_no_dead_ends_keyed` with its
`SearchKey`; every command is the searcher's, so with an opponent `Live` means some line of
play still wins; luck is part of the state; and `Live` holds only among the commands
`legal_commands` lists.

A state is proven a dead end only once every state it can reach was made. The garden's
player can always walk on, and its luck and turn change every step, so no state ever is:

{{ snippet(file="src/testing.rs", anchor="test_dead_ends") }}

A puzzle with no luck and a key, such as the book's box pusher, is the kind it proves: a
box pushed against a wall it can't come back from answers `DeadEnd`, with the line that
pushed it there.

## Records and replays

A player reports a bug, and you can't make it happen. If your game is deterministic, you
don't have to guess: the seed and the commands are the whole play, and they fit in a small
file. A **record** of them replays by the game's own rules, with the state's **hash** (a
short number worked out from the whole state) after every step:

{{ snippet(file="src/testing.rs", anchor="replay") }}

`cargo shuyi replay <record>` does the same from the game's tools. Given two records that
should play alike, it answers with the first step whose hashes differ, and that step's
command is where to look. A record that says what made it
([chapter 7](@/learn/book/saves-and-settings.md#a-save)) is refused by another build of the
game ([`SH3007`](@/learn/errors/sh3007.md)) rather than compared.

## Recording a session

A record of commands holds the rules and nothing else. It can't tell you why a menu got
stuck, or why the music and a screen fell out of step. A **session record** holds everything
the platform gave the whole game, frame by frame: the clock, the keys and buttons, what the
system said, the music's position, and the saved files as they were when the game loaded. No
code of your game takes part in making one.

In a test, `Harness::start_recording` starts the game the way a device does, showing its
loading card and then running its load, and records from the very first frame.
`Harness::from_session` makes a new Harness ready to play that record, and `play_all` or
`play_to(frame)` plays it, in the same game:

{{ snippet(file="src/testing.rs", anchor="session") }}

`first.session()` gives the record so far as an `Option`, because a Harness that isn't
recording has none.

{% newcomer(to="rust", topic="`.unwrap()` and `None`") %}
`.unwrap()` opens a `Result` or an `Option`, and stops the test if there's an
error or nothing inside, which is fine in a test: a game that can't start should fail it.
`None` in `assert_eq!(played.first_difference, None)` is that same
nothing: no frame differed.
{% end %}

Each frame of a record also holds a hash of what happened in it: the screens open, the sounds
and music asked for, and whether the game quit. It never covers the picture, so a new color
breaks no record. `played.first_difference` names the first frame that happened differently,
with both hashes, and the game stops on that frame, so a test can read `screens()` right
there. Frames count from 1, and the first two are the card and the load, however many frames
the load took while recording. Until the game has
loaded, `screens()` is empty, and what needs the game itself, such as `ctx()`, stops the test.

`played.limits` lists what the playing can't promise, such as a record made without a stamp
of its build, one that stopped early, or one that doesn't hold all of the saved files. A
record that another build of the game made is refused by `from_session`, unless you pass
`Stamps::Ignore` in place of `Stamps::Check`.

After the record's last frame, the same scripts as ever go on from where it ended: `keys`,
`pad` and `wait`. The music then comes from the Harness's own stand-in for a sound card, and
`limits` says so.

Three things differ from `game().harness()`:

- A key press reaches the screen even when the screen doesn't declare that action, as it does
  on a device.
- `start` and `start_recording` give the load's errors as their `Err`, rather than stopping
  the test. `Harness::start` is the same start with no recording.
- What a test changes behind the platform's back isn't in the record, so it won't play back:
  `act`, `ctx_mut` and `screen_mut`. Press the keys instead.

To keep a record, `record.to_ron()` is its text, one frame per line, so two records compare
frame by frame in any diff tool. `SessionRecord::from_ron` reads it back. The name to give the
file is `*.session.ron`.

### Sessions from your own builds

You don't need a test to get a record. A debug build (what `cargo run` makes) records every
run, and when you quit it writes the record to a folder called `sessions/`, inside the folder
where the game keeps its saves. The last ten stay. A build for players (`--release`) records
nothing, because a record holds what the player pressed and what they saved.

Something went wrong just now and you don't want to quit? If your game has a debug menu, it
lists *Save session*, which writes the record so far and carries on. In a browser, where a
page has no folders, that entry downloads the file instead.

Now play it, from the command line, with the path the game's log printed:

```bash
cargo shuyi run --session path/to/1730000000000.session.ron
```

This runs the game with no window, from its real start, through everything that happened, and
answers with the screens and the scene where the session ended. If this build plays it
differently, say because you changed a rule, the answer isn't `ok`, and its
`session.first_difference` names the frame where the two first parted. Everything else in the
answer is that frame's, so you read the game at the moment it went another way. A record made
by another build of the game is refused, since it may differ for that reason alone; add
`--any-stamp` to play it anyway.

Two things to know about your game:

- `shuyi run` needs to start your game the way your binary does. On the short path it already
  can. If you wrote your own `Start`, move it from `main.rs` into your library, and have your
  tools' `session_from` play the record from it.
- The comparison is made from a **hash** of each frame: a short number worked out from what
  happened in it, such as the screens open and the sounds asked for. To put your rules in it
  too, give the screen that holds them a `state_hash` method. Then a difference is found at the
  frame the rules moved, not only when a screen or a sound shows it.

### Keeping a session as a test

Once you have fixed the bug, the session that found it is a good test: it fails if the bug
comes back. Copy the file into your game's `tests/` folder and play it there:

{{ snippet(file="src/testing.rs", anchor="keep_session") }}

The record is stamped with the build that made it, so any change to your game's files makes
the test refuse it. If that change was meant, make the file again with this build, keeping the
same key presses:

```bash
SHUYI_BLESS=1 cargo test golden
```

`assert_session` does this when `SHUYI_BLESS` is `1`. The test's name has `golden` in it so that
this command finds it. Read what changed in the file before you commit it. If the game now reads
its keys differently, blessing fails and says so, and you record the session again.

## The game's scenarios

A game keeps its **play guide** in `play.ron`, beside `shuyi.ron`: what the game is, what
holds once it is won and once it is lost, and its **scenarios**. A scenario is a name, the
game's start options, the steps a script plays, and what must hold after them, each read at a
pointer into what `cargo shuyi run` answers:

```ron
(
    about: "Eat food, grow, don't hit a wall or yourself.",
    win: [],
    lose: [Is("/scene/data/over", "true")],
    scenarios: [
        (name: "starts at three cells", steps: [act("Confirm")],
         expect: [Is("/scene/data/length", "3"), Is("/top_screen", "stage")]),
        (name: "a wall ends it", steps: [act("Confirm"), wait(5.0)],
         expect: [Is("/scene/data/over", "true")]),
    ],
)
```

`Is` compares the value there, `Has` wants one, `Exists` wants the pointer to be there, and
`Holds` finds an item in a list or a word on the `/frame`. `cargo shuyi verify` plays each
scenario in a fresh game and judges it; it passes only when every one does, and a failure
names the scenario, the expectation, the value it found and the frame. So "it works" is the
engine's verdict, not your word. A game made with `shuyi new` has a `play.ron` from the
start, and its CI runs `cargo shuyi verify` after the tests, so it judges every pull request:
a blank game's one scenario opens the title, and a grid game's adds three of its stage (it
starts, one step, and the goal reached by the solver's shortest winning line, which a test
of the stage keeps in step with its map). Its `about` is a placeholder sentence: write your
own. `cargo shuyi verify --guide` prints the guide, and an agent reads it first: the game's
controls by screen come from its keymap file, never from `play.ron`, so they can't drift. Add
a scenario for each thing the game must do.

### When is it finished?

`play.ron` also holds the game's **ship bar**, `ship:`: what a finished game has, so that you,
or an agent working for hours alone, can check it rather than guess. `cargo shuyi verify
--complete` plays the scenarios, then checks each part through the game's tools, never its
code: the title opens; the menus lead into play by Confirm; play pauses; there are settings
that rebind the keys; the HUD's values are in the scene; a scenario wins, one loses, and the
game restarts after the end; the scene counts enough levels; `audio.ron` has music and
sounds; there are credits; no `{{` or `TODO` is left in the text; and the web export builds.

```ron
ship: (
    play: [act("Confirm")],              // from the title into play
    hud: ["/scene/data/score"],          // what the HUD shows, in the scene
    levels: (at: "/scene/data/levels", min: 3),
),
```

`ship:` holds only the game's own facts; the rest have defaults, the engine's screens' names
(`pause`, `options`, `key_bindings`) among them. A game that pauses without a screen of its
own, a menu drawn over the map with the map still on top, says so in its scene and names that
value as `pause_at: "/scene/data/paused"`. Each part missing comes with its problem code,
`SH2201` to `SH2213`, which `cargo shuyi explain` turns into how to fix it. A new game's
`play.ron` has the bar written out and commented, and fails it at first: no pause, no
settings, no credits, no music, a placeholder `about`. It says nothing of how the game looks
or whether it is fun.

## Golden values

A record kept in the repository pins what the game does: its hash at every step, in a
**golden table** beside the tests, the answers known to be right. With `shuyi-assets`'s
`golden` feature in its dev-dependencies, a test reads a table with
`shuyi_assets::golden!("tests/golden/stage.ron")`, checks each row (`check("step 007",
hash)`), and calls `assert`. A table starts as a file holding `{}`; a test that fails prints
the rows that moved and the new table, to copy into the file when the change was meant. A row
that changes is a play that changed: the same seed and commands no longer give the same game,
so old records of it no longer replay. Run the tests on every platform the game ships for, and
the table says whether they all play alike.

## Live, between calls

`cargo shuyi run --script "Enter Right" --frames 30` plays a script once and answers. The MCP
server keeps one game running between calls, for an agent
([chapter 10](@/learn/book/tools-for-agents.md#the-mcp-server)). And a debug build running in
its window can be attached to: built with the game's `link` feature, it listens, and `cargo
shuyi attach` plays steps on it and takes a picture of the real window.

## Running them

`cargo test --workspace` runs every test, and the game's CI runs them on every pull request
with the rest of its gates: formatting, clippy (Rust's checker of good style), `cargo shuyi
check` (with `--target all`) and `cargo shuyi lint`. The game's `AGENTS.md` lists the fast ones to run
before a push, and the `shuyi-gates` skill all of them.

## When a test fails

A test that fails is doing its job. `cargo test` names the test, the file and line, and the
two sides. Here a test expected the title alone on the stack, and the game had pushed the
garden:

```text
---- screens::tests::confirm_opens_the_garden_and_leaving_asks_first stdout ----

thread 'screens::tests::confirm_opens_the_garden_and_leaving_asks_first' (74264) panicked at src\screens.rs:317:9:
assertion `left == right` failed
  left: ["title", "garden"]
 right: ["title"]
```

`left` is the first thing you gave `assert_eq!`, what the game did, and `right` is what you
said it should be. Decide which is wrong, then fix that one. Run just this test while you do:

```bash
cargo test confirm_opens
```

A few others you will meet:

**A key name the keymap doesn't know.** Key names in a test script come from the same list as
the keymap's, so a typo stops the test, and says what it would take:

```text
bad chord in test script: unknown key chord "Entr"; expected a key such as "h", "0", ";", "Left", "Enter", "Escape", "Space", "Tab", "Backspace" or "F1", optionally prefixed by "Shift+"
```

*`called Option::unwrap() on a None value`* on `h.screen::<GardenScreen>()`. Either that
screen isn't on the stack, so print `h.screens()`, or it has no `as_any` to be found by
([chapter 6](@/learn/book/games-and-screens.md#asking-the-screen-below)).

**A key that does nothing.** `game().harness()` hands a screen only the actions it declares, so
look at its `actions` ([chapter 4](@/learn/book/actions.md#when-it-goes-wrong)).

**A test that passes one run and fails the next.** In a game like this one, that isn't bad
luck: something outside the state got in, such as a clock or a hash map's order
([chapter 5](@/learn/book/rules-as-commands.md#when-it-goes-wrong)).

## Check yourself

{% check() %}
In a game like the garden, a test passes one run and fails the next. What does that tell you?

- [x] Something outside the state got into the rules, such as a clock or a hash map's order. — The rules are functions of their state alone, so a result that changes means something else reached them ([when a test fails](#when-a-test-fails)).
- [ ] It was bad luck, so run it again until it passes. — In a deterministic game a flaky test isn't luck: the same seed and commands always give the same state ([the rules](#the-rules)).
- [ ] The Harness skipped some frames because the machine was busy. — The Harness runs headless in frames of 1/60 of a second, whatever the machine is doing ([the Harness](#the-harness)).
{% end %}

{% check() %}
Each frame of a session record holds a hash. What does that hash cover?

- [ ] The picture on the screen, pixel by pixel. — It never covers the picture, so a new color breaks no record ([recording a session](#recording-a-session)).
- [x] What happened in the frame: the screens open, the sounds and music asked for, and whether the game quit. — That is the frame's hash, and `first_difference` names the first frame where it differs ([recording a session](#recording-a-session)).
- [ ] The player's settings, so a changed setting shows up. — The record holds the saved files as they were at the load, but the frame's hash is of what happened in that frame ([recording a session](#recording-a-session)).
{% end %}

{% check(to="rust") %}
In the property test, `commands in prop::collection::vec(0..3_u8, 0..40)` makes lists of numbers. Which numbers can be in them?

- [ ] 0, 1, 2 or 3. — The end of `0..3` isn't in the range, which is why `n` can pick item 0, 1 or 2 of a list of three commands ([the rules](#the-rules)).
- [ ] Any number from 0 to 40. — `0..40` is how long each list may be, up to 39 items, not the numbers in it ([the rules](#the-rules)).
- [x] 0, 1 or 2. — A range like `0..3` includes its start and not its end ([the rules](#the-rules)).
{% end %}
