---
id: "2141"
title: A game runs scripted event sequences over story variables
type: feature
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["2140"]
nick_input: none
completed: 2026-12-12
---

# 2141 — Scripted event sequences over story variables

## Context

Found by the blind-spot audit of 2026-11-22 ("No story state", high,
partial). Every engine a story game is made in has a way to write "the
guard walks to the door, says his line, waits a second, and the gate is
open from now on" as data: RPG Maker's event commands, GameMaker's
Sequences with Moments, Godot's `AnimationPlayer` method tracks and the
Dialogic and Quest plugins, Unity's Timeline signals, Ren'Py's script.
Most of them add quests on top: objectives whose state comes from the
story so far.

What Shuyi has today (checked 2026-11-23):

- `crates/assets/src/dialogue.rs`: `Step` has `Caption`, `Place`,
  `Clear`, `Say`, `Narrate`, `Choice`, `Music`, `Directive(D)` and
  `If`. `If` tests only whether a character is present (`@if
  <character>`). `crates/ui/src/dialogue/player.rs` (`DialoguePlayer`)
  plays one scene; what a game's directives set is its
  `DialogueHooks::Stage`, which lives only while the scene plays.
- `crates/assets/src/cinematic.rs`: a cinematic is timed shots over a
  length in milliseconds, drawn from the time alone, and `S` and `P`
  are the game's. Nothing waits on an actor arriving or a reply being
  read: a cinematic is a timeline, not a sequence of steps.
- `crates/core/src/timer.rs`: `Countdown` and `Every`, counted in steps
  or turns, kept in the rules' state so they save and replay.
- No module of `shuyi_core` (`crates/core/src/lib.rs`: `bots`,
  `character`, `ease`, `grid`, `hash`, `history`, `made`, `path`,
  `rng`, `save`, `text`, `threat`, `tick`, `timer`, `turn`) has story
  variables, a step runner or quests. A search of `tickets/open` and
  `tickets/done` for quests, cutscenes, scripted sequences and story
  flags finds no ticket that plans them; the parked genre tickets name
  "a story flag" only as something a game sets itself (2751).

This ticket builds on 2140, which adds the story variables in
`shuyi_core::story`: `StoryState` (typed values a game keeps in its
save), `Test` (a condition over them, parsed and type-checked against
`StoryDecls`, evaluated with `Test::holds`) and `Change` (one variable
set, applied with `StoryState::apply`), and the `.dlg` lines `@set` and
`@if <test>` that write and read them. 2140's Out line leaves this
ticket the event sequences, quests and objectives over those variables.
This ticket builds the two things the audit put after it:

1. **An event sequence**: a list of steps a game's rules run one at a
   time, where a step may wait (for steps or turns, for the game to say
   an actor has arrived, for a dialogue scene to end) and may set or
   test a story variable.
2. **Quests as data**: objectives whose state is a condition over the
   story variables, and a log that says when each starts, finishes or
   fails, once.

**Who uses it.** Any game with a story outside its battles or levels: a
farming game's festival morning (the mayor walks to the square, speaks,
the stalls open), a platformer's sign post that opens a door the first
time it is read, an adventure game's fetch quest, a visual novel's
route flags, a tactics game's town between battles. The game, Visions
of Shuyi, has side quests in its own code (game#1072, game#1074;
`gh search code --repo ibasho-corp/visions-of-shuyi quest`, engine pin
`50472bbc`); this ticket only adds, and the game need not move to it.

**Rules it keeps** (ADR-0002): the runner is pure and deterministic, has
no clock and no floats, and lives in the state the rules own, so it
saves, hashes (`state_hash`) and replays with it. It moves only when
the rules advance it, from a command (turn games) or a step (tick
games). It never moves an actor or shows a line itself: it hands the
game a cue, as `DialogueHooks::direct` hands a directive.

**Names.** `Sequence` is taken twice in the plans: 2135's
`ease::Sequence` (tweens one after another) and the parked MIDI
module's `shuyi_midi::sequence::Sequence` (2205). So this ticket's
types are `EventSequence`, `EventStep` and `SequenceRunner`, in
`shuyi_core::sequence`, and none is called `Sequence` alone. 2135 and
2205 are named only for the clash: neither is needed first, and this
ticket leaves them nothing.

`Condition` below stands for 2140's `Test`, and a `Set` step writes a
2140 `Change` into the `StoryState`. **From 2140 (done):** the names are
those: `shuyi_core::story::{VarName, Value, StoryDecls, StoryState,
Change, Expr, Test}`; a test is checked with `Test::check(&decls)` (a
`Vec<StoryError>`) and evaluated with `Test::holds(&state, &|who| …)`;
`Expr::eval` gives a `@set`'s value; ADR-0184 records them.

## Nick input

None.

## Scope

**In:**
- **`shuyi_core::sequence`** (`crates/core/src/sequence.rs`, tests in
  `crates/core/src/sequence/tests.rs`), `no_std` like the rest of the
  crate:
  - `EventSequence<A>`: an id and its `EventStep<A>`s. `A` is the
    game's own step (move an actor, play a sound, shake the screen).
  - `EventStep<A>`: `Do(A)` (the game does it and the sequence goes
    on), `Await(A)` (the game does it and the sequence waits until the
    game says it is done), `Dialogue(scene id)` (waits until the game
    says the scene ended), `Wait(n)` (whole steps or turns, never 0),
    `Set { var, value }` (writes a story variable through 2140),
    `If { when: Condition, then, otherwise }`, and `Run(id)` (another
    sequence, then back).
  - `SequenceRunner`: where a running sequence is (a stack of sequence
    id and step path, at most `MAX_DEPTH` deep), plus what it waits on.
    `Serialize`, `Deserialize`, `Clone`, `Eq`, `Hash`, `Debug`, so a
    save made mid-sequence resumes at the same step.
  - `SequenceRunner::run(&mut self, sequences, story, out)`: runs steps
    until one waits or the sequence ends, pushing a `Cue<A>` for each
    `Do`, `Await` and `Dialogue` into `out`; `advance(n)` counts down a
    `Wait`; `finish()` ends an `Await` or `Dialogue`; `is_done()`.
    `finish()` while nothing waits is an error value, not a panic.
  - A game runs several sequences at once with several runners. There
    is no parallel step.
  - A sequence's tests read story variables only: `check` refuses a
    bare character id in one, and the runner reads one as nobody there
    (settled by agent: `run` has no `present`, as the signature above
    says, and quests read only variables too).
- New public types follow ADR-0039: `EventSequence` and
  `SequenceRunner` are `#[non_exhaustive]` with constructors;
  `EventStep`, `Cue`, `Waiting` and `SequenceError` are
  `#[non_exhaustive]` enums.
- An ADR (the `write-adr` skill): how a sequence advances inside the
  rules (a cue out, `finish` back in through a command or a step), and
  the names.
- Docs: the crate docs, a section in the book's
  `site/content/learn/book/rules-as-commands.md` (with its snippet in
  `site/snippets/src/rules.rs`), and a section in
  `skills/shuyi-dialogue/SKILL.md` (a sequence that runs a scene and
  sets a variable after it).
- **What changes for the game:** nothing. The API grows (CI's `api`
  job lists the additions). The PR says so.

**Out (do not do):**
- the `sequence` file format (`SequenceRon`, its `check` of unknown
  `Run` ids, cycles, depth, `Wait(0)`, unknown scenes and variables, and
  its golden row): 2178, split off at the size valve;
- quests and objectives (`shuyi_core::quest`, the `quest` format and
  their docs): 2177, split off at the size valve;
- story variables, `@set` and `@if <expr>` in `.dlg`: 2140;
- the Yarn and Ink import (2202);
- cinematic files and `cinematic::Timeline` stay as they are. Keyframed
  tracks and cues on a timeline are 2364 (parked). A game whose
  cinematic `actions` should be a sequence can make its `P` a sequence
  id itself;
- a quest log screen or widget, and any view of a sequence on screen:
  the game draws them from `QuestLog` and its own cues;
- starting a sequence when a player steps on a tile or touches an
  area: the game's rules do that, from its own map;
- sequences or quests written in a script (`shuyi-script`; 2146,
  parked) and visual scripting (1135);
- hot reload of a running sequence: a reloaded file applies to runners
  started after it;
- a parallel step, a jump or a label, and loops other than `Run`ning
  oneself (refused as a cycle).

**Estimated size:** about 1,700 lines (code 750, tests 700, docs 250).

**Split:** past 900 lines, split off steps 6–8 (quests: `shuyi_core::quest`,
the quest format and their docs) into a new ticket blocked by this one.
Done: quests are 2177, and step 4 (the format) is 2178 too.

## Implementation steps

1. Read 2140's completion notes: the names of the variables, the value
   type and the condition, how a condition is checked at load and how
   the variables sit in a save. Use them as they are.
2. `crates/core/src/sequence.rs`: `EventSequence<A>`, `EventStep<A>`,
   `Cue<A>`, `SequenceRunner` and `MAX_DEPTH` (16), with a doc example
   of a tick game that runs a sequence of a `Do`, a `Wait(30)` and a
   `Set`. Add `pub mod sequence;` to `crates/core/src/lib.rs`.
3. The runner: `start(id)`, `run`, `advance`, `finish`, `is_done`. A
   step path, not a pointer, so the runner serializes. `run` on a
   finished runner pushes nothing. `run` never loops more steps than
   the sequence holds before it waits or ends (no step can repeat
   without a `Wait`, `Await` or `Dialogue` between, as cycles are
   refused at load).
4. `crates/assets/src/sequence.rs`: `SequenceRon<A>` (`Format`,
   `AssetKind` with `NAME = "sequence"`), `parse`, and `check(file,
   scenes, story_decl)`, with `pub mod sequence;` in
   `crates/assets/src/lib.rs`. Add it beside `CinematicRon` in
   `crates/assets/src/format/builtin_tests.rs` (its id, extensions and
   limit, and the fuzzed decode) and its golden row in
   `crates/assets/src/format/golden_tests.rs` and
   `crates/assets/tests/golden/formats.ron`.
5. The ADR, then the docs for sequences (formats table, crate docs, the
   book section, the skill section).
6. `crates/core/src/quest.rs`: `QuestDef`, `ObjectiveDef`, `QuestState`,
   `QuestLog`, `QuestEvent`; `update` as the Scope says.
7. `crates/assets/src/quest.rs`: `QuestRon`, `parse`, `check`, its
   tests beside `SequenceRon`'s and its golden row.
8. The docs for quests: its formats row, the book and skill sections
   extended.
9. Run `cargo xtask check-layers`: `shuyi-core` gains no dependency.

## Acceptance criteria

- [x] A sequence of `Do(a)`, `Wait(3)`, `Set { var, value }` and
      `Do(b)` gives cue `a` on the first `run`, nothing after
      `advance(2)`, and cue `b` with the variable set after one more
      `advance(1)`.
- [x] `Await(a)` and `Dialogue(id)` each stop the runner until
      `finish()`; `finish()` with nothing waiting returns an error and
      changes nothing.
- [x] `If` takes `then` when 2140's condition holds and `otherwise`
      when it doesn't, read at the moment the runner reaches it.
- [x] `Run(id)` plays the other sequence and comes back to the next
      step. Nesting of exactly `MAX_DEPTH` runs; one deeper is refused
      by the runner (`SequenceError::TooDeep`).
- [ ] ~~Nesting of exactly `MAX_DEPTH` loads; one deeper is refused at
      load.~~ (not done: moved to 2178)
- [x] A runner saved to RON mid-`Wait` and mid-`Await`, read back and
      run on, gives the same cues and the same `state_hash` as one that
      was never saved.
- [ ] ~~`check` refuses each of: an unknown `Run` id, `a` running `b`
      running `a`, `Wait(0)`, an unknown scene, an unknown variable,
      and an unknown field, each with the file and line.~~ (not done:
      moved to 2178)
- [ ] ~~A quest with two objectives, one optional, is `Hidden` until
      `starts_when` holds, `Active` after, and `Done` when the one that
      isn't optional is done; `update` reports `Started`,
      `ObjectiveDone` and `Done` once each, however often it is called.~~
      (not done: moved to 2177)
- [ ] ~~A quest whose `fails_when` holds is `Failed` and stays so when
      the condition stops holding; a `Done` quest never becomes
      `Failed`.~~ (not done: moved to 2177)
- [ ] ~~The quest `check` refuses a duplicate quest id, a quest with no
      objectives, an unknown text key and an unknown sequence id.~~ (not
      done: moved to 2177)
- [ ] ~~Golden rows `sequence: sequence` and `quest: quest` pass on x64
      and wasm32 (CI's `determinism` job).~~ (not done: moved to 2178
      and 2177)
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: every `EventStep` through the runner; `finish` and `advance`
  when nothing waits; `MAX_DEPTH` and one more; each `check` refusal;
  every quest state change and that each event fires once.
- Property: for random sequences of `Do`, `Wait` and `Set` over a
  fixed variable set, saving and loading the runner at any point gives
  the same cues and final variables as running straight through; for
  random variable values, `QuestLog::update` called twice in a row
  reports nothing the second time.
- Fuzz-style: `SequenceRon` and `QuestRon` join the fuzzed decodes in
  `crates/assets/src/format/builtin_tests.rs` and never panic.
- Snapshot / integration: a toy tick game (`crates/core/src/toy.rs`'s
  pattern) that runs a sequence from a step, finishes an `Await` from a
  later step, and replays to the same `state_hash`.

## Completion notes

**What was done.**

- `shuyi_core::sequence` (`crates/core/src/sequence.rs`, tests in
  `sequence/tests.rs`): `EventSequence<A>`, `EventStep<A>` (with
  `EventStep::set` and `EventStep::when`), `Cue<A>`, `Waiting`,
  `SequenceError`, `SequenceRunner` (`start`, `run`, `advance`,
  `finish`, `is_done`, `waiting`, `sequences`) and `MAX_DEPTH` (16).
  `SequenceRunner` is at the crate's root and in its prelude. The runner
  keeps a step path (a stack of frames: the sequence's id, the `If`s it
  is inside, the next step's index), derives `Serialize`, `Deserialize`,
  `Eq`, `Hash` and, under `schema`, `JsonSchema`.
- ADR-0212: cues out, `advance` and `finish` back in; tests that read
  variables only; a loop bounded by `MAX_DEPTH`; the names.
- Docs: the crate docs and the module's doc example (a tick game's `Do`,
  `Wait(30)` and `Set`); the book's *Scenes that wait* in chapter 5
  (`rules-as-commands.md`) with the `sequence` and `sequence-test`
  snippets (`site/snippets/src/rules.rs`, a turn game's morning); the
  `shuyi-dialogue` skill's *A scene inside a sequence*;
  `tools/imports.ron` allows `shuyi::core::sequence` in those three
  places and `shuyi::core::story` in the snippet.
- 2143 and 3526 name 2178 and 2177 beside 2141.

**Deviations.**

- **Split at the size valve.** The core alone measured 1,070 counted
  lines, and the whole ticket would have run near 2,000. Quests (steps
  6–8) are 2177, as the **Split** line said, and the `sequence` file
  format (step 4, and the `formats.md` row of step 5) is 2178: it lands
  apart, so it was split rather than argued with a `Size:` line. The
  title drops quests, and the criteria for the format and quests are
  unticked and moved. Both new tickets were cold-read by a fresh reader
  (2178: 15 questions, 2177: 17; all fact or technical, all settled in
  the tickets' text, none open, no product question).
- A sequence's tests read story variables only: `run` takes no
  `present`, and a character's id in a test reads as nobody there
  (ADR-0212 §3); 2178's `check` refuses one. Folded into the Scope
  before the code.
- `Set`'s value is a 2140 `Expr`, read when reached (`$wolves + 1`), not
  a fixed `Value`; an expression with no value sets nothing.
- `run` returns `Result<(), SequenceError>` (an unknown sequence, a
  `Run` past `MAX_DEPTH`, or a place lost since a save), and stays at
  the step that failed; the sequences are a `BTreeMap<String,
  EventSequence<A>>`. A `Wait(0)` built in code doesn't wait (the file
  refuses one, 2178).
- `advance` while nothing waits on a `Wait` does nothing (a tick game
  may call it every step), and steps past a wait's end are not kept.
- `MAX_DEPTH` bounds both the sequences a runner holds at once and,
  at load (2178), `If`s nested in a sequence.
- **`MAX_STEPS` (4096) a call** (from the review): step 3's "never more
  steps than the sequence holds" doesn't hold for `Run`s side by side
  that fan out (4^15 cues from 61 steps, never past `MAX_DEPTH`). One
  `run` takes at most `MAX_STEPS` steps, and the next goes on. A place
  saved past a shortened list's end is `Lost`, not the list's end.
- `SequenceRunner::pending` (from the review): a save holds the runner,
  not the game's work on a cue, so after a load mid-`Await` or
  mid-`Dialogue` the game asks for the cue waited on and starts it again.

Size: 1,606 counted lines, the format and quests already split off (2178, 2177); the lines past 1,500 are the review's fixes to this PR's own runner (the `MAX_STEPS` bound, a place lost past a list's end, `pending` for a load mid-wait) and their tests, which can't land apart from the code they fix

Follow-ups: 2177, 2178

Coordinated: told the ten sessions `cargo xtask tickets peers` listed
(2117, 3369, 2171, 3417, 2415, 2401, 2334, 3475, 2622, 2107) which files
this ticket writes; each send was queued.

Coordinated: 2171 and 2117 (both add re-exports to `crates/core/src/lib.rs`
and its prelude list, as this ticket does; whoever lands second merges
`main` and keeps every name, sorted)

No break: the API only grows (`shuyi_core::sequence`, `SequenceRunner`
at the root and in the prelude). The game's code names neither
(`gh search code --repo ibasho-corp/visions-of-shuyi SequenceRunner`
and `"core::sequence"`: no hits), so a glob import of the prelude
clashes with nothing.

Book: chapter 5's *Scenes that wait* (`rules-as-commands.md`), with its
snippets in `site/snippets/src/rules.rs`

Skills: the `shuyi-dialogue` skill's *A scene inside a sequence*; no
schema, template, format or problem code changed

Game: nothing to adopt, the side quests of game#1072 and game#1074 stay
in the game's code, which need not move to sequences; 2177 builds quests

Nick input: none.
