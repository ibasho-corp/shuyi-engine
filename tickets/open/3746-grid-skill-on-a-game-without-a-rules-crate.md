---
id: "3746"
title: "The shuyi-stage-grid skill says how a game made from blank gets its rules, without copying another template's crate"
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

# 3746 — The grid skill on a game made from blank

## Context

The first release smoke test (3459; `evals/smoke/91fefa9b.md`, miss 3)
asked a fresh agent to turn a `blank` game into a box-pushing puzzle. The
`shuyi-stage-grid` skill it read (`skills/shuyi-stage-grid/SKILL.md`)
starts with "Change the rules first, with a unit test, in
`crates/rules`", but a `blank` game has no `crates/rules`, and nothing
says how to get one: `shuyi add` turns on modules only, and the template's
parts are picked once, by `shuyi new`.

So the agent ran `shuyi new ref-grid --template grid` in a scratch folder
and copied its rules crate by hand: `Cargo.toml`, `clippy.toml`,
`AGENTS.md`, `tests/layers.rs` and the playtest workflow, about 225 lines
of the 2,738 its game added. The book's own box pusher keeps its rules in
the game crate (`site/tutorial/10-ship/crates/game/src/rules.rs`), so
either way works; the skill names only one, and the one a blank game
can't reach.

Friction, not a break: copying worked.

## Nick input

`None.`

## Scope

**In:**
- **One answer, the pure crate.** A new game's `AGENTS.md` (*The
  layers*) already says a game keeps its rules in `crates/rules`, and the
  skill must not tell an agent otherwise. The skill's *Steps* say what a
  game without `crates/rules` does: make it, with its fence
  (`Cargo.toml`, `clippy.toml`, `tests/layers.rs`, `AGENTS.md`), from one
  command or one documented list of the grid template's files, never by
  making a throwaway game to copy.
- That command or list exists: an option of `shuyi new` that writes only
  the rules crate's files into an existing game, or the files' list in
  the skill with where each comes from. Choose the smaller that a test
  can hold to the template (the crate's files change with it).
- The book's box pusher keeps its rules in the game crate; the skill
  says why the book does (a teaching order) and that a game's
  `AGENTS.md` asks for the crate, so the two don't read as a conflict.
- The skill's worked example still runs (`cargo xtask check-skills`).

**Out (do not do):**
- Adding parts after `shuyi new` in general (a bigger design).
- Changing the `blank` template.

## Implementation steps

1. Read the skill's steps and the book's box-pusher chapters on rules.
2. Write the case into the skill; link the book's page by its
   `shuyi://learn/…` URI and its site URL.
3. Run `cargo xtask check-skills`.

## Acceptance criteria

- [ ] `shuyi-stage-grid` says how a game without `crates/rules` makes
      it, and agrees with the game's `AGENTS.md`.
- [ ] A test holds the way it names (the command or the files' list) to
      the grid template's rules crate.
- [ ] The skill pack (`skills/`) is updated (`cargo xtask docs-rules`, 3534).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- The skills' examples (`cargo xtask check-skills`) pass.

## Completion notes
