---
id: "2434"
title: "Cancel windows: an animation state says which frames let which other states interrupt it, and a buffered action fires as a window opens"
type: feature
milestone: "Engine: real time"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2104", "4164"]
nick_input: none
completed:
---

# 2434 — Cancel windows

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Animation Canceling and Responsive Controls. Input Buffering and Coyote
Time are 4164's, split off on 2026-12-21, because they need no animation
states.

2793 lists the moves a fighter's move may cancel into. A top-down action
game or a brawler, whose attacks are 2104's animation states, has no way
to say which frames of one may be interrupted.

## Nick input

None.

## Scope

**In:**
- 2104's states gain `cancel: [{ from, to, into: [states or tags] }]`:
  windows in frames during which listed states may interrupt this one;
  outside them the state finishes. An action in 4164's `ActionBuffer`
  fires on the first step a window opens.
- **Either order with 2793:** if 2793 is done, its moves' cancel lists and
  these windows read the same way, with one check for both. If not, 2793
  builds on these.
- The debug view shows the buffer and the open windows.

**Out (do not do):**
- the action buffer and the grace period themselves (4164);
- motion-input patterns (2793);
- frame data tables (2793);
- rollback (the networking tickets).

**Estimated size:** about 500 lines (code 220, tests 200, docs 80).

## Implementation steps

1. Read 2104 and 4164 and what they shipped (types, files, ADRs) before
   writing anything; where a name below differs from the shipped one, the
   shipped one wins.
2. Add cancel windows to the state data, checked by `shuyi check`.
3. Add the debug lines and the docs.

## Acceptance criteria

- [ ] An attack pressed during another's recovery fires on the first
  step of the cancel window, not before.
- [ ] A state not listed in `into` never interrupts, inside a window or
  out of it.
- [ ] A window past the state's last frame, or one naming a state that
  doesn't exist, fails `shuyi check` with its file and line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: a cancel at a window's first and last frame, and one frame
  either side.
- Snapshot / integration: a combo's replay.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
