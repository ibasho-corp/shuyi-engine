---
id: "3602"
title: "delve's pictures: corridor pieces per slot for each floor's look, monsters from the front and the town's places, drawn for it from text sources and checked complete"
type: feature
milestone: "Engine: examples"
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3601", "3603", "2743"]
nick_input: none
completed:
---

# 3602 — delve's pictures

## Context

- Nick's decision of 2026-11-28 (`docs/decisions.md`): delve is first
  person "with graphics". The design (3601) says the look: the palette,
  the frame, the corridor pictures per slot, the monsters from the
  front.
- 2743 (unparked) builds the picture skin: `PictureSkin` paints a
  `CrawlView`'s slots from a `crawlskin` file (pictures per slot: walls,
  doors, floors and ceilings at each depth and side), with a check that
  reports missing pieces (`GameTools::check`). 2749 paints battles with
  enemy pictures from the front.
- **The pictures are ours**, made for delve (`AGENTS.md` rule 7: no
  third-party art). An agent draws them as **text sources**: each
  picture a grid of characters, one per palette colour, which a tool of
  the example turns into the PNG files the game loads. Both are committed, so
  a picture is reviewed and changed as text. `examples/trails` makes its
  one tile the same way in spirit (its `files/tile.png`, "made here,
  ours").
- `grep -rnw` over `tickets/open` for `pixel grid`, `.pix`: none plans
  such a format for the engine. It stays the example's tool, not an
  engine format (ADR-0007 would ask for a `Format`, a fuzz-style test and
  a fixture; a follow-up may make it one if another game wants it, and
  3605's completion notes say whether).

Amended 2026-12-22 (audit): the pictures are checked on a contact sheet
and a test map, as delve has no screens yet; the battle snapshots are
3605's.

## Nick input

None. (Nick signed off the look in 3601's design.)

## Scope

**In:** in `examples/delve`.

- **`art/`**: the text sources, one file per picture, with a palette
  legend at the top (characters to `palette.ron`'s colours, `.` for
  clear).
- **`examples/art.rs`** (`cargo run -p delve --example art`): reads
  `art/`, writes `files/pictures/*.png`, and fails on a character not in
  the legend, a ragged row, or a size other than the one its kind needs.
  CI's delve test checks the PNG files equal what the tool makes (no drift).
  It writes a contact sheet too, for review: every corridor piece per
  look, every monster, every place.
- **The corridor:** for each look the design names (the fixed floor's
  and each deeper floor's), every slot piece 2743's skin asks for at
  depths 0–3, left, centre and right: walls, doors (shut and open), the
  floor and ceiling, and the specials the design uses (stairs up and
  down, a dark cell, a chest). 2743's missing-pieces check passes with
  no missing piece. `mirror: true` may serve the right side.
- **Monsters:** one picture from the front per monster the design lists,
  at the size 3601's look section gives (if it gives none, choose one
  that fits the 400 × 240 frame, and add it to the design); an
  "unknown" silhouette per kind of shape.
- **The town:** a picture per place (inn, shop, temple, hall) behind its
  menu.
- **Others in the corridor:** a small figure the view shows for another
  party in a seen cell (2742's things in cells), one per depth.
- `files/crawlskin.ron` (2743's format) naming every piece.
- **The one-bit look**, if 3601 says delve goes to the Playdate: each
  picture's one-bit form, as snake's `palette@onebit.ron` does for
  colours.
- A snapshot per look of 2743's `PictureSkin` painted on a small test map,
  for review.

**Out (do not do):**
- Snapshots of delve's own screens, a battle with each floor's monsters
  among them (3605 does them).
- An engine format for text pictures (above).
- Animation beyond 2743's steps and turns (its `CrawlMotion`).
- Third-party art of any license.

**Estimated size:** about 900 lines of hand-written data and tool (the
tool 200, its tests 100, the sources counted as data 600; the PNG files are
generated and not counted).

## Implementation steps

1. Read 3601's look section, and 2743's `crawlskin` format and its slot
   sizes.
2. Write the tool and its tests, with the contact sheet.
3. Draw the fixed floor's look first and check it as `PictureSkin` paints
   it on the test map, then the others, the monsters and the town.
4. Snapshots; the README's "Pictures" section (how to change one).

## Acceptance criteria

- [ ] 2743's missing-pieces check passes for every look.
- [ ] Every monster and place in the design has its picture.
- [ ] The tool refuses a bad source with its file and line; CI fails a
      PNG that differs from its source.
- [ ] A snapshot of each look on the test map and the contact sheet exist,
      and a reviewer finds nothing in them copied from another game.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not (2871).
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not.
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the tool's refusals; a source to PNG round trip.
- Snapshot: `PictureSkin` on the test map, one per look.

## Completion notes
