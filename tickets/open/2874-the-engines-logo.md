---
id: "2874"
title: "Shuyi Engine's logo: a mark and a wordmark, the made-with card in colour and in one bit, and a favicon"
type: feature
milestone: After MVP
model: fable-5.2 / gpt-6.3-astra
effort: high
status: todo
blocked_by: []
nick_input: sign-off
completed:
---

# 2874 — Shuyi Engine's logo: a mark and a wordmark, the made-with card in colour and in one bit, and a favicon

## Context

Nick wants an opt-out "Made with Shuyi Engine" card at the start of every
game, as other engines show theirs, and said it "probably needs our own
logo and such" (`docs/decisions.md`, *2026-11-28: games show a "Made with
Shuyi Engine" card unless they turn it off*). The engine has no logo:
nothing under `site/` or anywhere else is one. There is no
`TRADEMARKS.md` (`D-2026-12-19.9`): the README's *The name* holds the
name's few rules (2849).

This ticket makes the logo and the pictures the card is painted from.
3279 builds the card itself and waits for this one.

The name decision (`docs/decisions.md`, *2026-10-14*, the name) holds:
the name is "Shuyi Engine", it is not registered, and "made with Shuyi
Engine" is welcome. Shuyi is also a person's name: the logo is never a
portrait of a person.

## Nick input

**Sign-off:** the session shows Nick three candidate designs with the
`ask-nick` skill, each as the colour card at 1× and 8×, the one-bit card
and the 16-pixel favicon, side by side. Nick picks one, or asks for
changes. His pick and his words go in `docs/decisions.md`. Nothing else
about the logo is his to decide; the drawing is the agent's work.

## Scope

**In:**
- **The mark and the wordmark**, original, drawn for this project:
  - The lettering "Shuyi Engine" is drawn by hand (pixels and paths), so
    no font's license applies. If a font is used after all, it is
    `OFL-1.1` or a code license (ADR-0002 §8), and it gets a row in
    `THIRD_PARTY_ASSETS.md`.
  - It reads at 16×16 (the favicon), at one bit (the Playdate), and on a
    160×90 card.
  - At most four colours plus the background, given as hex in
    `brand/README.md`.
  - Nothing of the game (`AGENTS.md`, rule 4): not Visions of Shuyi's
    title art, its characters, its palette or its look.
  - Not like another engine's mark. The session lays the candidates
    beside the marks of Godot, Unity, Unreal, Bevy, Defold, GameMaker,
    LÖVE, Pico-8 and RPG Maker, and drops one that could be mistaken for
    any of them.
- **`brand/`**, a new folder at the repository's root:
  - `logo.svg`: the mark alone. `wordmark.svg`: the mark and the
    lettering. Each is hand-written SVG, paths on a whole-pixel grid, no
    embedded bitmaps or fonts.
  - `card/made-with.png`: the colour card, 160×90 (16:9, so whole scales
    fill 720p, 1080p, 1440p and 4K). It shows the mark, "Shuyi Engine",
    and "made with" above it, in English, on its own background colour.
  - `card/made-with-one-bit.png`: the same card in two colours, 200×120
    (the Playdate's 400×240 at 2×).
  - `card/*.txt`: each card as a text grid, one character a pixel, with
    the key of characters to colours at its top. The grid is the source;
    the PNG is made from it. A pixel changed in a review reads as a
    changed character.
  - `favicon.svg` and `favicon-32.png`.
  - `README.md`: what each file is, the colours, the space to keep clear
    around the mark, the smallest size it may be shown at, and that the
    files are the project's own under MIT OR Apache-2.0, while using
    them to stand for the project is under the README's *The name*.
- **The website and the README use it:** `site/static/` gets the favicon,
  `site/templates/base.html` links it and shows the wordmark in the
  header; the root `README.md` shows the wordmark at its top.
- **The docs map** (`docs/README.md`) gets a row for `brand/README.md`
  (the `document` skill).
- **Either order with 2849:** if 2849 is done, add the logo's terms to
  the README's *The name*: the logo may be shown unchanged to say a game
  or a tool is made with or for Shuyi Engine; it may not be altered,
  used as another product's logo, or used to suggest the project
  endorses something. If not, nothing to do (2849 writes those terms,
  since the logo exists by then).

**Out (do not do):**
- The card in the engine: painting it, when it shows, turning it off
  (3279).
- The card in the game (`game#1430`).
- A sound or a jingle with the card, or an animated logo: still pictures
  only.
- A "Made with Shuyi Engine" badge for READMEs and store pages, and its
  place on the Assets page (2809 leaves the badge out; a follow-up if
  wanted).
- Registering the name or the logo (`docs/decisions.md`, 2026-10-14: no
  registration).
- Merch, social media banners, a press kit.

**Estimated size:** about 500 lines (code 0, tests 40, docs 160, data 300:
the SVGs and the text grids). Counted from the steps and doubled.

## Implementation steps

1. Read `docs/decisions.md` (2026-10-14 and 2026-11-28),
   `docs/adr/0002-*.md` §8 and 2849's Scope (its clause with 2874).
2. Sketch three different directions as text grids at 160×90 (a mark made
   of a grid of cells, a mark from the letter S, an abstract mark, for
   example). For each, draw the one-bit card at 200×120 and the 16×16
   favicon too.
3. Turn each grid into a PNG with a script in the session's scratch
   folder (not committed: the grids and the pictures are). Lay the three
   candidates beside the other engines' marks and drop one that is too
   near.
4. Ask Nick (`ask-nick`, *Sign-off* above) with the three candidates.
   Record his pick and his words in `docs/decisions.md`.
5. Finish the picked design: the SVGs, both cards, the favicons, and
   `brand/README.md`.
6. Add the favicon and the header wordmark to the website, and the
   wordmark to the root `README.md`.
7. Settle the clause with 2849 (Scope).
8. Run the `run-gates` skill (the website's gate checks the site builds).

## Acceptance criteria

- [ ] `brand/` holds `logo.svg`, `wordmark.svg`, `card/made-with.png`
      (160×90), `card/made-with-one-bit.png` (200×120, two colours
      only), their `.txt` grids, `favicon.svg`, `favicon-32.png` and
      `README.md`.
- [ ] Each PNG is the picture its `.txt` grid describes, pixel for pixel
      (the test below).
- [ ] The colour card uses at most four colours plus its background; the
      one-bit card exactly two.
- [ ] No SVG embeds a bitmap or a font (`<image` and `<text` absent).
- [ ] `docs/decisions.md` has Nick's pick in his words.
- [ ] The website shows the favicon and the header wordmark; the root
      `README.md` shows the wordmark.
- [ ] `docs/README.md` maps `brand/README.md`.
- [ ] The clause with 2849 is settled.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: a test in `crates/xtask` (beside the other repository checks)
  reads each `brand/card/*.txt` grid and its PNG and checks they are the
  same picture, size and pixels; and that the one-bit PNG has two
  colours.
- Property: none.
- Snapshot / integration: none; the website's build gate covers the
  favicon link.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
