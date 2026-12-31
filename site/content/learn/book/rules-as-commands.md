+++
title = "Rules as commands"
description = "A game's rules are a state that changes only through commands, deterministic, with a history and a hash."
weight = 50

[extra]
part = "chapters"
chapter = 5
+++

{% newcomer(to="shuyi", topic="why the rules change only through commands") %}
Most of what's hard about a game comes later: undo, saving a game in progress, a replay
of how someone got that bug, a bot that plays it, a test that doesn't need a screen,
online play. Each of those needs to rebuild or repeat the game, exactly.

You get all of them from one rule, if you keep it from the start.
{% end %}

A game's rules are a **state**, and that state changes *only through commands*. A
**command** is plain data saying what a player asks for:
"plant a seed here". The same state and the same command always give the same events
and the same new state, on every machine, which is called being **deterministic**.
That is what replays, bug reports, bots, undo and online play all rest on.

{% newcomer(to="games", topic="the state") %}
The **state** is everything that's true right now and could change.
{% end %}

The chain is short, and worth learning by heart. A key press becomes an **action** (the
keymap, [chapter 4](@/learn/book/actions.md)), an action becomes a **command** (the
screen, [chapter 6](@/learn/book/games-and-screens.md)), and a command changes the
**state** (the rules, this chapter), which the screen then shows. In Hello, Grid, your keys
steer your piece and send it, which is one command, to move it; the rules move it, then the
foe takes its step, and the stage shows the new state, on turn 2:

{{ shot(example="hello-grid", name="stage", alt="Hello, Grid's stage on turn 2: a walled grid, your piece (an at sign) two cells right of where it started and one up, the foe (an ampersand) one cell lower than it started, and the goal in the top right corner") }}

A turn game sends a command for each thing a player does. A real-time game sends its
inputs once per fixed step instead, 60 steps a second, counted from whole nanoseconds
so every machine steps alike. This chapter is about turn games, until
[Rules in fixed steps](#rules-in-fixed-steps) near its end.

## The state and its commands

The garden's rules know nothing of screens, keys or the clock:

{{ snippet(file="src/rules.rs", anchor="state") }}

{% newcomer(to="rust", topic="an `enum` with data, and `Vec<bool>`") %}
Each `enum` is one of a fixed list. `Event::Moved(usize)` is a possibility
that carries data: moved, and to which plot. `Vec<bool>` is a list of true-or-false,
one for each plot.
{% end %}

{% newcomer(to="rust", topic="`Serialize`, `Deserialize` and `pub`") %}
`Serialize` and `Deserialize`, derived here, write the code that turns a value into
text and back. It's what lets a state be saved and hashed, as you'll see below.
`Garden`'s fields have no `pub`, so nothing outside this file can change them: code
elsewhere has to send a command, and the compiler enforces it.
{% end %}

## TurnRules

The rules implement `shuyi_core::TurnRules` for their state.

{% newcomer(to="rust", topic="a trait") %}
`TurnRules` is the engine's **trait**,
its list of functions a turn game's rules promise to have.
{% end %}

{{ snippet(file="src/rules.rs", anchor="rules") }}

{% newcomer(to="rust", topic="the `type` lines and `Result<(), Refusal>`") %}
The `type` lines fill in the trait's blanks: this game's command, event,
error and outcome. `Result<(), Refusal>` is either "fine, nothing more to say",
`Ok(())`, or a refusal, `Err(...)`.
{% end %}

{% newcomer(to="rust", topic="`?`, `&self` and `&mut self`") %}
`self.check(command)?` is the line that makes `apply` all or nothing. The `?` says: if
`check` refused, hand that refusal back now, before anything has changed. The compiler
helps too: `check` has `&self`, so it can't change the state, and `apply` has `&mut
self`, so it may.
{% end %}

{% newcomer(to="rust", topic="a match guard, and reading a list's item") %}
`Command::Left if self.at == 0 => ...` is a match arm with a guard: it only fits if
the `if` is true too. `self.plots[self.at]` reads item number `at` from the list,
counting from 0.
{% end %}

{% newcomer(to="rust", topic="an iterator chain") %}
`.into_iter().filter(|command| ...).collect()` goes through the three commands, keeps
those that pass, and gathers them into a list. `.all(|&grows| grows)` asks whether
every plot grows.
{% end %}

Its contract:

- **Deterministic.** Luck comes from a seeded random number generator kept in the
  state, `SimRng`. A **seed** is the number it starts from: the same seed, the same luck.
  It never comes from outside, so a game is rebuilt by replaying its commands. No clock,
  no files, no **floats** (numbers with a fractional part, whose results can differ
  between machines): integers count the same everywhere.
- **All or nothing.** `apply` either changes the state and says what happened, or
  refuses the command with a reason and changes nothing.
- `check` gives `apply`'s answer without changing anything, luck included.
- `legal_commands` lists commands `check` accepts, always in the same order.
- Once `outcome` is `Some`, the game is over and `legal_commands` is empty.

A screen sends the commands (the garden's `update`, in
[chapter 6](@/learn/book/games-and-screens.md#asking-the-screen-below)) and shows the
state; it never changes the state itself. To see that the rules decide everything,
change one of them. Here, planting stops costing a seed:

{{ try_it(name="book-free-seeds") }}

That's one line of the rules. No screen and no drawing changed, and the whole game
follows. Numbers in the game's files work the same way. With a chance of 0 percent, no
seed ever grows, and the rules' `outcome` ends the game:

{{ try_it(name="book-out-of-seeds") }}

A rule's test needs no screen at all:

{{ snippet(file="src/rules.rs", anchor="test") }}

{% newcomer(to="rust", topic="`matches!` and a slice") %}
`matches!` asks whether a value fits a pattern, and `|` inside it means "or".
`events[..]` is the whole list, seen as a slice so it can be matched.
{% end %}

## History and undo

A `History` is the state a game started in and every command since. Since the rules are
deterministic, that's enough: any earlier point is rebuilt by replaying, which is what
undo, rewind and saving a game in progress need. There's no need to keep a copy of the
state for each move.

{{ snippet(file="src/rules.rs", anchor="history") }}

A history is written as its first state and its commands, which is also what a record
of a play is.

A `BoundedHistory` keeps only the latest commands, for a game played for months.

## Determinism and the hash

How do you know two runs really played the same? Comparing whole states by eye doesn't
scale.

{% newcomer(to="programming", topic="a hash") %}
A **hash** is a short number worked out from a whole value, and it changes if any
of it does.
{% end %}

`shuyi_core::state_hash` hashes any state that serializes, the same on every platform
and every run. Two runs that should agree compare their hashes step by step, and the
first step that differs is where to look:

{{ snippet(file="src/rules.rs", anchor="hash") }}

{% newcomer(to="rust", topic="a closure and `.unwrap()`") %}
`let play = |seed| { ... };` keeps a small nameless function in a name, so
the test can call it twice. `.unwrap()` opens a `Result`, and stops the test if it's
an error.
{% end %}

A state hashes the same each run only if it serializes the same: its maps must be
`BTreeMap` and its sets `BTreeSet`, which keep their items in order, never a hash map,
whose order changes from run to run.

## Luck

One `SimRng` serves a small game. Its catch: every draw moves every later one, so a
new draw for a sound or a tie break changes what a recorded game replays. Keep a
**stream** per purpose instead, `SimRng::stream(seed, "weather")`: a draw on one never
moves another. `fork("level")` makes a child for a sub-task, and moves its parent by two
draws however much the child draws.

`RandomSource` gives every generator the helpers a game reaches for: `range(1..7)` for
a die, `chance(1, 4)` for one in four, `pick` of a list, `shuffle` of a deck and
`pick_weighted` of `(weight, item)` pairs. A `Bag` deals each of its items once before
any repeats, as a puzzle deals its pieces:

{{ snippet(file="src/rules.rs", anchor="luck") }}

To skip time, `binomial(n, 1, 1000)` counts how many of `n` tries at one in a thousand
succeed, in at most 256 draws, and `counts(n, &weights, &mut out)` splits `n` tries by
weight, a `binomial` a weight.

Each helper takes a fixed number of draws, and their values never change in a later
engine, so a saved game and its replays stay as they were. Never take a simulation's
luck from the `rand` crate, whose values may change in a minor release.

## Time in rules

Rules have no clock, so they count what they have: turns, or in a real-time game, steps.
`shuyi_core::timer` has the two timers a game sets and forgets. A `Countdown` fires once
and is the cooldown too; an `Every` repeats. They live in the state, so they save, hash
and replay with it:

{{ snippet(file="src/rules.rs", anchor="time") }}

A turn game advances them by one where its turn ends, in `apply`. A real-time game
advances them by one in each step, stepping its rules once for each of `input.ticks()`,
so a timer fires on the same step at 30 and at 60 frames a second. `input.dt()` is the
seconds since the last frame, for what only looks, such as a glide or a blink: a rule
timed by it would change with the frame rate, and replays would stop agreeing.

### A turn game driven by time

In an idle or a management game, time moves by itself. Its screen keeps a `TimedTurns`
(`shuyi::ui`): `update` sends the rules one command a frame, such as `Advance(steps)`,
and `send` the player's between. `owe(steps)` catches up on hours at once in slices, over
several frames, and `catching_up()` gives the progress for a bar. Its docs have an example.

## Rules in fixed steps

A real-time game's rules implement `shuyi_core::TickSim` instead of `TurnRules`.
There are no commands: each step gets a `TickInput`, what each player pressed, held
and let go of since the last step, and answers with what happened. Here a bee flies
over the garden while Left or Right is held, a plot every 10 steps:

{{ snippet(file="src/rules.rs", anchor="tick") }}

`ActionId(2)` is an action by its place in the game's list of actions,
counting from 0: the rules name actions that way, so they need nothing but the
engine's core.

{% newcomer(to="programming", topic="comparing two true-or-false values") %}
`left == right` is true when neither is held, and when both are.
{% end %}

The contract is `TurnRules`' first one: the same state and input always give the same
events and the same new state. Events are also the only way out of a step: a sound or
a picture comes from what `step` returns, never from inside it.

A screen doesn't step the rules itself. It keeps a `TickDriver` (`shuyi::ui::tick`), and
its `update` calls `driver.update(&mut self.bee, input)` with the frame's input. The
driver steps the rules as many times as the frame has steps due (`input.ticks()`, 0 to
4) and hands back each step's events with its number. Frames and steps don't line up:
on a 120 Hz screen every other frame has no step, and a late frame has several. So the
driver keeps what each frame read until a step takes it:

- each press is pressed in one step, the first one after it, and each release in a step
  after its press's, so a quick tap is never lost;
- a key's repeats never reach a step: the step reads what is held instead;
- an action pressed twice before a step waits, so the next steps have each press and
  release in turn.

A screen whose rules step calls `driver.clear()` from its `covered`, so a press made
just before a pause menu opens doesn't fire after it closes.

A **record** of a real-time run is its seed and each step's input, a `TickRecord`, with
the stamp of the build that made it. `TickDriver::recording` keeps one as the game
plays, and `tick::replay` plays it again, giving the state's hash after each step:

{{ snippet(file="src/rules.rs", anchor="tick-test") }}

{% newcomer(to="rust", topic="`use` in a function, and `vec!`") %}
`use` lines inside a function name things for that function alone.
`vec![UiAction::Right]` is the list of actions held in each of those frames.
{% end %}

The record holds what each step saw, after the driver handed out the presses, so it
replays the same whatever frame rate made it. A record from another build is refused,
naming what differs: a new version of the rules may step the same inputs differently.

## Positions and angles

Rules have no floats: a float can round differently on another machine, and a replay
would drift. A position, a speed or a size that isn't whole tiles is an `Fx`
(`shuyi_core::Fx`), a **fixed-point** number counting in steps of 1/256 of a pixel, and a point or a speed is an
`FxVec2`. An area is an `FxRect`, and a direction an `Angle`, 256 steps a turn,
clockwise on the screen:

{{ snippet(file="src/rules.rs", anchor="fixed-point") }}

{% newcomer(to="programming", topic="fixed point") %}
An `Fx` is a whole number underneath: 1.5 px is stored as 384, which is 1.5 × 256.
Adding two is adding the whole numbers, so every machine gets the same answer.
{% end %}

`*` and `/` round down, toward the smaller number, so a position just left of 0 is in
pixel −1, and a result too big to hold stops at the largest one instead of jumping to
the other end. To slow a speed by a factor (friction, drag, letting go), use
`mul_toward_zero`, or `scale_toward_zero` on an `FxVec2`: they round toward 0, so a
speed going left stops as one going right does. With `*`, a speed of −1/256 px slowed
by 15/16 rounds down to −1/256 again, and creeps left for ever. A length or a
distance is worked in wider numbers, so it never overflows: it is the true length rounded
down to a 256th of a pixel, and only past about 8 million pixels does it stop at the
largest `Fx`. `Angle::atan2` gives the angle of a
point (to the nearest of its 256 steps), and `sin_fx` and `cos_fx` the way back.
`sin_fx`, `cos_fx` and `FxVec2::from_angle` round toward 0, so a shot fired at an angle
and one at its mirror fly as mirrors. `sin` and `cos` give the finer value they come
from, a `Fixed<16>`: the type of a fraction between −1 and 1, counting in steps
of 1/65,536, whose `Fixed::<16>::ONE` is the sine of a quarter turn. A screen draws an `Fx` at
`floor_px()`, the pixel it is in. ADR-0191 has the details.

## Many things at once

A real-time game keeps its things (motes, enemies, shots) as plain structs in an
**arena**, an `Arena<T>` (`shuyi_core::Arena`), a field of its state. `insert` puts a thing in and
gives back its `Id<T>`, which another thing keeps to name it; `get` and `remove` take
that id. A removed thing's id never names anything again, even when its place is reused,
so a shot that kept the id of an enemy already gone finds nothing instead of a
newcomer. `iter` and `iter_mut` visit the things in id order, the same on every
machine. The arena saves and loads with the state and hands out the same ids after a
load, and `dump()` writes one line per live thing (`#3.0 Mote { hp: 2 }`) for a test or
a person to read.

That is not what the tools read. The `scene` answer's data, which a game gives with
`Scene::with_data`, is the arena's serde form: every slot with its generation, the empty
ones too, and the free list, so an agent sees which ids come next. With the core's
`schema` feature on, `Arena<T>` and `Id<T>` describe that form as a JSON Schema, as the
core's timers, tweens, bags and story state do, so a state holding them derives
`JsonSchema` whole. An id is one 64-bit integer there, the generation in the high half:
a reader in JavaScript keeps it as a `BigInt`, since a plain number rounds it once the
generation is large. `JSON.parse` alone already rounds it before a `BigInt` sees it: read
the number's own digits (a reviver's `context.source`, or a JSON parser that keeps
integers whole), then make the `BigInt` from them.

## Scenes that wait

"The gardener walks to the gate, says good morning, waits two turns, rings the bell, and
the gate is open from then on" is an **event sequence**: steps the rules run one at a
time, where a step may wait. An `EventSequence` (`shuyi::core::sequence`) is an id and
its steps. `Do(chore)` hands the game a chore and goes on; `Await(chore)` hands it one and
waits until the game says it is done; `Dialogue(scene)` waits until the scene ends;
`Wait(n)` waits `n` turns or steps; `Set` writes a story variable and `If` tests them;
`Run(id)` runs another sequence and comes back. The chores are the game's own type:

{{ snippet(file="src/rules.rs", anchor="sequence") }}

The `SequenceRunner` is where the morning is and what it waits on, kept in the state
beside the story's variables, so it saves, hashes and replays with them. It never walks
the gardener or shows a line itself. `run` goes as far as it can and gives back what the
game does now, each a `Cue`; `finish` says an `Await` or a scene is over, from a command in a
turn game or a step in a real-time one; `advance(1)` counts a turn or a step off a
`Wait`, and does nothing while none waits:

{{ snippet(file="src/rules.rs", anchor="sequence-test") }}

`finish` while nothing waits on it is an error, and changes nothing. A sequence's tests
read story variables only: a game that branches on who is there sets a variable for it.
A game runs several sequences at once with a runner each. ADR-0212 has the details.

A game writes its sequences in files, one a file, named by its id (`sequences/morning.ron`):

```ron
(
    steps: [
        Await(WalkToGate),
        Dialogue("good_morning"),
        Wait(2),
        Do(RingBell),
        Set(var: "$gate_open", value: "true"),
    ],
)
```

The format `shuyi::assets::sequence::SequenceRon` reads each file, and
`sequence::check` checks them all at load, with the game's dialogue scenes and story
declarations, and builds the sequences `run` takes. It names the file and the step's
line of each problem: a `Run` of a sequence no file has, sequences that run each other in
a circle, a chain of `Run`s or `If`s more than 16 deep, `Wait(0)`, a scene or a variable
the game lacks, a value of the wrong type, and a character in a test.

## Quests over the story

"Pick three plots once the gate is open" is a **quest**: objectives whose state comes from
the story so far. A `QuestDef` (`shuyi::core::quest`) is an id, a title and a summary as
text keys, a test that starts it, and its objectives, each a `done_when` test; it may also
fail on a test (`with_fails_when`) and name a sequence to run when it is done
(`with_sequence`). An objective may be optional, shown only when a test holds, and carry a
number variable and its target for a view's "2 of 3":

{{ snippet(file="src/rules.rs", anchor="quest") }}

A quest counts nothing itself. The game counts what is picked in a story variable, as it
would for a scene to read, and the objective reads it. The `QuestLog`, in the state beside
the story's variables, is where each quest is: `update` works the states out from the
variables and gives back what changed, each once, as `QuestEvent`s. A quest starts when its
test holds; its objectives are read only while it is active, and once done stay done; it
is done when every objective that isn't optional is, and failed when its `fails_when` holds
before that. A done or failed quest stays so, and a quest both done and failing in one call
is done:

{{ snippet(file="src/rules.rs", anchor="quest-test") }}

A turn game calls `update` where a command changed the story, a tick game once a step.
`objective.progress(&story)` and `objective.shown(&story)` are for the game's quest
screen and change nothing. `QuestEvent::Done` carries the sequence the quest names: the
game starts its `SequenceRunner`. A quest's tests read story variables only, as a
sequence's do. ADR-0216 has the details.

A game may write its quests in files instead, a list of them a file (`quests/farm.ron`),
each test in the story language, as a `.dlg`'s `@if` is, and each optional field written as
its value:

```ron
(
    quests: [
        (
            id: "plots",
            title: "quest.plots.title",
            summary: "quest.plots.summary",
            starts_when: "$gate_open",
            fails_when: "$day > 5",
            objectives: [
                (
                    id: "pick",
                    text: "quest.plots.pick",
                    done_when: "$picked >= 3",
                    progress: (var: "$picked", target: 3),
                ),
            ],
        ),
    ],
)
```

The format `shuyi::assets::quest::QuestRon` reads each file, and `quest::check` checks them
all at load, with the English text, the ids of the sequences `sequence::check` built and
the story declarations, and gives the quests in the order of their ids, as `update` takes
them. It names the file and the line of each problem: a quest id twice (in two files too),
a quest with no objectives, an objective id twice in a quest, a text key, a sequence or a
variable the game lacks, a test that doesn't read or has the wrong type, a character in a
test, and a `progress` that isn't a number.

## A rules crate of their own

A game made with `--template grid` keeps its rules in a crate of their own,
`crates/rules`, which may depend on the engine's core and plain data only. `cargo shuyi
lint` checks that fence: no floats, hash maps or clock in the rules' code
([`SH2103`](@/learn/errors/sh2103.md)), and no screen, device or tool crate, nor a crate
of outside luck, under them ([`SH2104`](@/learn/errors/sh2104.md)).

## When it goes wrong

**The rules ask for something a type doesn't have.** Take the `Serialize` off `Garden`,
and everything that saves or hashes it stops compiling. The message's last lines tell
you what to add:

```text
error[E0277]: the trait bound `Garden: serde::Serialize` is not satisfied
   = note: for local types consider adding `#[derive(serde::Serialize)]` to your `Garden` type
```

**A float in the rules.** Make `grow_percent` an `f32`, and the compiler stops you first,
because a type that derives `Eq`, exact equality, can't hold one, and floats don't have
that:

```text
error[E0277]: the trait bound `f32: Eq` is not satisfied
```

Not every float meets that. In a `grid` game, `cargo shuyi lint` finds the rest. In a `blank` game, with
no rules crate for it to fence, it says so under `limits`, and keeping floats out is up to you.

**A replay that disagrees.** If two runs with the same seed and commands give different
hashes, something from outside the state got in: the clock, a hash map's order, a random
number from outside `SimRng`. The first step that differs names the command to look at
([chapter 8](@/learn/book/testing.md#records-and-replays)).

**Nothing happens when you press a key.** A refused command changes nothing, and the
screen above ignores the refusal with `let _ =`. So a walk into the edge is silent, as
it should be. If you expected a change, ask the rules directly in a test, and read the
refusal: `assert_eq!(garden.apply(&Command::Left), Err(Refusal::Edge))`.

## Who moves

The bots of [chapter 8](@/learn/book/testing.md) play any rules that also say whose move
it is and which turn it is:

{{ snippet(file="src/rules.rs", anchor="sides") }}

{% newcomer(to="rust", topic="`()` as a side") %}
A garden has one player, so its side is `()`, a value holding nothing, and
`side_to_move` has nothing to give back.
{% end %}

## Check yourself

{% check() %}
The garden's `apply` starts with `self.check(command)?;`. What does that line do when
`check` refuses the command?

- [x] `apply` hands back the refusal at once, before anything in the state has changed. — That is what makes `apply` all or nothing: it changes the state and says what happened, or refuses and changes nothing ([TurnRules](#turnrules)).
- [ ] `apply` carries on, and changes only the parts of the state the refusal allows. — A refused command changes nothing, not even part of the state ([TurnRules](#turnrules)).
- [ ] The game stops with an error, since a refusal is a bug. — A refusal is a normal answer, such as walking into the edge, and the screen may ignore it ([when it goes wrong](#when-it-goes-wrong)).
{% end %}

{% check() %}
A `History` holds the state a game started in and every command since. How does it give
back an earlier point of the game?

- [ ] It keeps a copy of the state after each command, and hands back one of those. — There's no need to keep a copy for each move: replaying rebuilds any point ([history and undo](#history-and-undo)).
- [x] It replays the commands up to that point from the first state. — The rules are deterministic, so the same commands always rebuild the same state ([history and undo](#history-and-undo)).
- [ ] It applies the opposite of each later command, from the last one back. — It doesn't undo commands one by one; it starts again from the first state and replays ([history and undo](#history-and-undo)).
{% end %}

{% check() %}
A real-time game wants a seed to sprout two seconds after it is planted. How should its
rules count that time?

- [ ] By adding up `input.dt()`, the seconds since the last frame, until it reaches two. — A rule timed by `input.dt()` changes with the frame rate, and replays stop agreeing; it is for what only looks ([time in rules](#time-in-rules)).
- [ ] By reading the clock when the seed is planted, and again in each step. — The rules have no clock: a replay could never give the same answers ([TurnRules](#turnrules)).
- [x] With a timer in the state, advanced by one in each step, set to 120 steps. — Rules have no clock, so they count steps, and a timer fires on the same step at 30 and at 60 frames a second ([time in rules](#time-in-rules)).
{% end %}
