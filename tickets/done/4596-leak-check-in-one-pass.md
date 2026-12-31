---
id: "4596"
title: "shuyi check-leaks looks for every private line in one pass over a file, with the same findings"
type: feature
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-31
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

- [x] On random texts and patterns, overlapping ones and one inside another among them, the new search gives exactly the slow answer's list.
- [x] The completion notes give the time before and after on the same two trees, and the made-up tree takes at most a third of it, or the notes say step 1 stopped the work.
- [x] Every existing test of `check_leaks` passes unchanged.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: equal to the slow answer.
- Unit: patterns that overlap, one that is part of another, one at a
  line's start and end, letters of more than one byte.

## Completion notes

**Done.** `Sources::find` searches each line once for every short line and
map row, with `aho-corasick` (MIT OR Unlicense; `shuyi-cli` alone, so no
game gets bigger), built at the first search and dropped when a source is
added. A run of words is a slice of one string of the text's words. The
findings are the old ones: a property test holds `find` equal to the old
loops, kept in the tests.

**Timing.** `quotes` alone, `shuyi-cli` optimized as a game builds it
(`opt-level = 2`), the same files before and after, 4 runs each, on
Windows with other sessions building:

| Tree | Before | After |
| --- | --- | --- |
| Made up: 20,000 files, 1.2 million lines, 500 short lines and rows | 18.1–30.5 s | 2.6–3.1 s, and 9.5 s on a first, cold run |
| The game: 1,834 files, 1.18 million lines, 502 short lines and rows | 19.4–25.5 s | 2.2–4.2 s |

An earlier, quieter run of the old loops took 14.7 s and 8.2–8.9 s, so
step 1 did not stop the work. Of the made-up tree's time after, reading
the files alone takes about 1.4 s. No threads: the largest repository at
hand is under 5 s.

A table of our own was not timed: `aho-corasick` met the bar.

Book: none, the check finds and says what it did before

Skills: none, no schema, template, format or problem code changed

No guide changes: no direction, module or move. No break of the public
API, and no behaviour changes.

Game: game#1400, which puts the game's own leak check on the engine's.

Follow-ups: none
