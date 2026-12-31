---
id: "3626"
title: "cavern is a finished small game on the website's Examples page: a title, settings, the web build, its card and its place in CI"
type: feature
milestone: "Engine: examples"
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: ["3623", "3625"]
nick_input: none
completed:
---

# 3626 — cavern is a finished small game on the website's Examples page: a title, settings, the web build, its card and its place in CI

> **For 0.3.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.8): this release's demo is a side-view exploration game.

## Context

The step that makes `cavern` 0.3.0's demo (D-2026-12-31.8): what surrounds the
play, and the page people meet it on. `examples/trails` is the pattern for
each part.

## Nick input

None.

## Scope

**In:**
- **The title:** begin, go on from a slot, settings, and how to play, with
  keys named through the keymap. Pause, with the map and "leave".
- **`shuyi.ron`:** targets `desktop`, `web` and `steam-deck`, a `web`
  section (so `pages.yml` deploys it), a `preview` of a recorded play,
  `check_keys` and `notices`.
- **The site's card,** `site/content/examples/cavern.md`, as trails'. It
  claims what the game shows and nothing more.
- **CI:** its golden table in the `determinism` job, and its place in
  `long-run.yml`'s loop.
- **The README:** how to run it, where each engine part is used (the
  design's table), and what isn't there.
- **Size:** the web build's bytes, and the time to the first frame, in the
  notes.

**Out (do not do):**
- Touch controls (3627). A post on News, which is Nick's.

**Estimated size:** about 900 lines (code 350, tests 250, docs and data 300).

## Implementation steps

1. The title, pause and settings.
2. `shuyi.ron`, the web build and the preview.
3. CI, the README and the card.
4. Play it from start to end in the browser pane, and file what is wrong.

## Acceptance criteria

- [ ] The web build plays from the title to the end in the browser pane,
      from the page the site serves.
- [ ] `cargo shuyi check --target all` and `cargo shuyi verify --complete`
      pass, or the notes name the open ticket for each part that can't.
- [ ] A play goes on after the page is loaded again, from the last rest.
- [ ] The notes say how long a first play takes, and why if it is outside
      20 to 30 minutes.
- [ ] A fresh reader checks the card, the README, `en.ron` and the preview,
      and finds nothing named after or taken from an existing game.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration: the title, pause and settings through actions; the whole
  recorded play; the card's page in the site's checks.
- Long run: a bot's play with the heap and the sounds flat.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
