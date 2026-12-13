---
id: "2180"
title: A game writes its quests in files, checked at load
type: feature
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["2177", "2178"]
nick_input: none
completed:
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

2178 (the `sequence` file, PR #922) adds the same rows for its own
format, and this ticket waits for it: a quest's `sequence` is checked
against its sequence ids, and its rows go after 2178's. Where they are
(2178's session, 2026-12-13, on its branch): the golden rows of the
story formats are in `check_story_rows` of `golden_tests.rs`, where the
quest row goes, and `kind::<SequenceFile<Act>>` follows the cinematic's
in `missing_rows`; `crates/assets/src/fuzz/tests.rs`'s `GAMES` lists each
format `register_games` registers, so it needs `("quest", "quest")`;
`tools/imports.ron` has a `shuyi::assets::sequence` entry, and a
`shuyi::assets::quest` one goes beside it. A quest names a sequence by
its file stem: `sequence::check` gives a `BTreeMap<String,
EventSequence<A>>` keyed by it, whose keys are the ids `check` takes.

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

- [ ] The quest `check` refuses a duplicate quest id (across files too),
      a quest with no objectives, a duplicate objective id, an unknown
      text key, an unknown sequence id, an unknown variable, a character's
      id in a test and a `progress` variable that isn't a number, each
      with the file and line.
- [ ] A checked file's quests run in `QuestLog::update` as the same
      quests built in code do.
- [ ] The golden row `quest: quest` passes on x64 and wasm32 (CI's
      `determinism` job).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each refusal, with its line; a file of two quests read and
  checked; quests across two files.
- Fuzz-style: `QuestRon` joins the fuzzed decodes in
  `crates/assets/src/format/builtin_tests.rs` and never panics.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
