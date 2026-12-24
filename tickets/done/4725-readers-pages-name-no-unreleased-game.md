---
id: "4725"
title: The pages readers see leave out a game that isn't out yet, and say 0.1 runs in real time on a grid too
type: infra
milestone: MVP
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-24
---

# 4725 — The pages readers see leave out a game that isn't out yet, and say 0.1 runs in real time on a grid too

## Context

Nick, 2026-12-24 (`docs/decisions.md`, D-2026-12-24.3 and D-2026-12-24.4):
the game the engine was built for stays low profile until it releases, so
no page a reader of the engine sees names it. And 0.1 isn't for turn-based
games alone: Snake and Trails run in real time on a grid.

## Nick input

None.

## Scope

**In:**
- The name, its repository's links and what identifies it leave the README,
  `CONTRIBUTING.md`, `site/`, the guides, `docs/` that readers follow, the
  examples, the evals and what a published crate carries.
- The done tickets' titles and `Behaviour:` lines that the changelog and
  the change feed carry are reworded at their source.
- What 0.1 is for, in the README, the book and the roadmap.
- A guard over all of them.

**Out (do not do):**
- Tickets' bodies, the ADRs, the research, `docs/carve.md`,
  `docs/releasing.md`, `AGENTS.md`, older decisions, and the tools that need
  the repository's name to work (`tools/games.ron`, `game_green.rs`,
  `tickets.rs`).
- The "not yet released" wording: 4724's.

## Implementation steps

1. Reword each page.
2. `crates/xtask/src/unnamed.rs`: the one list of names; `check-docs` reads
   the files with it, `changelog` the tickets' parts, and `changes` writes
   its feed without them.

## Acceptance criteria

- [x] `cargo xtask check-docs` passes, and fails on a reader's file that holds the name, across a line's end too.
- [x] `cargo xtask changelog` fails on a done ticket whose title, lines or migration block holds it.
- [x] The change feed holds it in no entry, an earlier build's included.
- [x] The README, the book and the roadmap say 0.1 is for pixel-art games on a grid, turn-based or in real time.
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the name in each way it is written; a reader's file and a file of
  the engine's process; each part of a ticket the changelog carries; the
  feed's new and earlier entries.

## Completion notes

- The list is `NAMES` in `crates/xtask/src/unnamed.rs`. A message gives the
  file and the line, never the name.
- The change feed can't be reworded at its source alone: it keeps the
  entries it has published, and a commit's subject can't change. So
  `cargo xtask changes` writes "the game" in their place, and the live feed
  is clean after the next build of the site.
- The roadmap is a reader's page, as the README and the book link it: its
  mentions say "the game" too, in brackets inside a quote.
- When the game is out, its entry leaves `NAMES`.

Guard: `unnamed::run` in `cargo xtask check-docs` reads every file readers see, and `named_tickets` in `cargo xtask changelog` every part of a done ticket it prints
Follow-ups: none
Breaking: none
Book: the front page says what this release is for.
Skills: none, SH0006's page only changed its example's name.
