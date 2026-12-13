# ADR-0216: Quests are conditions over story variables, and a log in the rules reports each change once

- **Status:** Accepted
- **Date:** 2026-12-13
- **Related tickets:** 2177 (this), 2180 (the `quest` file format and its
  checks), 2140 (the story variables a quest reads), 2141 (the event
  sequence a done quest names)
- **Governs:** `crates/core/src/quest.rs`

## Context

Most engines a story game is made in add quests on top of their story
state: Godot's quest plugins, RPG Maker's quest-log plugins over its
switches and variables, the journals of Ren'Py games over their store.
A farming game's "ship 20 turnips by Friday", a platformer's "find the
three keys", a visual novel's route goals: each is a list of objectives
whose state comes from what happened so far. The blind-spot audit of
2026-11-22 found Shuyi had none ("No story state", high, partial); 2140
gave it story variables (ADR-0184) and 2141 event sequences (ADR-0212),
whose Consequences say quests are conditions over the same variables and
may name a sequence run when one is done.

The core is pure and deterministic, with no clock and no floats; a turn
game's state changes only through commands, a tick game's only through a
step's input (ADR-0002, `AGENTS.md` rule 5). A quest's state must save,
hash and replay with the rest.

## Decision

### 1. A quest is conditions, not counters

`shuyi_core::quest` (pure, `no_std`): a `QuestDef` is an id, a title and
a summary as text keys (ADR-0020), a `starts_when` `Test`, an optional
`fails_when`, its `ObjectiveDef`s and an optional event sequence id. An
`ObjectiveDef` is an id, a text key, a `done_when` `Test`, whether it is
optional, and for a view an optional `shown_when` and an optional
`progress` (a number variable and its target, "3 of 5").

A quest counts nothing itself. "Defeat five wolves" is the game counting
a story variable (`$wolves`) and the objective reading it
(`$wolves >= 5`). Its tests read story variables only: they are
evaluated with nobody there, so a character's id reads as false, as a
sequence's do (ADR-0212 §3).

### 2. A log in the rules' state

A `QuestLog` holds each quest's `QuestState` (`Hidden`, `Active`,
`Done`, `Failed`) and the ids of its objectives done. It derives
`Serialize`, `Deserialize`, `Eq` and `Hash`, so a game keeps it beside
its `StoryState` and it saves, hashes and replays with it. It is at the
crate's root and in its prelude, beside `SequenceRunner`.

### 3. `update` works the states out, and reports each change once

`QuestLog::update(&[QuestDef], &StoryState) -> Vec<QuestEvent>` goes over
the quests in the order of their ids:

- a `Hidden` quest whose `starts_when` holds becomes `Active`
  (`Started`);
- objectives and `fails_when` are read only while the quest is active,
  from the same call on: each objective not yet done whose `done_when`
  holds is done (`ObjectiveDone`, in the objectives' order) and stays
  done;
- then, once every objective that isn't optional is done, the quest is
  `Done` (`Done`, carrying its sequence id); otherwise, if `fails_when`
  holds, it is `Failed` (`Failed`). **Done is checked first**: a quest
  both done and failing is done. Either stays so; a done quest never
  fails.

So one call may report `Started`, its `ObjectiveDone`s, then `Done`, in
that order; and an `update` called again over the same story reports
nothing. The game starts the named sequence's `SequenceRunner` itself:
the log holds no runner.

A quest new in the defs starts `Hidden`. **A log entry for a quest no
longer in the defs is kept as it is**, so a save made before a quest was
cut loads, and the quest's state comes back if it returns. Of two defs
of one id, only the first in the slice is read: two read in turn could
finish the quest on a second call over the same story, from objectives
each recorded on the first. In the same way, of two objectives of one id
in a quest only the first is read, so an optional one never marks a
required one of its id done. The `quest` file refuses both duplicates
(2180).

### 4. A view reads, and changes nothing

`ObjectiveDef::shown(&story)` (its `shown_when` holds, or it has none)
and `ObjectiveDef::progress(&story)` (the variable's value, 0 when the
story lacks it or it isn't a number, and the target) are for a quest
log screen, which the game draws. Neither changes the log.

## Consequences

- A game adds quests with no state of its own past the log: the story's
  variables are the only state the objectives read, and the log the only
  state a quest adds.
- A game sets a story variable for anything a quest counts (kills,
  items, days), in its own code or a `.dlg`'s `@set`; the quest then
  needs no code.
- Objectives once done stay done: an objective "hold three keys" done
  when the third was found stays done when one is spent. A game that
  wants an objective undone writes another quest.
- The log reports changes only when `update` is called: a turn game
  calls it where a command changed the story, a tick game once a step.
- The `quest` file (2180) builds `QuestDef`s and checks them against the
  English text, the sequences and the story's declarations; until it
  lands a game builds them in code.

## Alternatives considered

- **Quests that count events themselves** (`on_kill(wolf)`), as some
  quest plugins do. Rejected: a second state beside the story's, kept in
  step by hand, and a set of event kinds the engine would have to know.
  A variable the game sets is one place, and `.dlg` and sequences already
  set and test it.
- **States computed afresh at each call, with no log.** Rejected: a
  failed quest would come back when its condition stopped holding, an
  objective would be undone when its count fell, and nothing would say
  when a change happened, so the game couldn't react once.
- **`Failed` checked before `Done`.** Rejected: a quest finished on the
  turn its time ran out would be lost on an order of checks the player
  can't see.
- **Dropping log entries for quests no longer defined.** Rejected: a
  save from before a quest was cut, or a content reload, would forget
  progress the game might still want.
- **The quests as a map keyed by id**, as `SequenceRunner::run` takes
  its sequences. Rejected: a key and the def's own id could disagree; a
  slice ordered by id inside `update` has one id per quest.
