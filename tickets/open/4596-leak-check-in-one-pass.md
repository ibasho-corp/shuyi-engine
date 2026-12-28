---
id: "4596"
title: "shuyi check-leaks looks for every private line in one pass over a file, with the same findings"
type: feature
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4596 — shuyi check-leaks looks for every private line in one pass over a file, with the same findings

## Context

A request from a game on the engine.

1. **The game ticket:** game#1400, which puts the game's own leak check on
   the engine's. It is not a blocker of this one.
2. **The job in one sentence:** the leak check of a big repository takes
   seconds, so it can run on every pull request and before every push.
3. **The numbers:** no friction review. The game's own check, with the same
   loops as the engine's, takes 29 to 52 s of a 77 to 104 s CI job (four
   runs of 2026-12-21): 1.2 million lines, some 490 short lines and map
   rows, 3.6 million words. That was an unoptimized build. The engine's
   check wasn't timed, so step 1 times it.
4. **The generic shape:** `Sources::find` (`crates/cli/src/check_leaks.rs`)
   asks `line.contains(..)` for each short text and each map row on every
   line of every tracked file, and copies each run of words into a new
   list of strings to look it up in `phrases`.
5. **An example from another genre:** a visual novel with 50,000 private
   lines, where the number of patterns, not of files, makes it slow.

## Nick input

None.

## Scope

**In:**
- One pass over each file finds every short text and map row at once.
- A run of words is looked up without copying a word.
- **The findings are identical:** the same places, sources and order.
- Files are read once each. A file that is no text is still skipped as
  today.
- **How** is the worker's choice, measured: `aho-corasick`
  (new to the lock file; it says MIT OR Unlicense, to be checked with
  `cargo deny`) as a dependency of `shuyi-cli` alone, or a table of our
  own keyed by the first characters. Either stays in the tools: no game
  gets bigger.
- **Either order with 4502:** if 4502 is done, its strings, with their line
  breaks, go into the same pass, and its borrowed lookup of words is kept;
  if not, 4502 adds its strings to this pass.
- No change to the public API or to `shuyi.ron`.

**Out (do not do):**
- What counts as a leak, and which files are sources: 4502.
- Threads. Look at them only if the one pass still takes over 5 s on the
  largest repository at hand.
- The log's text (3784) and the workflow half (4012).

## Implementation steps

1. Time today's check on the largest game at hand and on a made-up tree
   (20,000 files, 500 patterns), in the build a game runs it in. If it
   takes under 3 s on both, write that down, do only the borrowed lookup
   and stop.
2. Keep today's `find` in the tests as the slow answer.
3. The one pass, then the lookup.
4. Time it again, and write both numbers in the completion notes.

## Acceptance criteria

- [ ] On random texts and patterns, overlapping ones and one inside another among them, the new search gives exactly the slow answer's list.
- [ ] The completion notes give the time before and after on the same two trees, and the made-up tree takes at most a third of it, or the notes say step 1 stopped the work.
- [ ] Every existing test of `check_leaks` passes unchanged.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: equal to the slow answer.
- Unit: patterns that overlap, one that is part of another, one at a
  line's start and end, letters of more than one byte.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
