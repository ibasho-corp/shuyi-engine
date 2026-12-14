---
id: "2177"
title: A game keeps quests and objectives as data over story variables
type: feature
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["2141"]
nick_input: none
completed: 2026-12-13
---

# 2177 — Quests and objectives as data over story variables

## Context

Split off 2141 at its size valve (its **Split** line named these steps;
2141's completion notes). Found by the blind-spot audit of 2026-11-22
("No story state", high, partial): most engines a story game is made in
add quests on top of their story state (Godot's Quest plugins, RPG
Maker's quest-log plugins over switches and variables): objectives whose
state comes from the story so far.

**From 2140 (done):** `shuyi_core::story::{VarName, Value, StoryDecls,
StoryState, Change, Expr, Test}`; a test is checked with
`Test::check(&decls)` (a `Vec<StoryError>`) and evaluated with
`Test::holds(&state, &|who| …)`; ADR-0184. **From 2141 (done):**
`shuyi_core::sequence` (`EventSequence`, `SequenceRunner`), ADR-0212,
whose Consequences say quests are conditions over the same variables,
not counters of their own, and may name a sequence run when one is
done. The `sequence` file format is 2178; a quest names a sequence by
its id, so this ticket needs only the ids, which the game passes.

**Who uses it.** A farming game's "ship 20 turnips by Friday", a
platformer's "find the three keys", an adventure game's fetch quest, a
visual novel's route goals. The game, Visions of Shuyi, has side quests
in its own code (game#1072, game#1074; `gh search code --repo
ibasho-corp/visions-of-shuyi quest`, engine pin `50472bbc`); this ticket
only adds, and the game need not move to it.

**Rules it keeps** (ADR-0002): pure, deterministic, no clock, no floats;
`QuestLog` lives in the state the rules own and saves, hashes
(`state_hash`) and replays with it. Quests read only story variables: a
quest's tests read a character's id as nobody there, as a sequence's do
(ADR-0212 §3).

## Nick input

None.

## Scope

**In:**
- **`shuyi_core::quest`** (`crates/core/src/quest.rs`, tests in
  `crates/core/src/quest/tests.rs`), `no_std` like the rest of the
  crate, with `pub mod quest;` in `crates/core/src/lib.rs`:
  - `QuestDef`: an id, a title and a summary as text keys (ADR-0020),
    `starts_when: Test`, an optional `fails_when: Test`, its
    `ObjectiveDef`s, and an optional sequence id run when it is done.
  - `ObjectiveDef`: an id, a text key, `done_when: Test`, `optional:
    bool`, an optional `shown_when: Test`, and an optional `progress:
    (VarName, i64)` (a variable and its target) so a view can say "3 of
    5".
  - `QuestState`: `Hidden`, `Active`, `Done`, `Failed`.
  - `QuestLog`: each quest's state and its objectives' done or not.
    `update(&mut self, defs, story) -> Vec<QuestEvent>` works the states
    out from the variables, quests in the order of their ids, and reports
    `Started`, `ObjectiveDone`, `Done` and `Failed` once each. A done or
    failed quest stays so; a `Done` quest never becomes `Failed`. An
    objective once done stays done. `Serialize`, `Deserialize`, `Eq`,
    `Hash`, so it saves beside the `StoryState`.
  - A quest is done when every objective that isn't optional is done.
    "Defeat five wolves" is the game counting a variable and the
    objective's `done_when` reading it: quests read only story
    variables. Tests are evaluated with `&|_| false` for who is there;
    `Test::characters()` lists a test's bare ids for the check.
  - How `update` decides (settled when written, 2141's cold read): a
    `Hidden` quest whose `starts_when` holds becomes `Active`; objectives
    and `fails_when` are read only while `Active`, so one call may report
    `Started`, then its `ObjectiveDone`s, then `Done`, in that order. In
    one call, `Done` is checked before `Failed`: a quest both done and
    failing is `Done`. A log entry for a quest no longer in `defs` is
    kept as it is; a quest new in `defs` starts `Hidden`.
    `QuestEvent::Done` carries the quest's sequence id, if it has one:
    the game starts that `SequenceRunner` itself.
  - `shown_when` and `progress` are for a view and change no state:
    `ObjectiveDef::shown(&story) -> bool` and
    `ObjectiveDef::progress(&story) -> Option<(i64, i64)>` (the
    variable's value and the target) read them when asked.
  - Constructors: `QuestDef::new(id, title, summary, starts_when,
    objectives)` and `ObjectiveDef::new(id, text, done_when)`, with
    `with_fails_when`, `with_sequence`, `optional()`, `with_shown_when`
    and `with_progress` for the rest (no two neighbouring `bool`s or
    numbers, ADR-0151).
  - New public types follow ADR-0039: `QuestDef`, `ObjectiveDef` and
    `QuestLog` are `#[non_exhaustive]` with constructors taking no two
    neighbouring numbers or `bool`s (ADR-0151); `QuestState` and
    `QuestEvent` are `#[non_exhaustive]` enums.
- `QuestLog::update` takes the quests as a slice (`&[QuestDef]`) and
  orders them by id itself, so a game builds them in a `vec!`; of two of
  one id only the first is read, so a repeated `update` still reports
  nothing, and likewise of two objectives of one id in a quest (settled by
  agent, when written; the rules for ids after CodeRabbit's review of
  #923).
- Docs: the crate docs; a section in the book's
  `site/content/learn/book/rules-as-commands.md` after *Scenes that
  wait*, with a snippet in `site/snippets/src/rules.rs` (a quest over the
  garden's story, its anchor `quest` after the `sequence` one); a section
  in `skills/shuyi-dialogue/SKILL.md` after *A scene inside a sequence*
  (a quest started by a variable a scene sets); a new ADR (the
  `write-adr` skill) on why quests are conditions and not counters of
  their own, and the log's rules above (events once each, `Done` before
  `Failed`, entries kept across changed defs).
- **What changes for the game:** nothing. The API grows (CI's `api`
  job lists the additions). The PR says so.

**Out (do not do):**
- story variables: 2140 (done); event sequences: 2141 (done); the
  `sequence` file: 2178;
- the quest file format (`QuestRon`, its `check`, its rows and its
  `docs/formats.md` row): 2180, split off at the size valve;
- a quest log screen or widget: the game draws it from `QuestLog`;
- quests written in a script (`shuyi-script`; 2146, parked) and visual
  scripting (1135);
- quests that count anything themselves (kills, items): the game sets a
  story variable and the objective reads it.

**Estimated size:** about 1,300 lines (code 500, tests 550, docs 250).

**Split:** past 900 lines, split off the format (`crates/assets/src/quest.rs`,
its rows and its formats row) into a new ticket blocked by this one.

## Implementation steps

1. Read ADR-0184 and ADR-0212, `crates/core/src/story.rs` and
   `crates/core/src/sequence.rs`.
2. `crates/core/src/quest.rs`: `QuestDef`, `ObjectiveDef`, `QuestState`,
   `QuestLog`, `QuestEvent`; `update` as the Scope says, with a doc
   example of a quest with two objectives.
3. `crates/assets/src/quest.rs`: `QuestRon`, `parse`, `check`, its tests
   and its rows.
4. The docs.
5. Run `cargo xtask check-layers`: `shuyi-core` gains no dependency.

## Acceptance criteria

- [x] A quest with two objectives, one optional, is `Hidden` until
      `starts_when` holds, `Active` after, and `Done` when the one that
      isn't optional is done; `update` reports `Started`,
      `ObjectiveDone` and `Done` once each, however often it is called.
- [x] A quest whose `fails_when` holds is `Failed` and stays so when
      the condition stops holding; a `Done` quest never becomes
      `Failed`.
- [x] A `QuestLog` saved to RON and read back is equal, with the same
      `state_hash`.
- [ ] ~~The quest `check` refuses a duplicate quest id, a quest with no
      objectives, an unknown text key and an unknown sequence id, each
      with the file and line.~~ (not done: moved to 2180)
- [ ] ~~The golden row `quest: quest` passes on x64 and wasm32 (CI's
      `determinism` job).~~ (not done: moved to 2180)
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: every quest state change, and that each event fires once.
- Property: for random variable values, `QuestLog::update` called twice
  in a row reports nothing the second time.
- Fuzz-style: moved to 2180 with the format.

## Completion notes

What was done:

- `shuyi_core::quest` (`crates/core/src/quest.rs`, tests in
  `crates/core/src/quest/tests.rs`): `QuestDef`, `ObjectiveDef`,
  `QuestState`, `QuestEvent` and `QuestLog`, as the Scope says, with a
  doc example of a quest with two objectives. `QuestLog` is at the
  crate's root and in its prelude, beside `SequenceRunner`. `QuestEvent`
  has a constructor per variant (`started`, `objective_done`, `done`,
  `failed`), for a game's tests to compare against.
- Tests: every state change, each event once, `Done` before `Failed`,
  objectives read only while active and kept once done, entries kept
  across changed defs, a character's id reading as nobody, `shown` and
  `progress`, the RON round trip with its `state_hash`, and a property
  test (256 cases) that a second `update` in a row reports nothing and
  no event repeats over a run.
- ADR-0216 (quests are conditions over story variables; the log's
  rules). The book's *Quests over the story*
  (`site/content/learn/book/rules-as-commands.md`, after *Scenes that
  wait*) with the snippet anchors `quest` and `quest-test` in
  `site/snippets/src/rules.rs` (the garden's harvest). The
  `shuyi-dialogue` skill's *Quests a scene starts*, after *A scene inside
  a sequence*, its worked quest in `skills/shuyi-dialogue/references/quests.md`:
  with 2178's sequence files beside it the skill passed its 500 lines. `tools/imports.ron` allows `shuyi::core::quest` in those
  three places, as it does `shuyi::core::sequence`.
- `cargo xtask check-layers`: ok, `shuyi-core` gains no dependency.

Deviations:

- **The format moved to 2180**, at the ticket's **Split:** line: the core
  and its tests were 785 counted lines before any doc, so with the docs
  the whole ticket would have passed 900 well before the format. 2180
  holds `QuestRon`, its `check`, its rows (builtin, golden, fuzz) and its
  `docs/formats.md` row; its two criteria here are unticked, moved there.
  The ticket's title already named only what shipped.
- `QuestLog::update` takes the quests as a slice and orders them by id
  itself (settled by agent while writing it; ADR-0216's *Alternatives*):
  a map keyed by id, as `SequenceRunner::run` takes, could hold a key
  that isn't its def's id.
- The skill's section is named *Quests a scene starts* and the book's
  *Quests over the story*; 2180 names both.

Follow-ups: 2180

Game: nothing to adopt, the game's side quests stay in its own code
(game#1072, game#1074), and this ticket only adds. Searched
`gh search code --repo ibasho-corp/visions-of-shuyi` for `QuestLog`,
`shuyi_core::quest` and `mod quest`: no hits, so the new prelude name
`QuestLog` meets no name of the game's under `prelude::*`.

No break: the API only grows (`shuyi_core::quest`, `QuestLog` at the
root and in the prelude).

Coordinated: told the sessions of 3785, 3772, 2178, 3774, 2419, 2643,
2171, 3370, 3773, 2107 and 3296 (`[shuyi-intent]`, from `cargo xtask
tickets peers`).

Coordinated: 2178 (PR #922 lands first; this PR merges `main` after it
in the book's chapter, the `shuyi-dialogue` skill and
`tools/imports.ron`; what it told of the format tables is in 2180's
Context)

Coordinated: 2171 (PR #901 and this PR both add names to the core's
prelude list in `crates/core/src/lib.rs`; whoever lands second merges
and keeps both, sorted)

Coordinated: 3773 (PR #919 changes `docs/formats.md`, which this PR no
longer touches since the format moved to 2180)
