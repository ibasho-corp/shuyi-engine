---
id: "2433"
title: "Analog input that feels right: radial and per-axis dead zones, a response curve, look acceleration, and input latency measured from the device read to the frame"
type: feature
milestone: "Engine: real time"
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["1121", "3345"]
nick_input: none
completed:
---

# 2433 — Analog input that feels right

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Responsive Controls, Easing Curves (on an axis).

1121 gives analog axes a dead zone setting. Nothing shapes the stick
after it: a curve, an acceleration when held at the edge, an outer dead
zone. 3345 records input latency from the frame's start to the swap, not
from the read.

## Nick input

None.

## Scope

**In:**
- `AxisShape { inner, outer, kind: Radial | Axial, curve: Ease, accel: {
  after, gain } }` per action axis in the keymap's data, with presets
  (`linear`, `precise`, `fast`) a player may pick in the controls
  screen.
- Applied where 1121 turns raw axes into action values, in integers, so
  replays record the shaped value.
- `shuyi perf` reports the steps between an input's read and the first
  frame that shows it, per backend, from a scripted press; a bench caps
  it.

**Out (do not do):**
- gyro and motion aiming;
- aim assist (a game's rule);
- measuring the display's own delay.

## Implementation steps

1. Read 1121, 2405 and 3345 and what they shipped (types, files, ADRs)
   before writing anything; where a name below differs from the shipped
   one, the shipped one wins.
2. Add the shape and its presets.
3. Add the setting to the controls screen.
4. Add the latency number and its bench.
5. Extend the `shuyi-input` skill.

## Acceptance criteria

- [ ] A stick at 10 percent with `inner` at 15 percent reads zero; at
  100 percent it reads full, in every direction (radial).
- [ ] The curve's ends are exact, and a test reaches the acceleration's
  cap.
- [ ] The scripted press shows within the bench's bound of steps.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: both dead-zone kinds at their edges.
- Property: the shaped value never leaves its range.
- Snapshot / integration: the latency bench.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
