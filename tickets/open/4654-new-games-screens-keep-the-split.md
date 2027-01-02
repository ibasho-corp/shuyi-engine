---
id: "4654"
title: "The template's and the examples' screens paint through skins, and their games turn on the screen split lint"
type: feature
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2579"]
nick_input: none
completed:
---

# 4654 — New games keep the screen split

## Context

2579 added `lint`'s screen split (`SH2105`, `shuyi.ron`'s
`screen_skin`): an `impl Screen`'s `draw` is one call,
`paint(ctx, &self.view(ctx), buf);`, and a logic file names no frame type
(`AGENTS.md` rule 9, the `shuyi-screen` skill). No new game or example
turns it on yet. Run on them on 2579's branch, it found:

- `templates/shuyi-default/base/crates/game/src/title.rs`: `draw` paints
  in place, and the file names `EngineColor`, `Cell`, `Rect` and
  `BoxStyle`.
- `templates/shuyi-default/flow/crates/game/src/stages/flow.rs`: nothing
  (it forwards to the stage it holds).
- `templates/shuyi-default/stages/top-down-grid/…/top_down_grid.rs`:
  `draw` prints the turn in place.
- `examples/hello-grid/src/screens.rs`: the talk screen's painter takes
  the speaker beside the view, and `Leave`'s takes the palette, not
  `ctx`.
- `examples/hello-grid/src/screens/stage.rs`: `draw` calls two painters;
  the file names `Rect`.
- `examples/snake/src/screens.rs` and `examples/trails/src/screens.rs`:
  every screen paints in `draw`.

## Nick input

None.

## Scope

**In:**
- The `blank` template and its stages: each screen is logic, a view and a
  skin in its own file (`crates/game/src/skin/…` or `<name>/glyph.rs`),
  and `base/shuyi.ron` has a `screen_skin` part, so a new game's `lint`
  holds the split.
- Hello, Grid!, Snake and Trails the same, each with the part.
- The template's line budget (`tools/line-budget.ron`) holds: if the
  split costs lines a new game can't afford, the shared part goes in the
  engine (`write-ticket`, step 4).

**Out (do not do):**
- Changing what any screen looks like: its snapshots and pictures stay.
- Changing the lint's rules (2579).

**Estimated size:** about 900 lines (code 800 moved, docs 100).

## Implementation steps

1. Split the template's `title.rs` and `top_down_grid.rs`; add the part to
   `base/shuyi.ron`; bless `plans.golden`.
2. Split Hello, Grid!'s screens: the speaker goes into the talk screen's
   view, and each painter takes `ctx` first.
3. Split Snake's and Trails'.
4. Run `shuyi lint` in a fresh `blank` and `grid` game and in each
   example.

## Acceptance criteria

- [ ] `shuyi lint` passes with a `screen_skin` part in a fresh game of
      each template and in each example.
- [ ] No snapshot or picture changes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration: CI's `templates` job runs the new game's `lint`; each
  example's `shuyi.ron` is checked by a test that runs the scan on it.

## Completion notes

*(Filled in by the session that completes the ticket.)*
