---
id: "4819"
title: "A game has a console for tall screens beside its wide one, and check says where a phone's text or touch areas are too small"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2323", "2376", "3231"]
nick_input: none
completed:
---

# 4819 — A game has a console for tall screens beside its wide one, and check says where a phone's text or touch areas are too small

> **For 0.3.0** (Nick, 2026-12-30, `docs/decisions.md`, D-2026-12-30.7): phones are in this release.

## Context

1. **The request:** a request from the game Tarrowby Idle
   (https://github.com/ibasho-corp/tarrowby-idle), played with the pointer
   alone on the desktop and the web, which wants to ship on iPhone first
   and Android second. The request is this engine ticket, one of the seven
   that split 3015 (parked): 4817, 4818, 4819, 4820, 4821, 4822 and 4823.
2. **The job:** the same game shows a tall layout on a phone held upright
   and its wide one on a computer, and its author sees a phone's problems
   without owning one.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** `GameData::console()` gives one `ConsoleSpec` for
   every screen. 2376 lets it grow by whole cells from there, and 2323 lets
   the player pick a bigger text. Neither gives a game another console for
   another shape. A console of 160 by 45 cells of 8 by 16 pixels, on a
   phone's screen 393 points wide, gives lines about 5 points high upright,
   and about 9 on its side.
5. **An example from another genre:** a card game with its hand under the
   table on a phone and beside it on a monitor; any desktop game whose
   window is pulled tall and narrow.

## Nick input

None.

## Scope

**In:**
- **A console per shape:** `ScreenShape { Wide, Tall }` in
  `shuyi_ui::frame::console`, from the window less its safe area, and
  `GameData::console_for(&self, shape: ScreenShape) -> ConsoleSpec`,
  `self.console()` by default, so a game that says nothing draws as before.
  `BasicGame` gets the same choice.
- **The change while it runs:** when the shape changes, the next frame has
  the new console. Screens lay out from the buffer's size, so they redraw; a
  press held at that moment is let go. 2376's growth and 2323's text sizes
  start from the console of the shape in use. From 2376 (done): `Game`
  keeps that start as `own_console`, and `remake_buffer` makes the buffer
  from it.
- **Upright first:** upright is what the phones' exporters (4817, 4822)
  allow unless `shuyi.ron`'s `export` part says both.
- **Phone screens as data:** a profile's `display` gains a list of screens,
  each with a name, its pixels, its density and its insets. `ios.ron` gets
  three (the smallest phone sold, a middle one, the largest) from Apple's
  pages, each with its source in a comment; `android.ron` three from
  Google's.
- **Touch areas:** a profile's `input` gains the side of the smallest touch
  area: 44 points for `ios`, 48 for `android`. 0, the default, checks
  nothing.
- **The checks:** `check --target` and a harness helper draw each screen the
  game names at each of the profile's phones. A problem code (`explain`)
  names the screen, the phone and the place of:
  - text smaller in points than the profile allows, at the player's first
    text size and at the largest (2323);
  - a hit area smaller than the smallest touch area, or outside the safe
    area.
- **`frame-png`** takes a phone's name and draws its frame, the unsafe parts
  shaded.

**Out (do not do):**
- a game's tall layout itself;
- the insets of a real device: 4818;
- drawing at the window's own resolution (3231).

**Estimated size:** about 1,000 lines (code 500, tests 350, docs 150).

**Split:** past 900 lines, split off the checks of touch areas and text into
a new ticket.

## Implementation steps

1. `ScreenShape`, `console_for`, and the change while the game runs.
2. The profiles' new fields and the phones' screens.
3. The checks and their problem codes, then `frame-png`.
4. An example with a wide and a tall console.

## Acceptance criteria

- [ ] The example, resized from wide to tall in the harness, shows its tall console on the next frame, its state unchanged.
- [ ] A game that names no console for tall screens gives the same frames as before.
- [ ] A hit area of 43 points is reported on `ios`, and one of 44 isn't.
- [ ] An area under the notch is reported, with the phone's name.
- [ ] The text check runs at the smallest and the largest text size.
- [ ] `frame-png` draws the example on every phone of both profiles, headless.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the shape from a window and insets, a square one too; points from pixels and density; the edges 43 and 44.
- Property: the console of any window fits that window.
- Snapshot: the example, wide and tall.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line.)*
