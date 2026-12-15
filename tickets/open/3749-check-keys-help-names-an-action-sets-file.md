---
id: "3749"
title: "check-keys and lint on a game's own action set: the help names check_keys.key_files, and an action's name isn't screen text"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3749 — check-keys and lint on a game's own action set

## Context

The first release smoke test (3459; `evals/smoke/91fefa9b.md`, miss 6)
asked for an `Undo` action, so the fresh agent wrote the game's own
`ActionSet` (`crates/game/src/stages/action.rs`), as the `shuyi-input`
skill says. `cargo shuyi lint` then failed it with 10 errors:

- `SH2101` twice, on `Key::` and `Chord::` in the action set's default
  keys (Escape, the one key a player can't rebind), with the help "react
  to an action instead, and name a key in text through the player's
  keymap";
- `SH2102` on each action's name, `"Up"`… `"Undo"`, returned by the
  `ActionSet`'s name function, as "screen text written as a literal".

Neither help says what an action set does about it. The agent read
`crates/cli/src/check_keys.rs` and the `door` template part in cargo's
checkout, found `check_keys: (key_files: [...])` in `shuyi.ron` and the
marker comments, and used them. The book's box pusher says the same in
*Undo: The game's own actions* (`docs` finds it), but the error is where
the agent was.

Friction, not a break.

## Nick input

`None.`

## Scope

**In:**
- `SH2101` on a file that implements `ActionSet` (or, simpler, on any
  file, when the finding is a `Key::`/`Chord::` in a default binding)
  gets a help line naming `check_keys.key_files` in `shuyi.ron`, with the
  file's own path, and the book's page.
- `SH2102` doesn't count the names an `ActionSet` impl returns as screen
  text (they are ids the keymap and the contract use), or, if telling
  them apart is unsafe, its help says how an action set's names are
  marked.
- `crates/cli/errors/SH2101.md` and `SH2102.md` say so.

**Out (do not do):**
- Loosening the lint for any other literal.
- The engine's own crates' key rules (the `input-actions` skill).

## Implementation steps

1. Find where `lint` decides `SH2101`/`SH2102` and whether it knows an
   `ActionSet` impl.
2. The help line; the name exemption with tests both ways.
3. The error pages.

## Acceptance criteria

- [ ] A game with its own action set naming Escape fails `check-keys`
      with a help naming `key_files` and the file.
- [ ] An `ActionSet`'s names don't fail `SH2102`; a literal elsewhere
      still does.
- [ ] The skill pack (`skills/`) is updated for a changed problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the lint over an action set's file, with and without the
  `key_files` entry; a literal outside it still flagged.

## Completion notes
