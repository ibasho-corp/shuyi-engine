---
id: "3749"
title: "SH2101 and SH2102 on an action set written by hand name shuyi::action_set!, and check_keys.key_files for a set the macro can't write"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3749 — SH2101 and SH2102 on an action set written by hand name the macro

## Context

The first release smoke test (3459; `evals/smoke/91fefa9b.md`, miss 6)
asked for an `Undo` action, so the fresh agent wrote the game's own
`ActionSet` by hand (`crates/game/src/stages/action.rs`), as the
`shuyi-input` skill said then. `cargo shuyi lint` failed it with 10
errors:

- `SH2101` twice, on `Key::` and `Chord::` in the action set's default
  keys (Escape, the one key a player can't rebind), with the help "react
  to an action instead, and name a key in text through the player's
  keymap";
- `SH2102` on each action's name, `"Up"`… `"Undo"`, returned by the
  `ActionSet`'s name function, as "screen text written as a literal".

**From 4124 (done):** `shuyi::action_set!` writes the enum and its
`ActionSet`, and a game that uses it passes `check-keys` and `lint` with
neither code and no `key_files` line. The skill and the book's *Undo*
chapter teach it first. So the cause is gone for most games.

What is left is the error itself. An agent that writes the impl by hand
is told neither of the macro nor, for a set the macro can't write
(actions that share a key, a key no player rebinds), of
`check_keys.key_files` in `shuyi.ron`. Each code has one fixed help
(`crates/cli/src/contract/codes.rs`), and only `SH2102.md` gives a way
out, its `// check-text: not player text` comment.

Friction, not a break.

Amended 2026-12-22 (audit): 4124's macro removed the cause, so the lint
gets no exemption and only its words change.

## Nick input

`None.`

## Scope

**In:**
- **The help of a finding.** When the file a finding of `SH2101` or
  `SH2102` is in holds `ActionSet for` (a hand-written impl), `cargo
  shuyi lint` gives that finding a help of its own, one sentence with the
  file's path:
  - `SH2101`: write the set with `shuyi::action_set!`, or, for one it
    can't write, list this file in `shuyi.ron`'s `check_keys.key_files`;
  - `SH2102`: write the set with `shuyi::action_set!`, or mark the names
    with `// check-text: not player text`.

  `Finding::new` (`crates/cli/src/contract/lint.rs`) takes the help from
  the code's row, so `lint` replaces it after reading the file.
- **The error pages:** `crates/cli/errors/SH2101.md` and `SH2102.md` each
  gain a paragraph on an action set that says the same.

**Out (do not do):**
- Teaching `check-text` to know an `ActionSet`'s names: it reads lines
  and doesn't parse, and few games write the long form now.
- Loosening the lint for any literal.
- The `shuyi-input` skill: it already says both.
- The engine's own crates' key rules (the `input-actions` skill).

## Implementation steps

1. In `lint.rs`, one function that gives a finding its action-set help,
   used on the `check-keys` and `check-text` findings.
2. The two error pages.
3. The tests.

## Acceptance criteria

- [ ] On a fixture whose hand-written action set names Escape, `lint`'s
      `SH2101` help names the macro, `key_files` and the file, and its
      `SH2102` help names the macro and the comment.
- [ ] The same key and literal in a file with no `ActionSet` impl keep
      today's help, and the number of findings is the same as before in
      both.
- [ ] `cargo shuyi explain SH2101` and `SH2102` name the macro.
- [ ] The skill pack (`skills/`) is updated for a changed problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `lint` over a file with a hand-written set and one without, for
  both codes.

## Completion notes
