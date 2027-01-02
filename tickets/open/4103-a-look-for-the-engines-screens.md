---
id: "4103"
title: "A look for the engine's screens: fonts, a panel frame, a cursor, UI sounds, a backdrop and a transition over the palette themes, in a `.look.ron`, as the first form of 3235's look file"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 4103 — A look for the engine's screens

## For 0.3.0: what changes here (2027-01-01)

Nick, 2027-01-01 (`docs/decisions.md`, D-2027-01-01.2). Times in brackets are the video's of [`docs/research/first-hour.md`](../../docs/research/first-hour.md). **Where this section and the text below differ, this section holds.**

Answers [12:42] and [35:05]. In the new game's title today, 99 % of the picture is one colour; in the video's first play it is 24 %.

**Nick input, decision:** is "bright" the look every new game starts in, in place of the dark terminal, with a dark one a word away? Recommended: yes. Two small files change it. Two of the five live games we measured are dark, the most polished among them, so dark isn't the fault: a picture of one colour is.

- "Three built-in looks: clean, retro and dark sci-fi" becomes "Three built-in looks: **bright** (the template's), **dark neon** and clean." Retro comes later.
- A look also names a display font for titles and big numbers, drawn with an outline and a shadow.
- A look names one `accent` colour that means "go" and is used for nothing else: the title's Play, a question's Yes, the goal card.
- The template's console becomes 80 by 22 cells, 640 by 352 pixels, which fills a wide screen at a whole scale.

Steps to add:

a. Bake one display font from an OFL-1.1 file (a heavy face at about 40 px: capitals are at least 28 pixels high, 8 % of the picture; Jersey 25 at its own size gives half of that) into `templates/shuyi-default/base/crates/game/files/fonts/`, with its line in `THIRD_PARTY_ASSETS.md`. The TTF isn't shipped.
b. `cargo shuyi text-font --outline <1..4>` (`crates/cli/src/text_font.rs`, `dilated` grows the outline by one pixel today). The title uses 3, with a shadow 3 pixels down and a second one of 2 in the accent colour. Check: a picture test at 1 and at 3.
c. `crates/ui/src/look.rs`: `paint_title` draws the backdrop, the name and the play line. A name with a letter the font lacks falls back to cells.
d. The template: `files/game.look.ron`, a backdrop of slowly moving diagonal bands in four colours (still under reduced motion; check: at least 1 % of the pixels change in 0.1 s), a new `files/palette.ron`, and the wide frame in `shuyi.ron`. The grid stage's `AREA`, its tests and the book's cell counts follow.

**Done when**, besides the criteria below: in a new game's first `frame-png`, the largest colour covers at most 55 %, at least 12 colours cover 0.1 % each, and at least 3 % of the pixels are colourful (largest minus smallest channel over 51 of 255). Count every second pixel, in 16 steps a channel. The live games pass this, and the template of today fails it with 99 % in one colour. No limit on brightness. **Guard:** that picture test, in CI's `templates` job.

## Context

Part of the sprint of 2026-12-15 (`docs/ROADMAP.md`, *The sprint of 2026-12-15*; [decision of 2026-12-14](../../docs/decisions.md#2026-12-14-a-one-week-sprint-toward-agent-made-games-that-look-finished)).

Every game's menus look like the same glyph terminal: the template's
`title.rs` draws the name in a box. A styled shell by default is the
cheapest visible improvement.

Colour roles already exist: `crates/assets/src/palette.rs`'s palette
themes, checked by `theme_problems`. This builds on them and adds what
they lack. 3235 plans "one look file restyles every engine screen";
this ticket creates the format, and 3235 (blocked by this one) grows
it rather than adding a second one.

A format that only the engine's screens can read leaves a new game as it
is: nothing says how a `BasicGame` finds its look, or that a template has
one. The template's code is at its cap (`tools/line-budget.ron`: 220 lines
for `blank`), so its look is a data file.

Amended 2026-12-22 (audit): the look also reaches the level select and the engine's title, `BasicGame` reads it from the game's files, and the template ships one.

## Nick input

`None.`

## Scope

**In:**
- A `.look.ron` asset kind: a palette theme by name, font ids, a panel
  frame (2338's nine-slice, 3249's frames), the cursor, menu sound
  names, an optional backdrop picture or tune, and a transition (2339)
  between screens.
- Read by the Options screen, the run screens, the key-bindings screen and
  the level select (`crates/ui/src/screens/levels.rs`).
- **A game gives it as a file.** `BasicGame` reads one look file from the
  game's files if it is there, named in `crates/ui/src/basic.rs` beside
  `AUDIO_RON` and `KEYMAP_RON`. With no such file the screens look as they
  do today. The template ships one that names a built-in look.
- **Either order with 4083:** if 4083 is done, its engine title takes the
  look; if not, 4083 does it.
- **Either order with 3201:** if 3201 is done, its credits screen takes
  the look; if not, 3201 does.
- **Either order with 4102:** if 4102 is done, its HUD takes its colours
  from the look's palette theme; if not, 4102 does.
- **Either order with 4159:** if 4159 is done, the look file may set how
  dark the screen under the pause and the end of a run gets, and the pause
  menu's own rows take the look. If not, 4159 adds the strength where the
  look can read it.
- Three built-in looks: clean, retro and dark sci-fi.
- A `shuyi check` rule, and ADR-0007's parts: a `Format`, a fuzz-style
  test, the golden row (`look: ron`) and the fuzz registry's entry
  (`docs/formats.md`, *Fuzzing*).

**Out (do not do):**
- Per-widget styling. Layout (2329). Shaders (3237).
- Profiles and the layout picker, and reloading a changed look file: 3235.

## Implementation steps

1. Add the asset kind in `crates/assets` with its `Format`, check rule, fuzz-style test, golden row and fuzz entry.
2. Thread the look through `Ctx` to the engine's screens.
3. Ship the three looks and goldens of each screen in each.
4. Read the game's look file in `BasicGame`, and add one to the template's `files/`.

## Acceptance criteria

- [ ] Switching the look changes the pause, options and run-over goldens and nothing in the scene.
- [ ] A guard goes over the screens in `crates/ui/src/screens/` and fails on one whose picture is the same under two looks. It lists Profiles and the layout picker as 3235's.
- [ ] A new game's Options and pause screens, opened in a test, are painted in the look its file names, with no code written, and changing the name in the file changes them. A game with no look file paints as before.
- [ ] `cargo xtask template-lines --check` passes, with no number raised.
- [ ] A look naming a missing font fails `shuyi check` with a problem code.
- [ ] Each built-in look's text has a contrast of at least 4.5 to 1 with the colour behind it: the ratio of their relative luminances, (L1 + 0.05) / (L2 + 0.05), tested over the look's palette in integers.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

Frame-png goldens per look; a check test; a contrast unit test; the guard
over the engine's screens; a new game with and without its look file.

## Completion notes

*(Filled in by the session that completes the ticket.)*
