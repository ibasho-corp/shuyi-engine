# ADR-0201: A loaded story is reconciled with its declarations

- **Status:** Accepted
- **Date:** 2026-12-04
- **Related tickets:** 2174 (this), 2140 (the story state)
- **Extends:** ADR-0184 §1 (`StoryState::reconcile` beside `complete`;
  `StoryState::reconcile` after a load: a retyped value reset, an undeclared
  one dropped, what changed returned)
- **Governs:** `crates/core/src/story.rs`

## Context

ADR-0184 §1 keeps a story's variables in the game's own save as a
`StoryState`, and gives `StoryState::complete(&decls)` to add the
defaults of variables declared since the save was written. It changes no
other value. Two cases stay wrong after a load:

- **A variable whose type changed.** A game ships `@var $keys false`,
  then `@var $keys 0`. A save from before keeps `$keys = false`, and
  every `$keys > 2` reads false: §1 makes a comparison over a value of
  the wrong kind false, so evaluating never panics. Nothing says so;
  `shuyi check` reads the `.dlg` files, not the player's saves.
- **A variable no longer declared.** It stays in every save made since,
  in `state_hash` and in `changes_since`, for good.

## Decision

`StoryState::reconcile(&mut self, decls: &StoryDecls) -> Reconciled`, in
`shuyi_core::story`:

- adds each declared variable the state lacks, at its default, as
  `complete` does;
- resets each value whose `Value::kind` differs from its declaration's
  to the declared default;
- drops each variable `decls` doesn't declare;
- keeps every other value.

`Reconciled { added, reset, dropped }` holds the names of each, every
list in name order. It is `#[non_exhaustive]` (ADR-0039), with
`is_empty()`, and prints as `added $a; reset $b; dropped $c` (or
`nothing changed`) for the game's log. It is in the core's prelude
beside `StoryState`. A second `reconcile` against the same declarations
returns an empty `Reconciled`.

A game calls `reconcile` after loading a save, in place of `complete`.
`complete` stays as it is: changing what it does would silently change a
game that calls it today. The `shuyi-dialogue` skill teaches
`reconcile`, and its story example loads an older save in a test.

## Consequences

- A retyped, new or cut variable needs no new `SaveFormat::VERSION`: the
  save loads, and the game's log says what changed.
- A value whose type changed is lost, not carried over: its default
  replaces it. Carrying it across (`false` to `0`, a renamed variable)
  is the game's own code under a new `SaveFormat::VERSION`, as ADR-0184
  leaves migration to the game.
- Two calls do nearly the same; `complete`'s doc points to `reconcile`
  for a save.

## Alternatives considered

- **Change `complete` to do all three** — a game calling it today would
  start dropping and resetting values with no change of its own code or
  any notice.
- **Check saves in `shuyi check`** — saves are the player's files, not
  the game's; the tools never see them.
- **A save version and migration framework** — a migration is a game's
  own rule; one function that brings any save in line with today's
  declarations covers the common case without one.
