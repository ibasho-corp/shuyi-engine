---
id: "4593"
title: "check and verify fail on every data file the engine refuses, also one a game reads itself, with its file, key and line"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: in-progress
blocked_by: ["2005"]
nick_input: none
completed:
touches: ["crates/assets/src/ron.rs", "crates/assets/src/format.rs", "crates/cli/src/contract/check.rs", "crates/cli/src/contract/verify.rs", "docs/contract.md"]
---

# 4593 — check and verify fail on every data file the engine refuses

> **For 0.1.1** (Nick, 2026-12-24, `docs/decisions.md`, D-2026-12-24.7): work on it starts once 0.1.0 is out.

## Context

1. **The request:** a game on the engine met this on 2026-12-24, when it
   moved its pin from `aec241574` to `851831563`. No friction review: a
   fault found by a pin move.
2. **The job:** a game's maker moves to a newer engine, runs the checks,
   and is told of every data file the engine no longer reads.
3. **The generic shape:** a file the engine refused while a tool ran the
   game is a problem of that run, whoever asked for the file and whatever
   the caller did with the error.
4. **An example from another genre:** a platformer reads its own
   `enemies.ron` when a level opens, and falls back to a plain enemy when
   it doesn't read. `check` says the game is fine.

### What happened

3857 (done) made a key written twice in a RON map an error, `SH2009`. The
game keeps a table of its own, a map from icon id to glyph, which held
eight keys twice. It reads the file with `parse_ron` when it first draws,
and falls back to a plain look on an error. So it ran without its art, and
`shuyi check` and `shuyi verify` passed. Only a test of the game's own
found it. The game chose to drop the error, but nothing in the engine's
tools could have said that it did.

### What the code does

Read on `main` at `b8ca28e8c`:

- `BasicTools::check` is `self.game.data().err()`
  (`crates/cli/src/basic.rs`): the engine's own files, and what the
  game's `own` function (`BasicGame::with_own`) reads and returns. A file
  that a screen or a skin reads later, or whose error `own` drops, is
  never seen.
- `check::check` (`crates/cli/src/contract/check.rs`) adds `play.ron`, the
  pack with `--baked`, and the font atlas. It looks at no other file.
- `verify::play` (`crates/cli/src/contract/verify.rs`) judges the
  expectations, `/quit` and a panic. A refused file is none of them.
- `parse_ron`, `parse_ron_implicit_some` and `parse_ron_seed`
  (`crates/assets/src/ron.rs`) and `format::decode_with`
  (`crates/assets/src/format.rs`) give the error to their caller and keep
  nothing.

**Reproduced** on `b8ca28e8c` with a test that was not kept: a short-path
game whose first screen reads `look.ron` with `load_ron` in `draw` and
takes an empty table on an error. The file has the key `"coin"` on lines 2
and 3. Every read gave `SH2009` at `files/look.ron:3:5`; `check` answered
ok with no errors, no warnings and no `limits`, and a scenario of `verify`
passed.

### What is there already

- `check` does fail on a repeated key in a file `BasicGame` loads
  (`check_fails_on_a_colour_written_twice`,
  `crates/cli/src/basic/tests.rs`).
- The upgrade notes have 3857's `Breaking:` line and migration block, and
  so `shuyi changes` prints them. They say what fails, not how to find
  the files: `changes` looks for a migration's call sites in `*.rs` and
  `Cargo.toml` only, and this migration names none.
- 3857's sweep read this repository and Visions of Shuyi, not other games.

**The last fix of this class:** 3857 closed the silent loss of a value in
the reader. Its guard covers every RON kind the engine registers, not
whether a tool hears of the error.

## Nick input

None.

## Open questions

- Q1 [technical] Does a broken file that a scenario's own `drop` step hands the game fail that scenario? | default: no | settled by agent: Scope, *`verify` fails on them*
- Q2 [technical] Are the errors of the crate's own readers that report repeats themselves (a names table, English, a part set) kept when no format is around them? | default: a text RON refuses, yes | settled by agent: Scope, *What was refused can be collected*

## Scope

**In:**
- **What was refused can be collected.** `shuyi_assets` gets a scoped
  recorder beside `bundle::recording` (`std` only, for one thread, nested
  calls add to the outer one, the old state back after a panic). Inside
  it, each error that `parse_ron_seed` (and so `parse_ron` and
  `load_ron`), `parse_ron_implicit_some` and `format::decode_with` return
  is kept as the `ContentError` it is. Outside it nothing is kept, and
  what the callers get doesn't change.
  - An equal error is kept once: `decode_with` over `Ron<T>` meets it
    twice.
  - A file that also read well in the same run is dropped from the list:
    a reader may try two shapes.
  - A file that isn't there is not a refusal: a game may ask for an
    optional one.
  - `parse_ron_value` records nothing: it reads what a program wrote.
  - The crate's own readers that report repeats themselves
    (`parse_ron_repeats`: a names table, English, a part set) tell of a
    text RON refuses too; their repeats are told by the format around them.
- **`check` fails on them.** `game.check()` runs in the recorder. What it
  refused and `game.check()` didn't list is an error of the answer, with
  its file, line and code.
- **`check` looks for repeated keys in every `.ron` file of the game**,
  read or not, since it plays nothing and so never meets a file that a
  screen reads. The bundle is `GameTools::bake(None)`'s; each file is the
  copy the top layer gives, through `ron_text::repeated_keys`, with the
  message `parse_ron` gives. An error listed already isn't listed twice.
  A game whose tools offer no `bake` gets a line in `limits`.
- **`verify` fails on them.** Each scenario's session is made and played
  in the recorder, and a refused file fails the scenario with the file,
  line, code and message, whatever its expectations say. The ship bar's
  own plays (`contract/verify/ship.rs`) do the same. A file the scenario's
  own `drop` step hands the game is the player's, not the game's: a
  scenario may show how the game refuses one.
- **The upgrade notes say it.** This ticket's completion notes have a
  `Behaviour:` line for `check` and one for `verify`: they may fail where
  they passed, and since a key written twice stopped loading (3857) they
  name each file to mend. `docs/contract.md` and the page of `SH2009` say
  that `check` finds repeated keys in the game's own files too.
- **It fits a patch release:** the public API only grows.

**Out (do not do):**
- Loading a map with a repeated key again, or making it a warning.
- A wrong type or a syntax error in a file that neither `check` nor a
  scenario reads: a file nobody read may not be meant to be read.
  `docs/contract.md` says so.
- A line in the log of a game played in its window.
- Failing `verify` on what the game logged itself: 4561's own scope. This
  ticket reads no log line, so the two land in any order and neither
  leaves the other work.
- The tools' own files, `shuyi.ron` among them: 3883's own scope.

**Estimated size:** about 600 lines (code 220, tests 300, docs 80).

## Implementation steps

1. The recorder and its unit tests, then its calls in `ron.rs` and
   `format.rs`.
2. `check::check`: the recorder round `game.check()`, then the walk over
   the `.ron` files.
3. `verify::play` and the ship bar's plays.
4. Run both over every example and a new game of each template, and mend
   what they find.
5. `docs/contract.md`, `crates/cli/errors/SH2009.md`, and the `shuyi-test`
   skill if it says what the two prove.

## Acceptance criteria

- [ ] **Guard:** a test game reads a table of its own with `parse_ron` as
  its first screen draws, drops the error, and has a key twice in it.
  `check` and `verify` both fail and name the file, the key and the line.
- [ ] The same game with a wrong type in the table in place of the
  repeat: `verify` fails with the file and the line.
- [ ] The same with a table read by `Formats::load`, and with one read
  inside `own` whose error `own` drops: there `check` fails too.
- [ ] A game that reads a file as one shape and, when that fails, as
  another, passes both; so does one that asks for a file that isn't there.
- [ ] A broken `palette.ron` is listed once, as today.
- [ ] Every example and a new game of each template pass both.
- [ ] The completion notes have the two `Behaviour:` lines and no
  `Breaking:` line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the recorder: one error kept once, a later and an earlier good
  read of the file, nested calls, a panic inside it, nothing kept outside
  it or on another thread.
- Integration: the criteria above, on a toy game in
  `crates/cli/src/basic/tests.rs`.

## Progress

- Steps 1-3 and 5 written (the recorder, `check`, `verify`, the ship bar,
  docs), with their tests; `shuyi-cli`'s unit tests pass (1797), and
  `shuyi-assets`' `refused` tests.
- Step 4 done: `check` and `verify` pass on every example and on a new
  blank and a new grid game. Nothing to mend.
- The completion notes below are drafted, for the finished ticket.
- `cargo clippy` of both crates passes.
- Next: the whole `cargo test` (doctests too) of `shuyi-assets` and
  `shuyi-cli`, `cargo xtask gates --fast`, `docs-rules`,
  `check-book`, `check-context`, `ticket-lint` and rustdoc with
  `-D warnings`; then tick the criteria, archive the ticket, land, open
  the PR and watch CI. The ticket is named only by `docs/decisions.md`,
  `ROADMAP.md` and `standing-rules.md`, which need no change.

## Completion notes

- `shuyi_assets::refused::recording` lists what the RON readers and the
  formats refused on its thread. `check` runs `game.check()` in it, and
  `verify` each scenario and each play of the ship bar.
- `check` searches every `.ron` file of `GameTools::bake(None)`'s bundle
  for a key written twice, with the new `ron::repeated_key_errors`. It
  lists each repeat, not only a file's first. A game whose `bake` fails
  gets a line in `limits` with why, as one that offers none does.
- An error counts as listed when the game's `check` gave one at the same
  place with the same code or words: a names table says of a repeat in its
  own words, and one the game marked as a warning stays a warning.
- A failed scenario keeps the expectation, value and frame it had; `why`
  starts with the refused file.
- A format has the last word on its file: one whose text reads and whose
  checks then fail is refused, though `parse_ron` read it well inside.

**Deviations**

- A broken file that a scenario's own `drop` step hands the game doesn't
  fail it (Q1): it is the player's file, and a game may have a scenario
  that shows how it refuses one. It is known by its name, or by its path
  in `DroppedFile::layer`'s layer.
- `parse_ron_repeats` and its `implicit_some` twin tell the recorder of a
  text RON refuses too (Q2), so a names table, an English file or a part
  set read with no format around it is heard.
- The ship bar's `title` and `menus` say `a fresh game failed: …` where
  they said `the game didn't start: …`, as it may have started.

**Run:** `check` and `verify` pass on hello-grid, snake and trails (which
has no `play.ron`), and on a new blank and a new grid game made from this
branch. Nothing had to be mended.

Guard: `a_table_a_screen_reads_with_a_key_twice_fails_check_and_verify` and `a_wrong_type_in_a_table_a_screen_reads_fails_verify` (`crates/cli/src/basic/tests/refused.rs`) play a game that drops the error; `each_reader_tells_its_error_as_it_gives_it` and `the_registry_tells_too_and_a_missing_file_is_no_refusal` (`crates/assets/src/refused/tests.rs`) hold each reader to the recorder
Behaviour: shuyi-cli: `check` may fail where it passed: on a file the engine refused while the game loaded though the game dropped the error, and on a key written twice in any `.ron` file of the game, read or not. Since such a file stopped loading (3857), each error names a file to mend, with its line and key.
Behaviour: shuyi-cli: `verify` may fail where it passed: a scenario, or a part of `--complete` that plays, during which the engine refused a data file of the game fails with the file, line, code and message, whatever its expectations say. Since a key written twice stopped loading (3857), it names each such file to mend.
Follow-ups: none
Coordinated: told 4703 (`a40922b5ec0274ea9`) before the first edit; no shared file
