---
id: "4917"
title: "A jump, a fall and a shadow in a game seen from above, as a page with an example"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2899"]
nick_input: none
completed:
---

# 4917 — A jump, a fall and a shadow in a game seen from above, as a page with an example

> **For 0.3.0** (Nick, 2027-01-02, `docs/decisions.md`, D-2027-01-02.1).

## Context

A falling-floor game in [`docs/research/first-hour.md`](../../docs/research/first-hour.md) lets the player run, jump and fall through
several floors, seen from above. Nothing in our docs says how: 2899's text on
free movement never mentions height.

## Nick input

`None.`

## Scope

**In:**
- A page beside `skills/shuyi-stage-field/SKILL.md`, which may not grow, and
  its compiled example.

**Out (do not do):**
- A new engine interface. If the example needs one, stop and write a ticket.
- A view from behind (0.4.0).

## Implementation steps

1. The page: height and its speed as two `Fx` in the rules; the figure is drawn raised by it, and its shadow stays where it stands.
2. Floors as a list: the one below is drawn at 80 % of its size, darker, through the holes.
3. The example, at most 350 lines: two floors whose tiles crumble 60 steps after the first touch, eleven computer players, the last one standing wins.
4. One line in the skill that points to the page.

## Acceptance criteria

- [ ] A tile breaks exactly 60 steps after the first touch.
- [ ] A fall lands on the next floor, and off the last one it ends the run.
- [ ] A record gives equal hashes on desktop and wasm32.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- The example's own tests for each criterion; `cargo xtask check-skills` compiles it.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
