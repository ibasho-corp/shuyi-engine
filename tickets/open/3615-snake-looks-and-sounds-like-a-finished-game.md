---
id: "3615"
title: "Snake looks and sounds like a finished pixel-art game, and leads the README and the Examples page"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3615 — Snake looks and sounds like a finished game

## Context

The README says the engine is for games "drawn as pixel art". No public
example shows it. In the three examples (`examples/hello-grid`, `snake`,
`trails`), the template and the tutorial's last step, the audit of
2026-12-21 found no use of music, a screen shake or flash, an easing
curve, or a screen transition other than a cut:

- Snake's and Trails' `files/audio.ron` have `music: []`.
- Snake is drawn by the grid kit's glyph skin, so its board, snake and
  food are letters (`examples/snake/README.md`, *Real time on a grid*).
- Hello, Grid's README says of its picture: "the tileset is the font's
  glyphs".

Nick, 2026-10-30 (`docs/decisions.md`, *real demos*): "we need better
demos. hello, grid is garbage it's too easy and simple. now that our
engine is growing robust we can have real demos, like snake or pac-man."

Why Snake: Nick named it, it is on the short path, its own code is 780
lines (`cargo xtask template-lines examples/snake`), and it needs no
parked work. The engine's parts are there: clips on sprites (2231, 2359,
both done), and `Ctx::shake` and `Ctx::flash` (4153, done).

## Nick input

None. If the look needs a second opinion, put the before and after
pictures in the PR.

## Scope

**In:**
- **Sprites:** the board, the snake (head, body, turns, tail) and the
  food are small tiles, painted by the grid kit's `SpriteSkin`. They are
  our own, or CC0 and listed in `THIRD_PARTY_ASSETS.md`. At least one is
  an animation clip. The letters stay as an option a player can pick, and
  tests still read the scene.
  - Its one-bit look for the Playdate stays readable
    (`palette@onebit.ron` and the target's picture).
  - **Either order with 2300:** if 2300 is done, start from its
    placeholder art where it fits; if not, draw the tiles here (2300
    doesn't change Snake).
- **Sound:** a sound for a turn, a bite, a faster step and the end, and
  one music track of our own or CC0.
  - **Either order with 2384:** if 2384 is done, `audio.ron`'s music cue
    plays through `run_game`; if not, leave the music out and say so in
    the notes (2384 then adds Snake's track, since the short path plays
    none before it).
- **Feel:** a shake or a flash when the run ends, an eased move of the
  food or the score, and one screen transition. Each goes through an
  engine call and respects the player's settings for motion, shaking and
  flashing.
- **It leads:** Snake's new `preview.png` is the README's picture and the
  first card of the Examples page.
  - **Either order with 2887:** if 2887 is done, its *The first example*
    already names Snake, so change the picture only; if not, change the
    picture and leave the words to 2887.
  - **Either order with 2897:** if 2897 is done, the home page's picture
    and the shared picture become Snake's; if not, nothing to do (2897
    picks it).
- **What the engine makes hard is a finding.** Each place where Snake
  has to work around the engine becomes a ticket, listed in the notes.

**Out (do not do):**
- New rules, levels or modes. A record of today's playthrough plays the
  same: the golden table's rules don't move.
- Maze Chase (2776), and any new kind of game (`D-2026-12-16.3`).
- Hello, Grid and Trails.
- Art or sound from Visions of Shuyi, or any whose license isn't
  permissive.

**Estimated size:** about 700 lines (code about 280, tests about 230, data and docs about 190), art and sound files aside.
**Split:** past 1,000 lines, split off the sound part. The look goes first.

## Implementation steps

1. Take pictures of today's title, board and end for the PR.
2. The tiles and the skin, with the option for letters.
3. The sounds and the feel, each with a test that the event asks for it.
4. The preview, the README, the Examples page and Snake's own README.
5. Read the eval task that has Snake as its reference
   (`evals/tasks/snake.ron`): its checks still pass, and its reference is
   still short.

## Acceptance criteria

- [ ] Snake's default look is sprites, with at least one clip playing. A
      setting brings the letters back.
- [ ] A turn, a bite, a speed-up and the end each play a sound. The music
      plays, or the notes say that it waits for 2384.
- [ ] The end of a run shakes or flashes, and does neither with that
      setting off (tests).
- [ ] The playthrough's record gives the same hashes as before.
- [ ] Every art and sound file is our own or in `THIRD_PARTY_ASSETS.md`.
- [ ] The README's picture and the Examples page's first card are
      Snake's.
- [ ] The notes list each workaround with its ticket, or say there was
      none.
- [ ] `cargo xtask eval-grade evals/tasks/snake.ron examples/snake`
      passes as before.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: which tile each part of the snake gets, for every pair of
  neighbours.
- Property: none.
- Snapshot / integration: a picture of the title, the board and the end
  in color and one-bit, and the playthrough's record unchanged.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
