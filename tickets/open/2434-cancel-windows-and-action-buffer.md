---
id: "2434"
title: "Actions that are remembered and interrupted: an action buffer for any tick game, and cancel windows on animation states that say what may interrupt them"
type: feature
milestone: "Engine: real time"
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2104", "2793"]
nick_input: none
completed:
---

# 2434 — Actions that are remembered and interrupted

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Input Buffering, Animation Canceling, Coyote Time, Responsive Controls,
Hit Stop (the buffer runs through a freeze).

1127 counts coyote time and a jump buffer for the platformer, and 2793
buffers motion inputs and lists the moves a fighter's move may cancel
into. A top-down action game or a brawler gets neither.

## Nick input

None.

## Scope

**In:**
- `ActionBuffer<A>` in the tick kit: a press is kept for a window in
  steps and consumed by the first state that accepts it; it keeps
  counting through 2123's freeze. 1127's jump buffer and 2793's buffer
  use it (one implementation).
- `Grace`: the general form of coyote time, a condition that stays true
  for some steps after it stops holding.
- 2104's states gain `cancel: [{ from, to, into: [states or tags] }]`:
  windows in frames during which listed states may interrupt this one;
  outside them the state finishes. A buffered action fires on the first
  step a window opens.
- The debug view shows the buffer and the open windows.

**Out (do not do):**
- motion-input patterns (2793);
- frame data tables (2793);
- rollback (the networking tickets).

**Estimated size:** about 800 lines (code 400, tests 300, docs 100).

## Implementation steps

1. Read 2104, 2793, 1127 and 2123 and what they shipped (types, files,
   ADRs) before writing anything; where a name below differs from the
   shipped one, the shipped one wins.
2. Write the buffer and `Grace`, and move 1127's and 2793's onto them.
3. Add cancel windows to the state data.
4. Add the debug lines and the docs.

## Acceptance criteria

- [ ] A press 3 steps before landing, with a window of 4, jumps on the
  landing step; with a window of 2 it does not.
- [ ] An attack pressed during another's recovery fires on the first
  step of the cancel window, not before.
- [ ] During a freeze the buffer's count still advances.
- [ ] 1127's and 2793's tests pass unchanged.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the buffer at its window's exact ends; a cancel at a window's
  first and last frame.
- Snapshot / integration: a combo's replay.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
