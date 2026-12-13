---
id: "2177"
title: A game keeps quests and objectives as data over story variables
type: feature
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["2141"]
nick_input: none
completed:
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
- **The quest format**: asset kind `quest`, format `QuestRon` in
  `crates/assets/src/quest.rs` (tests beside it), extension `ron`, a list
  of quests per file (`(quests: [...])`), unknown fields refused, tests
  written as text in 2140's language as a `.dlg` `@if` is, a `progress`
  as `(var: "$wolves", target: 5)`, and its limit `TEXT_MAX_BYTES` as the
  cinematic's. `check(files, english, sequences,
  decls)` refuses, each with the file and line (`ron_text` gives the
  lines, as 2178 does): duplicate quest ids (across files too), a quest
  with no objectives, duplicate objective ids in a quest, text keys
  missing from the English text the game passes (`lang::English`), a
  sequence id not among the ids the game passes, and what 2140 refuses
  in a test (unknown variable, a type mismatch), a character's id in a
  test, and a `progress` variable that isn't a declared number. Its
  rows beside the other formats': `crates/assets/src/format/builtin_tests.rs`
  (id, extension, limit, the fuzzed decode), the golden row `quest:
  quest` in `crates/assets/src/format/golden_tests.rs` and
  `crates/assets/tests/golden/formats.ron`, and `crates/assets/src/fuzz.rs`'s
  `register_games` (`docs/formats.md`, *Fuzzing*).
- Docs: a row for the kind in `docs/formats.md`'s table of the formats a
  game registers; the crate docs; a section in the book's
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

- [ ] A quest with two objectives, one optional, is `Hidden` until
      `starts_when` holds, `Active` after, and `Done` when the one that
      isn't optional is done; `update` reports `Started`,
      `ObjectiveDone` and `Done` once each, however often it is called.
- [ ] A quest whose `fails_when` holds is `Failed` and stays so when
      the condition stops holding; a `Done` quest never becomes
      `Failed`.
- [ ] A `QuestLog` saved to RON and read back is equal, with the same
      `state_hash`.
- [ ] The quest `check` refuses a duplicate quest id, a quest with no
      objectives, an unknown text key and an unknown sequence id, each
      with the file and line.
- [ ] The golden row `quest: quest` passes on x64 and wasm32 (CI's
      `determinism` job).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: every quest state change, and that each event fires once.
- Property: for random variable values, `QuestLog::update` called twice
  in a row reports nothing the second time.
- Fuzz-style: `QuestRon` joins the fuzzed decodes in
  `crates/assets/src/format/builtin_tests.rs` and never panics.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
