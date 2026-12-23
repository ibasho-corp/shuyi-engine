---
id: "4533"
title: "A session's events stay whole when the game starts a new run or round: the session keeps the log, not the screen"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract/session.rs", "crates/cli/src/basic.rs", "crates/cli/src/mcp/news.rs", "crates/platform/src/harness.rs"]
---

# 4533 — A session's events survive a new run

## Context

Found by the audit of 2026-12-22, by reading the code. Step 1 shows it in
a test.

A session's game events are read afresh from the stage screen on top, each
time an answer needs them: `BasicTools::with_events` takes the stage's list
(`crates/cli/src/basic.rs:160-181`), and `Headless::events` puts it after
the frames' own events (`crates/cli/src/contract/session.rs:921`). With
`answer: "new"`, `Carried::take_events` skips as many game events as were
answered so far (`crates/cli/src/mcp/news.rs:128-140`). That is right only
while the list grows. Two of the engine's own examples start it over:

- **Snake:** *Again* replaces the stage (`Transition::Replace`,
  `examples/snake/src/screens.rs:345`), and the new one's list is empty.
- **Trails:** each `RoundStart` clears the list
  (`examples/trails/src/screens.rs:427`), and a test holds it
  (`examples/trails/tests/it/playthrough.rs:54`).

What goes wrong, in Snake: run 1 gave 60 events and an answer carried
them. The agent steps through *Again* and on, and the new stage has 8
events. `skip(60)` of 8 is none, so the answer has no game event, and the
count becomes 8, so those 8 are never answered. The loss is the answer
whose step crosses the restart; later ones are right. In Trails it is
`RoundStart` and any crash in that same step.

`answer: "all"`, `events` and a one-off `run` lose the other side: only the
present stage's events are there, while `docs/contract.md` (line 2348) says
"what happened since the start". A `run` over three rounds of Trails shows
the last one's.

An agent that checks a restart or a second round so sees an empty list in a
game that works. The unit tests can't see it: their fake session only
grows. No earlier ticket fixed this.

## Nick input

None.

## Scope

**In:**
- **The session keeps the game's events.** After every frame, on every
  path (a script's steps, idle frames, a record playing), `Headless` takes
  what is new in the stage's list into a log of its own, each with its
  frame. `events`, `run` and the `new` answers read that log, which only
  grows.
- **A list that started over** is seen by one of two signs: it is shorter
  than what was taken, or the last event taken is no longer at its place
  (one event formatted a frame, not the list). Its events are then taken
  from the first.
- `BasicTools::with_events` gives a slice, so its length and its tail are
  read without formatting the rest. `with_events_in_words` and
  `Headless::with_events` give a `Vec<String>`, which costs the whole list
  to read: read those after each step of a script and each run of idle
  frames, not each frame, and say so in their docs.
- `reset` and `start` begin an empty log, as today.
- `with_events`' doc says "none while no `S` is on the stack": the events
  before stay now. That doc, `events_of`'s and `docs/contract.md`'s
  *What is new* say what is kept.
- A `Behaviour:` line: `events` and `run` answer the earlier runs' too.

- **Either order with 4018** (a step costs what is new): if 4018 is done,
  its `events_since` index points into this log, and its rule that no
  answer changes has this one exception; if not, nothing to do (4018 reads
  this log when it lands).
- **Either order with 3469** (events by frame): if 3469 is done, give its
  `frame` from this log and drop its frame-by-frame play for events alone;
  if not, nothing to do (3469 reads the frame from here).

**Out (do not do):**
- Changing when Trails or Snake clears its list: it is the game's choice.
- The one case left: a list cleared and filled again in one frame, past
  its old length, with the same event at the same place. Name it in the
  doc.
- An attached session's game events (3474 does it).
- What `answer` defaults to (3788 does it).

**Estimated size:** about 380 lines (code 150, tests 180, docs 50).

## Implementation steps

1. The guard below, seen to fail.
2. A hook after each frame. `Harness::note_frame`
   (`crates/platform/src/harness.rs:773`) runs on all three paths
   (`frame`, `play_to` and the two frames of a real start). Give the
   Harness an optional function called there with itself, taken out while
   it runs. If that adds more to its public API than it is worth,
   `Script::try_play_each`, `idle` and `play_record` cover the same frames
   from `Headless`.
3. The log and the two signs in `Headless`; `basic.rs`' `keep_events`
   passes length, one event and the tail as three functions.
4. `Headless::events` answers from the log. `Carried` needs no change.
5. Docs. Search the game for `with_events` first: a session of its own
   `GameTools` gets the slower path.

## Acceptance criteria

- [ ] **Guard:** a session test whose stage's list starts over shorter, at
      the same length and longer, between two `new` answers: each new event
      is answered once, in order.
- [ ] Snake over MCP: die, *Again*, step with `answer: "new"`: the second
      run's first `Moved` is there, and `events` has both runs'.
- [ ] A one-off `run` over two rounds of Trails has both `RoundStart`s and
      the first `RoundOver`.
- [ ] Trails' own test of its list passes unchanged.
- [ ] A session played from a record has the same events as one played by
      hand.
- [ ] The time of 10,000 idle frames of Hello, Grid after 1,000 events,
      before and after, is in the notes, and is within 5%.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the log over a growing list, the three restarts, and no stage on
  the stack between two runs.
- Integration: the Snake and Trails cases, in the examples' own tests.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, a `Guard:` line and a `Follow-ups:` line.)*
