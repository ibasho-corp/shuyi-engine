---
id: "4913"
title: "The arena start can be a shooter: shots, a level and a choice of what to become"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3628", "4912"]
nick_input: none
completed:
---

# 4913 — The arena start can be a shooter: shots, a level and a choice of what to become

> **For 0.3.0** (Nick, 2027-01-02, `docs/decisions.md`, D-2027-01-02.1).

## Context

A tank shooter was one of the four games kept that evening ([`docs/research/first-hour.md`](../../docs/research/first-hour.md)): aim
with the mouse, shoot shapes and rivals, gain levels, and choose what the tank
becomes. Our arena start (3628) only grows.

## Nick input

`None.`

## Scope

**In:**
- A question `arena` in the template: `grow` (3628's game, the default) or
  `shoot`.
- `shots.rs`, and `files/kinds.ron`: each kind's level, barrels (angle, speed,
  damage, wait) and what it can become.
- The choice appears beside the player while the game runs on, by the keys 1 to
  4 or a click.

**Out (do not do):**
- Patterns of shots as data (2186), which takes these over later.
- Names, shapes or numbers of an existing game.

**Estimated size:** about 900 lines (code 550, tests 250, docs 100).

## Implementation steps

1. `templates/shuyi-default/stages/arena`: the question and the part, over the same rules file.
2. `shots.rs`: circles against circles, by hand, at most 200 shots. Aim comes from 4912.
3. `files/kinds.ron`: six kinds to start, each with its numbers' least and most in the comment, as in the tuning file.
4. The choice's view and skin.
5. `tools.rs`: a pilot that shoots at the nearest thing. `playtest.ron`: over 200 seeds it makes a first kill within 60 s at the median, and reaches the first choice before its first death in at least 70 % (first guesses: set them once).
6. CI: the `templates (arena)` leg also makes the `shoot` one. Bless `plans.golden`.

## Acceptance criteria

- [ ] A new kind is one entry in one file, and shows with no compile.
- [ ] Both playtest limits hold in CI.
- [ ] A record replays to the same hash on desktop and wasm32.
- [ ] `--set arena=grow` gives the same files as 3628 does.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: a shot that hits two things in one step; a choice made twice.
- Integration: the playtest and the scenarios of the `shoot` start.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
