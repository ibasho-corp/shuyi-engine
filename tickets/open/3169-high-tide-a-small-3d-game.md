---
id: "3169"
title: "high-tide: a small 3D game with a goal, a win and a loss, played in the browser from the website's Examples page"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3108"]
nick_input: none
completed:
---

# 3169 — high-tide: a small 3D game with a goal, a win and a loss, played in the browser from the website's Examples page

> **For 0.4.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.6): a first 3D demo game is on the website's Examples page by this release.

## Context

Nick, 2026-12-31 (`docs/decisions.md`, D-2026-12-31.6): "by 0.4.0 we should have a
first demo 3D game on our examples page". 3108's `courtyard` is a place to
walk in, with no goal and no end, and it carries two templates and two
guides already. This ticket makes the game, on what 3108 leaves.

**Why a new small game, not delve in 3D.** 2753 draws a labyrinth's rules
in 3D, and delve is the game with such rules. Counted on 2026-12-31 along
`blocked_by`, delve's offline screens (3605) and 2753 are 41 open tickets
together. This one and all it waits for are 15, and 6 of those are in
0.3.0. Delve also moves in whole cells, so it would show neither free
movement nor 3D collision. 2753 stays as it is, for when delve is built.

**The game,** a first idea the worker may better: a small walled village on
a hill, seen in third person, and the tide is coming in. Six bells hang in
it. Ring them all and climb the tower before the water reaches you. The
water is the clock: it rises by the step, slows the player's way down
first, and ends the play when it closes over them. It needs no foes, no
fighting and no figure but the player's.

`high-tide` is a working title. Nothing in it is named after or taken from
an existing game.

## Nick input

None.

## Scope

**In:** `examples/high-tide`, laid out as `courtyard`.

- **The rules:** 3105's mover, the bells and the tower's top as places the
  player enters, and the water's height as a function of the step, all in
  fixed point. Won: six bells and the top. Lost: the water over the
  player's head.
- **The camera:** 3106's orbit, and a first-person look the player may
  switch to.
- **The village:** one glTF scene, made for it and released CC0-1.0, or
  under a permissive licence recorded in `THIRD_PARTY_ASSETS.md`. Steps, a
  ramp, roofs one can walk on, and more than one way up.
- **The screens:** a title, how to play, the bells rung and the water's
  mark while playing, a won and a lost screen with the time, and again.
- **Sounds:** a bell, steps and water, as `.sfx.ron` recipes (ADR-0144).
- **A bot** that rings the bells along a fixed way, so a change that makes
  the game impossible to win fails a test.
- **The site's card,** the web build, `shuyi.ron` and CI, as the other
  examples have.
- **What it costs:** the web build's bytes, and the frame time on the
  desktop and in the browser, in the notes.

**Out (do not do):**
- New engine parts: what is missing is a ticket.
- Foes, fighting, saves, a second village, and HD-2D (3107).

**Estimated size:** about 1,400 lines (code 650, tests 400, data and docs 350).

**Split:** past 1,000 lines, split off the site's card, CI and the measurements into a new ticket, which is 0.4.0's too.

## Implementation steps

1. The rules with the village as boxes, and the bot.
2. The village's scene and the camera.
3. The screens and the sounds.
4. The web build, the card and CI; play it to a win and to a loss.

## Acceptance criteria

- [ ] The bot wins, and a player who stands still loses, each at the same
      step in every run, natively and on wasm32.
- [ ] A recorded win replays to the same hash.
- [ ] The web build plays to a win and to a loss in the browser pane, from
      the page the site serves.
- [ ] `frame-png` pictures of the village at three heights of the water.
- [ ] Every asset not made here is in `THIRD_PARTY_ASSETS.md`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the water by step; each bell once; won and lost in one step.
- Integration: the bot, the replay, the pictures and the screens.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
