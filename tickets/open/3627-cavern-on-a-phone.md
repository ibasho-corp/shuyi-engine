---
id: "3627"
title: "cavern plays on a phone with buttons on the screen"
type: feature
milestone: "Engine: examples"
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3626", "2407"]
nick_input: none
completed:
---

# 3627 — cavern plays on a phone with buttons on the screen

> **For 0.3.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.8): this release's demo is a side-view exploration game.

## Context

What Nick was told of the demo includes touch controls on phones (D-2026-12-31.8).
The engine has none: 2407 plans them as data (a pad and buttons on the
screen, a touch steering them) and as a `web-touch` target.

2407 writes tickets and builds nothing itself. The PR that closes 2407
puts the ids of its on-screen controls and its `web-touch` target in this
ticket's `blocked_by`. If Nick says no to phones' browsers, that PR points
this ticket at the ticket that holds the controls for the app of 4817.

A side-view game asks more of a thumb than a turn game does: a jump held
for its height while the other thumb steers, and a dash beside it.

## Nick input

None. (2407 asks whether a phone's browser is a way to play.)

## Scope

**In:** in `examples/cavern`.

- **Its control set:** left and right on one side; jump, strike and dash on
  the other; the map and pause at the top.
- **A `web-touch` table** in its keymap, and the target in `shuyi.ron`.
- **Room for thumbs:** nothing the player must see is under a control, in a
  wide and in a tall window.
- **A touch script:** the first three rooms played by touches alone.

**Out (do not do):**
- The controls themselves (2407's tickets), swipes, and the store apps.

## Implementation steps

1. The control set and the keymap's table.
2. The layout under the controls.
3. The script, and a play on a phone or the browser pane's phone view.

## Acceptance criteria

- [ ] `cargo shuyi check --target web-touch` passes.
- [ ] The touch script walks the first three rooms, holding a jump while
      steering, and gives the same state as the same actions on a pad.
- [ ] `frame-png` pictures of the controls in a wide and in a tall window.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration: the touch script; the fit of the controls.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
