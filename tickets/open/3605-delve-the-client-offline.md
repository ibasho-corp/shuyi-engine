---
id: "3605"
title: "delve's screens, offline: the title, the hall, the town, the corridor in pictures with the automap and the party, battles, and a world of bots in the same process, on desktop and the web"
type: feature
milestone: "Engine: examples"
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3604", "3602", "2743", "2744", "2749", "3272"]
nick_input: none
completed:
---

# 3605 — delve's screens, offline

## Context

- Nick's decision of 2026-11-28 (`docs/decisions.md`): delve is first
  person with graphics, played in a shared world. As trails did (2788
  before 2790), delve first plays offline: one player in a world of
  bots run in the same process, through the same `WorldClient` path the
  online game uses (3603's `Offline`). 3607 adds the server.
- It builds on 3603 and 3604 (the rules and `Offline`), 3602 (the
  pictures and `crawlskin.ron`), 2743 (`PictureSkin` and `CrawlMotion`),
  2744 (`MapWidget` and the map screen), 2749 (the battle screen:
  `BattleScene`, `BattleSkin`, the party panel for one to eight, the
  paced log), and 3272 (`ChatPanel` over 2766's `MessageLog`, used here
  for the world's messages: steps, finds, a level up).
- **Screens read the client's view, never the world:** the screen holds
  a `WorldClient<Delve>` and paints its `View`; it sends commands. So the
  same screens play online in 3607 with only the transport changed.

## Nick input

None.

## Scope

**In:** in `examples/delve`, the `window` feature (as trails').

- **Title:** the name, "Play alone" (offline) and, from 3607, "Play
  online"; how to play, with keys named through the keymap.
- **The opening:** 3601's scene, shown before a new character's first
  step (ADR-0033: "dialogue over the labyrinth's view before the first
  step").
- **The hall:** making a character (2747's making screen with delve's
  callings), forming a party (a list of characters in town, invite,
  accept).
- **The town:** a menu per place over its picture (3602), with the
  shop's, inn's and temple's menus from 3604's commands.
- **The corridor:** the `PictureSkin` view of the party's `CrawlView`
  with `CrawlMotion` for steps and turns; other parties as figures; the
  party panel (2749's); a compass if the party has one; the message log
  (`ChatPanel`, styles for the world's lines); the automap (`MapWidget`)
  in a corner and as a screen.
- **Battles:** 2749's battle screen over the corridor, with 2797's time
  to choose shown as the design says, and each member's pick marked.
- **Snapshots** (`frame-png`) of the corridor in each look and of a battle
  with each floor's monsters, for review; 3602's pictures are checked on a
  test map only.
- **Pause** over it, with "Leave to title" (offline, the world is
  dropped; nothing is saved offline, said on the title screen).
- **Files:** `keymap.ron` (moves, turns, Confirm, Cancel, the map, talk,
  pause; never a key in code), `palette.ron` (and the one-bit look if
  3601 says), `audio.ron` and the design's sounds.
- **`shuyi.ron`:** targets `desktop`, `web`, `steam-deck` (and
  `playdate` if 3601 says) at 400 × 240, a `web` section (so `pages.yml`
  deploys it), a `preview` (an APNG of bots walking and fighting),
  `check_keys`, `notices`.
- **CI:** delve's golden table in `ci.yml`'s `determinism` job beside
  trails', and delve in `long-run.yml`'s loop.
- **README** and **site card** (`site/content/examples/delve.md`), as
  trails'.
- **Either order with 3536:** if 3536 is done, add `delve` to CI's
  `export-games` job as 3536 gave snake; if not, nothing to do here (3536
  then adds delve beside snake).

**Out (do not do):**
- Online play, sign-in, chat with people (3607).
- Saving an offline world (offline is a way to learn the game; the
  title screen says nothing is kept).
- The 3D skin (2753, parked).

**Estimated size:** about 1,500 lines (code 850, tests 450, data and
docs 200).

**Split:** past 1,000 lines, split off the hall and the town's screens
into a new ticket that 3607 then also waits for; until then a new
character is made with the design's defaults and the town is one menu.

## Implementation steps

1. Read `examples/trails`' screens and tests, 2743's, 2744's and 2749's
   widgets and screens, and 3603's `Offline`.
2. Title, opening, pause.
3. The corridor: skin, motion, panels, log, automap.
4. Battles.
5. The hall and the town.
6. Files, `shuyi.ron`, CI, README, site card, preview.

## Acceptance criteria

- [ ] `cargo run -p delve` plays alone on desktop: make a character,
      go down, fight, find a chest, come back up and rest; `cargo shuyi
      web --release` builds and the page plays in the browser pane;
      `cargo shuyi check --target all` passes.
- [ ] Screens are tested through the view and the state, never cells:
      title → opening → hall → town → corridor → battle → town, and the
      pause menu.
- [ ] Snapshots of each look and of a battle with each floor's monsters
      exist, and a reviewer finds nothing in them copied from another game.
- [ ] Every corridor piece shown in a scripted walk of the fixed floor
      is a piece from `crawlskin.ron` (2743's check passes in the
      game's test).
- [ ] `cargo shuyi check-keys` and `check-text` pass.
- [ ] Nothing in delve's name, text, files or look names or imitates
      another game (a reviewer reads `en.ron`, the README, the site card
      and the preview).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not (2871).
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (2870).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass, `wasm` and `web-render` included.

## Tests required

- Integration: `tests/it/` as trails' (screens, a playthrough, files, a
  snapshot of the view, the tools' contract).
- Record: a played session (`tests/records/`) replays to the same hash.
- Long run: `long/bots-delve.long.ron`: the heap and sounds stay flat.

## Completion notes
