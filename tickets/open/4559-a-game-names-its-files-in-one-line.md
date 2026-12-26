---
id: "4559"
title: "A new game names its files in one line: the embed, the private layer, the pack, the build stamp and the build script are the engine's"
type: infra
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["templates/shuyi-default/base/crates/game/**", "crates/shuyi/src", "crates/platform/src/basic.rs", "crates/embed", "tools/line-budget.ron"]
---

# 4559 — A new game names its files in one line

## Context

Found by the audit of 2026-12-22, by reading.

The first code file a new game's author opens is mostly plumbing that no
author changes. In `templates/shuyi-default/base/crates/game/`:

- `src/lib.rs` has two `files()` functions under `cfg(feature =
  "packed")`, the statics `FILES` and `PRIVATE`, a leaked error string,
  the wiring of `files_unreadable` and `private` in `game()`, and
  `made()`: about 38 counted lines, and about 45 lines of tests of a
  private checkout;
- `build.rs` has about 42 counted lines: which folder to embed, which to
  watch, and the web build's link flag.

That is about 80 of the 220 lines `tools/line-budget.ron` lets a `blank`
game hold. Two costs follow. The agent reads it in every new game. And the
code is the game's from then on, so a pin move can't fix it: 2270 plans a
third branch in the same three places, which each game made before would
copy by hand.

`made()` (`lib.rs:117-125`) also spells the stamp itself, `format!("{}
{}", APP.id, APP.version)`. `BasicGame::made`
(`crates/platform/src/basic.rs:427`) gives the same value, and Snake and
Trails use it. The ten steps of the book write it out too. A session
record is stamped by `BasicGame::made` and read against `crate::made()`,
so the two must stay equal by hand.

`shuyi-embed` has no dependencies and is in every game's tree already,
under `shuyi-embed-macros`, so a build script that calls it adds no crate.

## Nick input

None.

## Scope

**In:**
- **`GameFiles`** in `shuyi-platform`: the public layer, the private one
  if any, and why they couldn't be read. `#[non_exhaustive]`, with
  constructors (ADR-0039).
- **`BasicGame::with_files(app, files, own, first)`**, which does what
  `game()` wires today.
- **`shuyi::game_files!(APP)`**: embeds `$SHUYI_FILES` and
  `$SHUYI_PRIVATE_FILES`, or with `packed` reads the pack beside the
  program, once. `cfg(feature = "packed")` and `CARGO_PKG_NAME` are the
  calling crate's. Its doc says where a game's files come from in each of
  the three cases, since the code no longer shows it.
- **`shuyi_embed::game_build()`**: today's `build.rs`. The game's is `fn
  main() { shuyi_embed::game_build(); }`, with a build-dependency from a
  new placeholder `{{engine.embed}}` (`ENGINE_CRATES` in
  `crates/cli/src/contract/new.rs:68`).
- `made()` in the template and in `site/tutorial/01-new` is `MADE
  .get_or_init(|| game().made()).clone()`. Its test keeps one line: the
  word is `APP.pack_stamp()`.
- The private checkout's tests leave the game. CI's step *The private
  files are laid over the game's* (`ci.yml:1343-1362`) runs
  `the_private_files_are_the_checkouts` in the made game: it lays the test
  in from a fixture, so all three of its cases still run on a real game.
- `tools/line-budget.ron` lowered to the new count.
- ADR-0138, ADR-0100 and ADR-0111 name the template's `build.rs`: amend
  them.
- **Either order with 4276** (a guard that each build script watches the
  folder its crate embeds): if 4276 is done, its test accepts a script that
  calls `game_build()` and knows `game_files!`; if not, nothing to do (4276
  writes its test so).
- **Either order with 2270:** if 2270 is done, its `disk-files` branch
  moves into the macro and `game_build()`; if not, 2270 adds the branch
  there, and its steps 1 to 3 change only the feature list.
- **Either order with 2850:** if 2850 is done, step 1 is equal to the
  template, so it takes the one line too; if not, only `made()` changes
  there, and 2850 copies the short form.

**Out (do not do):**
- Moving Snake, Trails or Hello, Grid onto the macro.
- Changing what `files!`, `Layer::dir` or `BasicGame::with_own` do. A game
  made before keeps working as it is, and gains nothing until it takes the
  line by hand: say how in `docs/templates.md`.

**Estimated size:** about 800 lines (code 300, tests 300, docs 200).

## Implementation steps

1. `GameFiles` and `with_files`, tested against `with_own` and `private`
   on the same layers.
2. `game_build()`, with its decisions in a function a test can call with
   folders and variables, and the prints outside it.
3. The macro. A crate without a `packed` feature gets an
   `unexpected_cfgs` warning: check it, and say in the doc that the
   feature is needed.
4. The template, `made()`, the cap, `plans.golden`, `check-pins`.
5. CI's step, the ADRs, `docs/templates.md`, the `shuyi-new-game` skill's
   *The short path*.

## Acceptance criteria

- [ ] `cargo xtask template-lines --check` passes with `blank` at 155 or
      lower (220 today).
- [ ] The template's `src/lib.rs` has no `cfg(feature = "packed")`, and its
      `build.rs` one statement.
- [ ] `made()` of a new game gives the same value as before for the same
      files (a test with both spellings).
- [ ] In CI's `templates` job, `blank` and `grid` with private files build
      embedded, and the web build works. A release export of each reads
      its pack.
- [ ] A file added to `files/` rebuilds the game, a private checkout made
      later does too, and a build with nothing changed compiles nothing.
- [ ] A packed program with no pack beside it shows the same problem as
      today.
- [ ] `cargo tree` of a new game lists no new crate.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `GameFiles` in each of its states; `game_build`'s choice of
  folders, with and without a checkout, a pin, and `SHUYI_CONTENT`.
- Integration: the `templates` job as above.

## Completion notes

*(Filled in by the session that completes the ticket.)*
