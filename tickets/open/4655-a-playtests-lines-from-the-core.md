---
id: "4655"
title: "A playtest's lines made by shuyi-core alone: the counting of tries and the lines for people as pure functions"
type: feature
milestone: After MVP
tier: 0
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["4573", "4590"]
nick_input: none
completed:
---

# 4655 — A playtest's lines made by shuyi-core alone: the counting of tries and the lines for people as pure functions

## Context

Split from 4597, whose size passed its split point. 4597 did the rest: the
copy's check once a game, the early stop, `game.profile`.

1. **The request:** game#1021, not a blocker of this ticket.
2. **The gap:** the lines `shuyi playtest` prints are made in `shuyi-cli`
   (`crates/cli/src/contract/playtest.rs`). `text` and `brief` are public,
   but what counts the tries into a `Played` (`Played::over`, `tally`,
   `outcome_name`) isn't, and all of it needs the whole command. A small
   tool that ships beside a game can't print them.
3. **An example from another genre:** a card game tuned by bots, whose
   modders run the same report on their own decks.
4. **Why after 4573 and 4590:** both change `render`, `entrant_line` and
   `Played` (a plan's own notes and lines, a part's line). Moved before
   them, each would have to be written again.

## Nick input

None.

## Scope

**In:**
- The counting of tries into outcomes, turns, measures and quantiles
  (`tally`, `outcome_name`, `Spread`) and the lines `text` and `brief`
  print (`render`, `tally_lines`, `entrant_line`, `Summary::text`) move
  into `shuyi_core::bots::playtest` as pure functions, with no clock: the
  seconds a try took are handed in, or left out, and a line without them
  has no speed item.
- `shuyi-cli` calls them, keeps its public names (`Played`, `Spread`,
  `Summary`, `text`, `brief`) as they are or as re-exports, and prints the
  same bytes. The contract's schemas don't change.
- The mean in `Spread` is a float of a report. `cargo xtask check-layers`
  bans floats in the simulations: keep the sum and the count in the core
  and format the mean in integers, or place it where the check allows.
- Additive, no dependency, and `shuyi-core` still builds without `std`.

**Out (do not do):**
- The history, the merge and the JSON answer: they stay in `shuyi-cli`.
- Autobalance in a modder's tool.
- Which numbers the report holds.

**Estimated size:** about 500 lines (code 250, tests 180, docs 70).

## Implementation steps

1. Read what 4573 and 4590 left in `render` and `Played`.
2. Move `Spread` and the tally, then `Summary::text`, then the lines, each
   with `shuyi-cli`'s snapshots passing unchanged.
3. A test in `crates/core` that plays a toy game's tries and prints them.
4. The balance skill says how a tool of the game's own prints the report.

## Acceptance criteria

- [ ] A test makes a playtest's lines with `shuyi_core` alone, equal to what `shuyi playtest` prints but for the seconds.
- [ ] `shuyi playtest`'s output and schemas are unchanged.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the tally and each line, with and without the seconds.
- Snapshot: `shuyi playtest`'s output, unchanged.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
