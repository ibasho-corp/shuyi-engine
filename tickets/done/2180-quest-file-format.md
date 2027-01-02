---
id: "2180"
title: A game writes its quests in files, checked at load
type: feature
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: done
blocked_by: ["2177", "2178"]
nick_input: none
completed: 2026-12-13
---

# 2180 — A game writes its quests in files, checked at load

## Context

Split off 2177 at its size valve (2177's **Split:** line and its
completion notes): 2177 built the quests in the core, and this ticket
is their file format.

**From 2177 (done):** `shuyi_core::quest` holds `QuestDef` (`id`,
`title` and `summary` text keys, `starts_when: Test`, `fails_when:
Option<Test>`, `objectives`, `sequence: Option<String>`; built with
`QuestDef::new(id, title, summary, starts_when, objectives)`,
`with_fails_when` and `with_sequence`), `ObjectiveDef` (`id`, `text`,
`done_when: Test`, `optional: bool`, `shown_when: Option<Test>`,
`progress: Option<(VarName, i64)>`; built with `ObjectiveDef::new(id,
text, done_when)`, `optional()`, `with_shown_when` and `with_progress`),
`QuestState`, `QuestEvent` and `QuestLog`, whose `update(&[QuestDef],
&StoryState)` takes the quests as a slice. ADR-0216 records them, and
says the files refuse what this ticket's `check` refuses. Until it lands
a game builds its quests in code (the book's *Quests over the story*,
`site/snippets/src/rules.rs`'s `quest` anchor).

2140's story language is `shuyi_core::story`: `Test::parse`,
`Test::check(&decls)` (a `Vec<StoryError>`), `Test::characters()`,
`StoryDecls::kind` (ADR-0184).

The format follows the cinematic's (`crates/assets/src/cinematic.rs`:
`CinematicRon<S, P>` the format, `CinematicFile` the file as written,
`parse`, then `check` with what the game gives). Its lines come from
`shuyi_assets::ron_text` (`parse` gives a `Node` tree with byte spans;
`Node::field`, `Node::items`, `Item::key`, `Item::value`), as
`ContentError::at` takes them.

**From 2178 (done):** the `sequence` file (`shuyi_assets::sequence`,
`SequenceRon<A>`) has the same rows, and this ticket's go after them:
the golden rows of the story formats are in `check_story_rows` of
`crates/assets/src/format/golden_tests.rs`, where the quest row goes,
and `kind::<SequenceFile<Act>>` follows the cinematic's in
`missing_rows`; `crates/assets/src/fuzz/tests.rs`'s `GAMES` lists each
format `register_games` registers, so it needs `("quest", "quest")`;
`tools/imports.ron` has a `shuyi::assets::sequence` entry, and a
`shuyi::assets::quest` one goes beside it. A quest names a sequence by
its id, the file's stem: `sequence::check` gives a `BTreeMap<String,
EventSequence<A>>` keyed by it, whose keys are the ids this `check`
takes.

## Nick input

None.

## Scope

**In:**
- **The quest format**: asset kind `quest`, format `QuestRon` in
  `crates/assets/src/quest.rs` (tests in `crates/assets/src/quest/tests.rs`),
  `pub mod quest;` in `crates/assets/src/lib.rs`, extension `ron`, a
  list of quests per file (`(quests: [...])`), unknown fields refused,
  optional fields written as their value (`fails_when: "$day > 5"`, not
  `Some(…)`), tests written as text in 2140's language as a `.dlg` `@if`
  is, a `progress` as `(var: "$wolves", target: 5)`, and its limit
  `TEXT_MAX_BYTES` as the cinematic's. Its decode keeps the line of each
  field it read, for `check`.
- `check(files, english, sequences, decls)`, `files` the decoded files
  with the paths they are shown at, builds the `Vec<QuestDef>` in id
  order, or refuses, each with the file and line: duplicate quest ids
  (across files too, naming the first's file and line), a quest with no
  objectives, duplicate objective ids in a quest, text keys missing from
  the English text the game passes (`lang::English`), a sequence id not
  among the ids the game passes, a test that doesn't parse, what 2140
  refuses in a test (unknown variable, a type mismatch), a character's
  id in a test (a quest's tests read story variables only, ADR-0216),
  and a `progress` variable that isn't a declared number.
- Its rows beside the other formats':
  `crates/assets/src/format/builtin_tests.rs` (id, extension, limit, the
  UTF-8 refusal, the fuzzed decode), the golden row `quest: quest` in
  `crates/assets/src/format/golden_tests.rs` and
  `crates/assets/tests/golden/formats.ron`, and
  `crates/assets/src/fuzz.rs`'s `register_games` with its line in
  `crates/assets/src/fuzz/tests.rs`'s `GAMES` (`docs/formats.md`,
  *Fuzzing*).
- Docs: a row for the kind in `docs/formats.md`'s table of the formats a
  game registers, and a line under its *Checks after loading*; the
  crate docs; the book's *Quests over the story* and the
  `shuyi-dialogue` skill's *Quests a scene starts* name the file beside
  the code.

**Out (do not do):**
- the core's quest types and `QuestLog`: 2177 (done);
- the `sequence` file: 2178;
- a quest log screen or widget: the game draws it from `QuestLog`.

**Estimated size:** about 650 lines (code 280, tests 270, docs 100).

## Implementation steps

1. Read ADR-0216, `crates/core/src/quest.rs`,
   `crates/assets/src/cinematic.rs` and `crates/assets/src/ron_text.rs`.
2. `crates/assets/src/quest.rs`: `QuestFile` (as written), `QuestRon`,
   `parse`, `check`; its tests.
3. Its rows in `builtin_tests.rs`, `golden_tests.rs`, `formats.ron` and
   `fuzz.rs`.
4. The docs.

## Acceptance criteria

- [x] The quest `check` refuses a duplicate quest id (across files too),
      a quest with no objectives, a duplicate objective id, an unknown
      text key, an unknown sequence id, an unknown variable, a character's
      id in a test and a `progress` variable that isn't a number, each
      with the file and line.
- [x] A checked file's quests run in `QuestLog::update` as the same
      quests built in code do.
- [x] The golden row `quest: quest` passes on x64 and wasm32 (CI's
      `determinism` job).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each refusal, with its line; a file of two quests read and
  checked; quests across two files.
- Fuzz-style: `QuestRon` joins the fuzzed decodes in
  `crates/assets/src/format/builtin_tests.rs` and never panics.

## Completion notes

- `shuyi_assets::quest`: `QuestRon` (a unit format, id and kind `quest`,
  `.ron`, `TEXT_MAX_BYTES`), `QuestFile` (a list `(quests: [...])` as
  written, read with RON's `implicit_some`, each quest's and objective's
  field lines kept beside it), `QuestEntry`, `ObjectiveEntry` and
  `ProgressEntry` (the quests as written, with `new` and `with_`
  builders), `parse`, and `check(files, english, sequences, decls)`,
  which builds the `Vec<QuestDef>` in id order or reports every problem
  the ticket lists, each at its file and field's line.
- Tests: each refusal with its line, a file of two quests checked into
  the quests built in code, the two run side by side through
  `QuestLog::update` to the same events and log, quests across two files,
  quests built in code (no line), and the unknown field.
- Rows: `builtin_tests.rs` (id, extensions, limit, UTF-8, the read and
  the check, the fuzzed decode), the golden row `quest: quest`, the
  fuzz registry and its `GAMES` line, `tools/imports.ron`, and
  `QuestRon` in `tools/exhaustive.ron` as `plain` (a unit struct).
- Docs: `docs/formats.md` (a row, the parser, the check), the crate's
  docs, the book's *Quests over the story* and the `shuyi-dialogue`
  skill's *Quests a scene starts*.

Deviations:

- `check` takes `files: &[(&str, &QuestFile)]` (the path as shown, the
  file) and `sequences: &[&str]`, as `sequence::check` takes its scene
  ids: a game passes its sequence map's keys.
- About 1,190 counted lines against the 650 estimated: the code's
  builders and the line keeping took more than planned, and the tests
  each refusal with its message.
- The golden row was checked on x64 here; wasm32 is CI's `determinism`
  job.

Follow-ups: none
Book: the chapter *Quests over the story* shows the file and its check.
Skills: the `shuyi-dialogue` skill's *Quests a scene starts* names the file and its fields.
No break: every item is new.
Behaviour: shuyi-assets: a problem of an event sequence quotes a `Set`'s variable and value or an `If`'s test of more than 80 bytes cut to its first 80 and `...`, as the quest check does with every test, id and variable name it quotes (CodeRabbit on #940: one quote a problem of a long test kept the problems' size unbounded).

Searched the game for `QuestDef` (`gh search code --repo
ibasho-corp/visions-of-shuyi`): no hit, nothing for it to adopt.
Coordinated: 2179 (#934 and this PR both edit docs/formats.md in different sections; whoever lands second merges main and keeps both).
Coordinated: 2273 (#939 and this PR both edit docs/formats.md in different sections; whoever lands second merges main and keeps both).
Coordinated: no other overlap answered; told 3952, 3953, 3372, 2421, 3785,
2273, 3819, 2179, 3790, 3781 and 3787 of the files.
