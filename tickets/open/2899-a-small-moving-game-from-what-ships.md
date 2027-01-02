---
id: "2899"
title: "An agent asked for a small platformer, shooter or brick-breaker today can build it from what ships: the stage-field skill shows how, with a room CI runs"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2899 — A small moving game from what ships today

## For 0.3.0: what changes here (2027-01-01)

Nick, 2027-01-01 (`docs/decisions.md`, D-2027-01-01.2). Times in brackets are the video's of [`docs/research/first-hour.md`](../../docs/research/first-hour.md). **Where this section and the text below differ, this section holds.**

Answers [2:34–9:40]: the first prompt asks for a car that drives freely, and our skill tells the agent not to build it. Direction kits stay planned; nothing is parked (D-2026-12-21.3).

Before step 1:

a. `docs/modules.ron`: `top-down`, `side-view` and `movers` go from `parked` to `planned`. Check: `cargo xtask check-modules`.
b. `crates/xtask/src/modules.rs`: `check-modules` fails for an answer that is `parked` when none of its tickets' titles starts with `Parked:`. Set every other answer it names to `planned`. Test: one stale answer fails.
c. `skills/shuyi-stage-field/SKILL.md`: strike the paragraph that begins "**Parked:** free movement off the grid", the line "say what is parked, and keep its world ready for it", and the section *What is parked*. The description says "or moves freely off the grid" in place of "(parked)". In their place: "Free movement works today, by hand: see *Free movement today*. Build the game; don't stop to ask."
d. The same file: *Keep a record* and the separate rules crate move under a heading *Before you ship or go online*. Add: "A `TickInput` holds eight seats. More rivals than that are things in your rules, stepped by the same function as the player."
e. The same file, one line each: "Snake-like, trails or taking land: start from `examples/trails`", and "settle what the player does, its speeds and how often things come, before the looks".
f. The example's mover gets a dash on a 10-second cooldown, counted in steps [20:03].

**Done when**, besides the criteria below: the skill, its new section included, is no longer than today's 1,416 words. **Guard:** step b's check.

## Context

The parts a small game of free movement needs already ship: `TickSim`
and `TickDriver` (2137), `Fx`, `FxVec2` and `FxRect` (2139), `Arena<T>`
(2170) and sprites at any pixel. The docs tell an agent the opposite:

- `skills/shuyi-stage-field/SKILL.md` says such a game "is not built
  without telling the person who asked for it what is parked". Its *What
  is parked* lists all free movement, though its own steps 3 and 4 teach
  `FxVec2`, `FxRect` and `Arena` off the grid. It has no worked example.
- `docs/guides/top-down-free.md` says "The engine doesn't build it yet".
  `docs/guides/side-view.md` says the like.

A trial on 2026-12-21 wrote a small scrolling shooter from the shipped
parts: 373 lines in all, about 25 of them the sliding and the overlap
tests. What stays parked (D-2026-12-16.3 and .6) is the engine's own kit:
the movers of 1122, the camera type of 1120 and the controllers. This
ticket documents what ships. It adds and promises none of those.

## Nick input

None.

## Scope

**In:**
- A section in the `shuyi-stage-field` skill, *Free movement today*, with
  short code for each:
  - a mover against tiles, one axis at a time, with `FxRect`: move in x,
    stop at the wall, then move in y;
  - a ball that can't pass through a wall: its step is cut into parts no
    longer than its own size;
  - a camera as an offset in the view, held inside the room and taken
    from each sprite's place;
  - shots and foes in an `Arena`, hit by `FxRect::overlaps`.
- `skills/shuyi-stage-field/example.ron`: a game made by `shuyi new`,
  turned into one small scrolling room with a mover, a wall and a ball.
  CI's `skills` job runs it (`cargo xtask skill-examples`), as it runs
  `skills/shuyi-stage-grid/example.ron`.
- *What is parked* and both guides name only what is missing: the mover
  kit, the camera type and the controllers. Each links the section and
  says a small game can be built now by hand. The skill's `waits_for`
  keeps its open tickets.
- What couldn't be done well by hand goes as a line in 1120 or 1122.
- **Either order with 1122:** if 1122 is done, write the mover and the
  ball on its kit; if not, by hand, and 1122 moves them onto the kit.
- **Either order with 1120:** if 1120 is done, use its camera; if not,
  the offset, and 1120 replaces it.
- **Either order with 3610 and 1119:** each may write the skill's
  `example.ron`. If one of them did, add the room to it; if not, write
  it, and that ticket extends this one.

**Out (do not do):**
- Any new engine API, a template part or a `shuyi add` module.
- An example game: 2738 (parked). Slopes, one-way platforms, coyote time:
  3618.

**Estimated size:** about 450 lines (example 300, docs 150).

## Implementation steps

1. Build the room by hand on a new game, then turn it into `example.ron`.
2. Write the section from that code, then the parked list and the guides.

## Acceptance criteria

- [ ] `cargo xtask skill-examples` makes the room. Its tests walk the
      mover into a wall from four sides without entering it, and send the
      ball at a wall at 40 pixels a step without passing through.
- [ ] A run in the room replays to the same hash at every step
      (`cargo shuyi replay`, or a `tick::replay` test in the example).
- [ ] The room is wider than the screen, and a frame at its far edge
      shows no pixel outside the room.
- [ ] No sentence of the skill or the two guides says free movement can't
      be built today, and each names what is still missing.
- [ ] `cargo shuyi check-skills skills` passes, with the skill under its
      line limit.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- The example's own tests: walls from four sides, the fast ball, the
  replay's hashes.

## Completion notes

*(Filled in by the session that completes the ticket.)*
