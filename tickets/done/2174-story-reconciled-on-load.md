---
id: "2174"
title: "A loaded story is reconciled with its declarations: a value of the wrong type reset, an undeclared one dropped, and what changed returned"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-04
---

# 2174 — A loaded story is reconciled with its declarations

## Context

Found by the retro of PRs #720–#830 (2026-12-04), reviewing #763 (ticket
2140, story variables in the save, ADR-0184).

A game keeps `story: StoryState` in its save. After loading it calls
`StoryState::complete(&decls)` (`crates/core/src/story.rs:381-387`),
which adds the default of each variable declared since the save was
written and "changes no other value". Two cases it leaves wrong:

- **A variable whose type changed.** A game ships `@var $keys false`,
  then re-declares `@var $keys 0`. A save from before keeps
  `$keys = false`. `complete` sees the name and leaves it, and every
  `$keys > 2` reads false, because ADR-0184 §1 makes a comparison over a
  value of the wrong kind false so evaluating never panics. Nothing says
  so. `shuyi check` type-checks the `.dlg` files against the
  declarations, not the saves.
- **A variable no longer declared.** It stays in every save made since,
  in `state_hash`, and in `changes_since`, for good.

Also, `complete` is opt-in: it has no caller outside its own tests (a
grep of `crates`, `examples`, `skills` and `templates` for `.complete(`),
and the only place it is taught is one sentence of
`skills/shuyi-dialogue/SKILL.md:262-264`. The skill's worked example
(`skills/shuyi-dialogue/example/talk.rs`) plays over `decls.start()`
and never loads a save, so it shows nobody the step.

The game plans to rely on this: game ticket 0781
(`tickets/open/0781-scripts-and-battles-set-story-variables-that-later-scenes-read.md`,
found by `gh search code --repo ibasho-corp/visions-of-shuyi
"StoryState"`, at engine pin `81ff016f`) migrates its old flags into
`$name` true-or-false variables and calls `story.complete(&decls)` after
loading. A later change of one flag's type would hit the first case.

## Nick input

None.

## Scope

**In:**
- `StoryState::reconcile(&mut self, decls: &StoryDecls) -> Reconciled`
  in `crates/core/src/story.rs`:
  - adds each declared variable the state lacks, at its default, as
    `complete` does;
  - resets each value whose `Value::kind` differs from its
    declaration's to the declared default;
  - drops each variable `decls` doesn't declare;
  - returns `Reconciled { added, reset, dropped }`, each a
    `Vec<VarName>` in name order, `#[non_exhaustive]` with
    `Reconciled::is_empty` (ADR-0039).
- `complete` stays as it is, and its doc points to `reconcile` for a
  save. Changing what it does would silently change a game that calls it
  today.
- The dialogue skill: the section on saves calls `reconcile` after a
  load and logs what it returns. The worked example gains a load: a
  `#[cfg(test)]` test in `skills/shuyi-dialogue/example/talk.rs` reads
  a `StoryState` from the RON text of an older save (one variable of
  another type, one no longer declared, one missing) and reconciles it
  against the example's declarations. A `Cargo(args: ["test", …])`
  step of `skills/shuyi-dialogue/example-story.ron` runs it, as
  `skills/shuyi-test/example-attach.ron:14` runs cargo, so the
  `skills` job checks it.
- ADR-0184 §1 gets one line naming `reconcile` beside `complete`.

**Out (do not do):**
- A save version or a migration framework: renaming a variable, or
  carrying a value across a type change, is the game's code with its own
  `SaveFormat::VERSION`.
- Event sequences and quests over the story (2141): they read the state
  as it is.
- Checking saves in `shuyi check`: saves are the player's, not the
  game's files.

## Implementation steps

1. Write `Reconciled` and `reconcile` in `crates/core/src/story.rs`,
   with its doc and an example (doc test).
2. Unit tests in `crates/core/src/story/tests.rs` (below).
3. Update `complete`'s doc; add `Reconciled` to the prelude where
   `StoryState` is.
4. The skill's section and worked example; raise the skill's
   `metadata.version` (now `"1.0"`) as the skill pack's rules ask.
5. ADR-0184's line; gates.

## Acceptance criteria

- [x] A state with `$keys = false` reconciled against `$keys` declared
      as a whole number with default 0 holds `$keys = 0`, and
      `Reconciled.reset` is `["$keys"]`.
- [x] A variable not declared is gone after `reconcile` and named in
      `dropped`. A missing one is added and named in `added`.
- [x] A state that already matches its declarations is unchanged, and
      `is_empty()` is true. Its `state_hash` is unchanged.
- [x] `complete` behaves exactly as before (its tests unchanged).
- [x] The dialogue skill's worked example loads an older save, reconciles
      it, and its test passes in the `skills` job.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each of the three changes alone, all three at once, and
  nothing to change; the result's names in order.
- Property: for any state and declarations, after `reconcile` every
  declared name is present with its declared kind and no other name is
  present; a second `reconcile` returns an empty `Reconciled`.
- The skill example's test.

## Completion notes

- `StoryState::reconcile(&mut self, &StoryDecls) -> Reconciled` in
  `crates/core/src/story.rs`: adds each missing declared variable at its
  default, resets each value whose `Value::kind` differs from its
  declaration's, drops each undeclared variable, and returns the names
  of each in name order. `Reconciled` is `#[non_exhaustive]`, with
  `is_empty` and a `Display` (`added $a; reset $b; dropped $c`, or
  `nothing changed`) for the game's log. It is in the core's prelude
  beside `StoryState`. `complete` is unchanged; its doc points to
  `reconcile`, and the module doc names `reconcile` for a load.
- Tests (`crates/core/src/story/tests.rs`): each of the three changes
  alone, all three at once (names in order, every other value kept),
  nothing to change (`is_empty`, `state_hash` unchanged), and a property
  test: every declared name present with its declared kind, no other,
  a value of its declared kind kept, each list sorted, and a second
  `reconcile` empty. The doc example on `reconcile` runs too.
  `complete`'s test is unchanged.
- The `shuyi-dialogue` skill (version 1.1): the saves section calls
  `reconcile` after a load and logs what it returns; `example-story.ron`
  adds `ron` as a dev-dependency of the new game, writes a test that
  reads an older save's RON text (`$visits` saved as a true-or-false, a
  cut `$lantern`, no `$festival_done`) and reconciles it with the shop's
  declarations, and runs it with `cargo test --test old_save`. Both of
  the skill's examples pass locally (`cargo xtask skill-examples
  shuyi-dialogue`).
- ADR-0201 records `reconcile`; ADR-0184's Status line says §1 is
  extended by it. The book's *Games and screens* chapter says the same
  in one sentence.

Deviations:

- ADR-0184 §1 is not edited: the ticket asked for a line there, but an
  accepted ADR changes only its Status line (the `write-adr` skill,
  step 5; CodeRabbit flagged the first version). ADR-0201 extends §1
  instead, and ADR-0184's Status line names it.

- The example's test is its own file, `example/old_save.rs`, written to
  the new game's `tests/old_save.rs`, not a `#[cfg(test)]` module in
  `example/talk.rs`: the skill's other example (`example.ron`) writes
  the same `talk.rs` over `talk.dlg`, which declares none of the shop's
  variables, and has no `ron`, so its fmt, clippy and test steps failed
  with the test there. The test names only the core's prelude
  (`cargo xtask check-imports`): `shuyi::core::story` isn't an allowed
  import for a worked example.

Follow-ups: none

No break: `reconcile` and `Reconciled` are additions, and `complete` is
unchanged. Searched the game: `gh search code --repo
ibasho-corp/visions-of-shuyi "complete(&"` finds only its copy of this
skill and its ticket 0781, which plans to call `complete` after a load.

Game: game#0781, which should call `story.reconcile(&decls)` in place of
`complete` when it moves the pin past this change.

Book: the *Games and screens* chapter's story paragraph names
`reconcile` after a load.

Skills: the `shuyi-dialogue` skill's saves section and its story example.

Nick input: none.

Coordinated: local_820f06d0-5161-48cb-9580-a051e9884e0e (3741) told of the
files; no overlap.
