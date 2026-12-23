---
id: "3826"
title: "Event sequences are given to the runner as a slice, as quests are: `SequenceRunner::run` and `sequence::check` drop the map keyed by id"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3826 — Event sequences are given to the runner as a slice, as quests are

## Context

Found by the retro of PRs #838–#941 (2026-12-14), split from 3824.
Checked on `main` at 18d91cffd.

Two kinds of a game's story content are given to their runners in two
shapes:

- **Quests, a slice.** `quest::check` returns `Vec<QuestDef>`
  (`crates/assets/src/quest.rs:373-378`) and `QuestLog::update` takes
  `&[QuestDef]` (`crates/core/src/quest.rs:392`). Of two quests of one
  id, the first is read (`quest.rs:385-397`).
- **Event sequences, a map keyed by id.** `sequence::check` returns
  `BTreeMap<String, EventSequence<A>>` (`crates/assets/src/sequence.rs:282-286`,
  built at `sequence.rs:302-338`), and `SequenceRunner::pending` and
  `SequenceRunner::run` take `&BTreeMap<String, EventSequence<A>>`
  (`crates/core/src/sequence.rs:344-347,387-392`; the private `step` too,
  `sequence.rs:402-414`), looking a sequence up by key.

[ADR-0216](../../docs/adr/0216-quests-are-conditions-over-story-variables.md)'s
*Alternatives considered* (lines 126-128) turned down the map for quests,
naming `SequenceRunner::run` as the shape it didn't copy: "a key and the
def's own id could disagree; a slice ordered by id inside `update` has
one id per quest". The same holds for sequences: `EventSequence` has its
own `pub id` (`crates/core/src/sequence.rs:93-98`, "what
`SequenceRunner::start` and `EventStep::Run` name"), and a game that
builds the map by hand (as the book's snippet does,
`site/snippets/src/rules.rs:546`, `BTreeMap::from([(morning.id.clone(),
morning)])`) can key a sequence under another id than its own. One shape
for both kinds is also one less thing to learn.

[ADR-0212](../../docs/adr/0212-event-sequences-run-inside-the-rules-as-cues-out-and-finish-in.md)
governs `crates/core/src/sequence.rs` and says nothing of the map, so no
decision changes and no ADR is written: an accepted ADR is never edited
(the `write-adr` skill, step 5), and the reason lives in `run`'s doc,
citing ADR-0216.

**Who changes** (`grep -rn` on this commit):
- `crates/core/src/sequence.rs` (`pending`, `run`, `step`; its module
  doc's example, `sequence.rs:25,43`, builds the map) and its tests
  (`crates/core/src/sequence/tests.rs`: the helpers `book` at :34, `run`
  at :43-50, `chain` at :318, `walk_and_wait` at :476, :503, `sequences`
  at :660);
- `crates/assets/src/sequence.rs` (`check`) and its tests
  (`crates/assets/src/sequence/tests.rs:45,155,431`), and
  `crates/assets/src/format/builtin_tests.rs:1157,1168`;
- the book's snippet `site/snippets/src/rules.rs:10,364,546`;
- `skills/shuyi-dialogue/SKILL.md:317,365` (the `run` call and `check`'s
  result); `docs/formats.md:1183-1191` ("the keys `sequence::check`
  gives", which become its sequences' ids).

**The game** (pinned at engine `670e4f93`) uses none of it: `gh search
code --repo ibasho-corp/visions-of-shuyi` for `SequenceRunner`,
`EventSequence` and `sequence::check` finds nothing (2026-12-14). No open
ticket plans a change to these signatures (`grep -rln
"EventSequence\|SequenceRunner" tickets/open`: only 3824, which leaves
this to this ticket).

**A quest whose objectives are all optional** is done in the call that
starts it: `Entry::update` (`crates/core/src/quest.rs`, about line 431)
ends it and hands out its `sequence`, and an objective not done in that call
can never be done. `quest::check` refuses an empty list of objectives
(`crates/assets/src/quest.rs:491-497`), not this one.

Amended 2026-12-22 (audit): `quest::check` also refuses a quest whose
objectives are all optional.

## Nick input

None.

## Scope

**In:**
- `SequenceRunner::run`, `SequenceRunner::pending` and the private
  `step` take `sequences: &[EventSequence<A>]`. A sequence is found by
  its own `id`: the first of that id in the slice, as `QuestLog::update`
  reads the first quest of an id. A linear search: a game has tens of
  sequences, and a call takes at most `MAX_STEPS` steps.
- `sequence::check` returns `Vec<EventSequence<A>>`, ordered by id (it
  already refuses two sources of one stem, `sequence.rs:288-300`, so ids
  are unique).
- The docs of `run`, `pending` and `check` say so, `run`'s with
  ADR-0216's reason in one line; `SequenceError::Unknown`'s doc reads
  "no sequence of that id in `sequences`" (its `Display` text stays).
  One private helper finds a sequence (`pending`, `step` and the `Run`
  arm share it); `check` keeps building its `BTreeMap` and answers
  `into_values().collect()`, which is ordered by id.
- The users listed in the Context, and the book's chapter
  (`site/content/learn/book/rules-as-commands.md`, around :351 and :412)
  if a line shows the map.
- **`quest::check` refuses a quest whose objectives are all optional.** In
  `Checker::quest`, beside the empty-list check, report at the `objectives`
  line, when the list is not empty and every objective is optional: "a quest
  needs at least one objective that isn't optional: as written it is done as
  soon as it starts". The core rule stays for quests built in code
  (`crates/core/src/quest/tests.rs:208-209` pins it for an empty list); add
  one sentence to `QuestLog::update`'s doc. Docs: the list in `check`'s doc
  (`crates/assets/src/quest.rs:355-372`), `docs/formats.md:1197-1205`, the
  book's `rules-as-commands.md` (about line 419) and
  `skills/shuyi-dialogue/SKILL.md:392-398`.

**Out (do not do):**
- Sorting or deduplicating inside `run` (one id read, the first, is
  enough; `check` gives each id once).
- `QuestLog::update`'s own sorting on each call (the retro's performance
  note): not this ticket.
- Anything of 3824 (`compare`'s address, `ron_text`'s edits).

**Estimated size:** about 350 lines (code 70, tests 200, docs 80).

## Implementation steps

1. Read `crates/core/src/sequence.rs` (`pending`, `run`, `step`) and
   `crates/assets/src/sequence.rs` (`check`).
2. Change the three signatures and the lookup; change `check`'s result to
   a `Vec` ordered by id.
3. Update the tests' helpers (`book` becomes the `Vec` itself) and every
   user in the Context's list; `quest::check`'s `sequences: &[&str]` is
   then built from `s.id` instead of the map's keys wherever an example
   builds it.
4. `docs/formats.md`, the skill and the snippet; then `grep -rn
   "EventSequence" crates site skills docs templates` for any user this
   list missed.
5. The check in `Checker::quest`, its tests and its docs.

## Acceptance criteria

- [ ] `SequenceRunner::run` and `pending` take `&[EventSequence<A>]`, and
      `sequence::check` returns `Vec<EventSequence<A>>` ordered by id.
- [ ] A test: with two sequences of one id in the slice, `run` runs the
      first, as `QuestLog::update` reads the first quest of an id.
- [ ] A test: a `Run` of an id no sequence in the slice has fails with
      `SequenceError::Unknown`, as before.
- [ ] `grep -rn "BTreeMap<String, EventSequence" crates site skills docs`
      finds nothing.
- [ ] A quest with two optional objectives fails with its file and the line
      of `objectives`; one with one required and one optional passes.
- [ ] The completion notes have a `Behaviour:` line: a quest file that
      loaded before is refused.
- [ ] The completion notes have `Breaking: shuyi-core: SequenceRunner::run,
      SequenceRunner::pending: take &[EventSequence<A>], not a map keyed by
      id` and `Breaking: shuyi-assets: sequence::check: returns
      Vec<EventSequence<A>> ordered by id`, each with its `migration`
      block (`find: ["BTreeMap<String, EventSequence"]`).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the two runner cases above; the existing runner and `check` tests,
  their helpers moved to slices; the two quest cases.
- Snapshot / integration: the book's snippet still builds and its test
  passes (`site/snippets`).

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
