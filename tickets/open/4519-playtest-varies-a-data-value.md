---
id: "4519"
title: "`shuyi playtest --vary` plays the same seeds with several values of one number in a data file, in one call, and writes nothing"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract/playtest.rs", "crates/cli/src/game.rs", "crates/cli/src/basic.rs", "crates/cli/src/contract/flags.rs", "docs/contract.md"]
---

# 4519 — A playtest over several values

## Context

Found by the audit of 2026-12-22, by reading the code.

An agent balancing a game asks "is 6 or 8 better here?". Two operations
come close, and neither answers it:

- `compare` sets one field to two values and plays a **script**. It gives
  pictures and never runs the bots (`crates/cli/src/contract/clip.rs`).
- `autobalance` runs the bots over changed stages, but only through an
  `AutobalancePlan` with `Knob`s written in Rust. The `shuyi-balance-bots`
  skill says a new `grid` game has none.

So the agent patches the file, plays, notes the rate, patches again, and
restores the file at the end. For five values that is about 11 calls: 5
patches, 5 playtests and the patch that restores the file. It should be 2,
one playtest and one patch of the value chosen. The game's file holds a
trial value the whole time, and each edit makes the tool program build
again, as the files are embedded in it (the time wasn't measured).

Most of what it needs is there. `BasicTools::session_edited`
(`crates/cli/src/basic.rs:403-420`) lays one edited file over the game's
files with `BasicGame::over`, in memory. But it returns only a `Session`,
and `playtest_plan` reads `self.game.data()` with no such layer.

## Nick input

None.

## Scope

**In:**
- **`GameTools::edited`**, a provided method that is unsupported by
  default:

  ```rust
  fn edited(
      &self,
      file: &str,
      edit: &dyn Fn(&str) -> Result<String, String>,
  ) -> Result<Box<dyn GameTools + '_>, String>
  ```

  The same tools, over the game with that file's text changed.
  `BasicTools` implements it. `session_edited` keeps its signature, and
  its default becomes `edited`, then `session`.
- **`PlaytestInput.vary: Option<Vary>`**: `file` (its path in the game's
  files), `path` (a JSON Pointer to the value) and `values` (1 to 8, each
  one RON value). Flags: `--vary-file`, `--vary-path` and `--vary-value`,
  the last one repeated.
- **The game as its files have it plays first**, then each value in order,
  all from the same seeds. Each is one more `PlaytestOutput` of the list
  `playtest` answers already. A new field `setting: Option<String>` holds
  the value; it is `None` for the files' own.
- **`ok` is the first output's**: a trial value that falls under a floor
  isn't a failed playtest. Each output keeps its own `report.blocked`.
- **Short answers.** With `vary`, every output leaves out its lists of
  tries (`report.entrants[].tries` and `entrants[].tries`), and a limit
  says so. The rates, intervals, summaries, outcomes and spreads stay.
- **Either order with 4507** (an answer lists a few tries an entrant,
  `keep_tries`): if 4507 is done, `vary` is its cut at 0 unless
  `keep_tries` says more, with its count and its limit; if not, this ticket
  cuts the lists itself, and 4507 takes the cut over.
- **Nothing is written**: no file of the game and no history.
- The count of tries times the settings, the files' own among them, stays
  within `MAX_TRIES`.
- **Either order with 3824:** if 3824 is done, the value is set with its
  `set_value`; if not, this ticket writes `set_value(text, &Pointer,
  value)` over `ron_text::apply`, as 3824's step 4 describes it, and 3824
  uses it for `compare`.
- **Either order with 4064:** if 4064 is done, its `patch --dry-run` check
  moves onto `edited`; if not, nothing to do (4064 uses `edited`).

**Out (do not do):**
- Several numbers at a time, or a search: `autobalance` does it.
- A verdict "better" or "worse" between two settings: 3481 writes it for
  two reports. Each check's 95% interval is in the answer.
- The grid template's hand-written `Tools`: 3762 moves them to
  `BasicTools`, which has `edited`. Before that they answer `SH3001`, as
  they do for `compare`.
- Hello, Grid's own `GameTools`, which show the long path. The same.
- Checks files outside the game's files, as Snake's `playtest.ron` is.

**Estimated size:** about 900 lines (code 380, tests 380, docs 140).

## Implementation steps

1. `BasicTools::edited`: read the text from `bundle().file(file)`, edit
   it, lay it over with `Layer::owned` and `BasicGame::over`, and build
   the tools again with the same scene, events, seed, replay, one-bit and
   playtest parts. A **private** layer is read before `over`
   (`crates/platform/src/basic.rs:357-360`), so an edit of a private file
   would be ignored. Read the file back from the edited game's bundle, and
   refuse the edit if it isn't the new text. `session_edited` goes through
   the same code, so `compare` gets that check too.
2. `Vary` in `contract/playtest.rs`: `#[non_exhaustive]`,
   `deny_unknown_fields`, `Default` and `JsonSchema`, as the other inputs
   are. Check it before the first try: the pointer parses and isn't the
   root, there are 1 to 8 values, and the total of tries fits.
3. In `playtest`, make the list of settings, `None` first. Build every
   edited tools value and every plan before the first try, so a value that
   doesn't load fails at once and names itself. Then run today's loop over
   stages for each. `kept` returns before its history when `vary` is set.
4. The text: a heading line for each setting (`tuning.ron /first_period =
   6`, and `as the files have it`), then the brief report.
5. The three flags in `OWN`, `usage`, `parse_args` and
   `contract/flags.rs`' `RENAMED` (field `vary`). The schemas and the MCP
   tool's description. The contract's version stays: the change only adds
   (ADR-0150).
6. `docs/contract.md` (*playtest* and the table of `GameTools`' methods),
   the `shuyi-balance-bots` skill (a step before `autobalance`: try values
   by hand with `--vary`), and the book's *Tools for agents*.

## Acceptance criteria

- [ ] On Snake, `playtest --vary-file tuning.ron --vary-path
      /first_period` with two values answers three outputs, `setting` null
      first, and leaves `git status` clean.
- [ ] The first output's checks equal those of a playtest without `vary`.
- [ ] Each value's checks equal those of a playtest of a game built with
      that value in its file (`snake::tools::tools_of` with other files).
- [ ] A value that isn't RON, a path that reaches nothing, a file the game
      doesn't have, and a value the game refuses to load each fail before
      any try, naming the value or the file.
- [ ] A trial value under a floor leaves the answer ok, with that output's
      `blocked` true.
- [ ] An edit of a file in a private layer is refused, by `vary` and by
      `compare`.
- [ ] A game whose tools have no `edited` answers `SH3001`.
- [ ] No history file is made or changed.
- [ ] The MCP `playtest` tool takes `vary`, and the notes give the bytes
      of its answer for 5 values at 100 tries.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `Vary`'s bounds (0, 1, 8 and 9 values; the total at `MAX_TRIES`
  and one past it); the flags; the text of a setting.
- Integration: Snake as above; `edited` on a `BasicTools` game with a
  playtest and one with a private layer; `compare`'s tests pass unchanged.
- Snapshot: the regenerated `playtest.input.json` and
  `playtest.output.json`.

## Completion notes

*(Filled in by the session that completes the ticket.)*
