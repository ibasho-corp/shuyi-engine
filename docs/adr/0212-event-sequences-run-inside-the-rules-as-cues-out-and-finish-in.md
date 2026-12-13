# ADR-0212: Event sequences run inside the rules: cues out, `finish` and `advance` back in

- **Status:** Accepted
- **Date:** 2026-12-12
- **Related tickets:** 2141 (this), 2178 (the `sequence` file format and
  its checks), 2177 (quests over story variables), 2140 (the story
  variables a sequence sets and tests)
- **Governs:** `crates/core/src/sequence.rs`

## Context

Every engine a story game is made in has a way to write "the guard walks
to the door, says his line, waits a second, and the gate is open from now
on" as data: RPG Maker's event commands, GameMaker's Sequences with
Moments, Godot's `AnimationPlayer` method tracks, Unity's Timeline
signals, Ren'Py's script. Shuyi had a cinematic (timed shots drawn from
the time alone) and a dialogue scene (`DialoguePlayer`, which lives while
the scene plays), and nothing that waits on an actor arriving or a scene
ending, or that writes a story variable (ADR-0184) and reads it later.

The core is pure and deterministic, with no clock and no floats; a turn
game's state changes only through commands, a tick game's only through a
step's input (ADR-0002, `AGENTS.md` rule 5). A save made mid-sequence
must resume at the same step, and a replay must reach the same
`state_hash`.

The name `Sequence` is taken twice in the plans: 2135's `ease::Sequence`
(tweens one after another) and the parked MIDI module's
`shuyi_midi::sequence::Sequence` (2205).

## Decision

### 1. A runner in the state the rules own

`shuyi_core::sequence` (pure, `no_std`): an `EventSequence<A>` is an id
and its `EventStep<A>`s, where `A` is the game's own step. A
`SequenceRunner` is where a running sequence is and what it waits on. It
derives `Serialize`, `Deserialize`, `Eq` and `Hash`, so a game keeps it in
its state beside its `StoryState`, and it saves, hashes and replays with
it.

Its place is a **step path, not a pointer**: a stack of frames (the
sequence's id, the `If`s it is inside as each one's index and branch,
and the next step's index). A path serializes; it reads the same
sequences again after a load. A place that no longer leads to a step
(the sequence changed since the save) is an error, `Lost`, never a
panic.

### 2. Cues out, `advance` and `finish` back in

The runner never moves an actor or shows a line. It moves only when the
rules move it:

- `run(sequences, story, out)` runs steps until one waits or the
  sequence ends. It sets `story`'s variables as `Set` steps say, and
  pushes a `Cue<A>` for each `Do`, `Await` and `Dialogue`: what the game
  does, as `DialogueHooks::direct` hands a directive.
- `advance(n)` counts `n` steps or turns off a `Wait`. A tick game calls
  it once a step, a turn game where its turn ends; it does nothing while
  no `Wait` waits, so a game may call it always. Steps past a wait's end
  are not kept for the next.
- `finish()` ends an `Await` or a `Dialogue`, when the game says its
  actor arrived or its scene ended: from a command in a turn game, from a
  step in a tick game. With nothing to finish it is an error value
  (`NothingToFinish`), and the runner is unchanged.

So the game's own code stays where it is (its actors, its dialogue
player, its sounds), and the runner is a few hundred bytes of plain
state. Several sequences at once are several runners; there is no
parallel step.

### 3. Tests and sets read story variables only

`If` reads a 2140 `Test` and `Set` writes an `Expr`'s value, both read
when the runner reaches them. `run` takes no `present` function: a
character's id in a sequence's test reads as nobody there. A game that
branches on who is there sets a variable for it.

### 4. Bounded, without recursion

`run` is a loop, not a recursion, so a long sequence costs no stack. The
stack holds at most `MAX_DEPTH` (16) sequences, past which `run` returns
`TooDeep` and stays at the `Run`, so a sequence that runs itself stops.
The depth alone doesn't bound the work: `Run`s side by side, each level
running the next several times, hold far more steps than they are
written in (four `Run`s a level over 15 levels is 4^15 cues from 61
steps). So one call takes at most `MAX_STEPS` (4096) steps; a sequence
still going after them goes on at the next call, as if a step had
waited. The files that hold sequences refuse a cycle of `Run`s and
nesting past `MAX_DEPTH` at load (2178).

A place saved past the end of a list (the sequence lost steps since) is
`Lost`, not the list's end: the runner stays there, and never reads a
shortened sequence as done.

### 5. The names

`EventSequence`, `EventStep`, `SequenceRunner` and `Cue` in
`shuyi_core::sequence`; none is called `Sequence` alone. `SequenceRunner`
is at the crate's root and in its prelude, beside `StoryState`.

## Consequences

- A game adds a sequence with no code of its own past its `A`, its cue
  handler and the two calls that move the runner.
- Quests (2177) are conditions over the same story variables, not
  counters of their own, and can name a sequence run when one is done.
- The file format (2178) builds `EventSequence`s and checks them against
  the game's scenes and story declarations; until it lands a game builds
  them in code.
- A save holds the runner, not the game's work on a cue: loaded while an
  `Await` or a `Dialogue` waits, the game starts that work again from
  `SequenceRunner::pending`, the cue waited on, before it calls `finish`.
- A runner saved before a game changed a sequence it was inside may come
  back `Lost`: the game restarts it, or keeps a sequence's steps stable
  across a release (a reloaded file applies to runners started after it).

## Alternatives considered

- **A timeline, as a cinematic is.** Rejected: a timeline is drawn from
  the time alone, and nothing on it waits on an actor arriving or a reply
  being read. Cinematics stay as they are.
- **A runner that holds a pointer or an iterator into the steps.**
  Rejected: it can't be saved or hashed.
- **Callbacks the runner calls (`fn walk(&mut self)`).** Rejected: the
  game's actors and screens are not the rules' state, and a callback can't
  be replayed; a cue is plain data a test reads.
- **Recursion in `run`.** Rejected: a sequence of a thousand `Do`s would
  be a thousand frames deep, on wasm32 too.
