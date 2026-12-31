---
id: "3206"
title: "A grid Viewport (cursor, camera, view and map size kept together), reading-order cycling over tiles, and walk progress beside walk::steps"
type: feature
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
completed: 2026-12-31
blocked_by: []
nick_input: none
completed:
---

# 3206 — A grid viewport, reading-order cycling and walk progress

## Context

A request from the game.

1. **The game ticket:** game#1217, which moves its battle screen, AI
   phase, flight and cinematic walks onto these once this lands
   (`github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1217-the-battles-cursor-camera-and-walks-on-the-kits-viewport.md`).
   It is not a blocker of this one.
2. **The job in one sentence:** move a cursor over a grid map bigger
   than the screen with the camera keeping up, jump it to the next of a
   set of tiles, and know where a piece walking a path is.
3. **The friction numbers:** no friction review; the game/engine
   boundary audit of 2026-11-03. The game wires `grid::Cursor` and
   `grid::Camera` together by hand (about 30 lines) and re-derives the
   tile reached, arrival and tiles entered from `walk::steps` at five
   sites (about 20). Here, `toy/grid.rs` pairs `Cursor::step` with
   `Camera::follow` (lines 607 to 613), tests `steps(..) + 1 >= len`
   (666) and takes `path.get(steps(..))` (555); Hello, Grid
   (`examples/hello-grid/src/screens/stage.rs`) does the last two (124,
   299 to 300). Both match `UiAction` onto `Dir` by hand (toy 678 to
   681, Hello, Grid 308 to 311).
4. **The generic shape** (grid kit, `shuyi_ui::grid`): a `Viewport`
   holding a `Cursor`, a `Camera`, the view's size in tiles and the
   map's, whose moves keep the camera following; `cycle`, the next or
   previous of a set of tiles in reading order (row by row), wrapping;
   and three free functions of walk progress beside `steps` and `gait`.
5. **Examples that aren't tactics:** a picross or crossword bigger than
   the screen (the cursor steps, the camera keeps up, "next empty cell"
   cycles in reading order); a roguelike's look mode cycling through
   what is in sight; a board game's token walking its squares, with a
   step sound per square entered.

Hello, Grid's `StageScreen::point` (`screens/stage.rs:291`) builds a whole
`MapScene`, and in the Tiles look a new `SpriteSkin`, to turn the
pointer's pixel into a tile, on every frame the pointer is over the
window, still or not. It is cheap on a 12 × 10 map, but new grid games
copy it.

Amended 2026-12-22 (audit): Hello, Grid looks for the tile under the
pointer only on a frame the pointer moved or was let go.

## Nick input

None.

## Scope

**In:**
- `crates/ui/src/grid/viewport.rs` (`pub mod viewport;`, `pub use
  viewport::{Viewport, cycle};` in `grid.rs`):
  - `Viewport { pub cursor: Cursor, pub camera: Camera, .. }`, with the
    view `(i32, i32)`, the map `(u16, u16)` and a margin
    (`Camera::MARGIN` by default) private. `#[non_exhaustive]`
    (ADR-0039) with `Viewport::new(at, map, view)` (camera
    `centered_on(at)`) and `with_margin`.
  - `step(dir) -> bool` (`Cursor::step`, then `follow` if it moved);
    `jump(pos)` (`Cursor::jump`, then follow); `follow(pos)` (the
    camera alone); `followed(pos) -> Camera` (where `follow` would put
    it, nothing moved); `centred(pos) -> Camera`; `refit(view) -> bool`
    (a new view size: the camera centres on the cursor; false and
    nothing changes for the same size); `view()`, `map()`;
    `tick(dt)` (the cursor's pulse).
  - `cycle(tiles: &[Pos], from: Pos, forward: bool) -> Option<Pos>`:
    the first tile after `from` in `(y, x)` order, or the last before
    it, wrapping; `None` for no tiles. The input needn't be sorted.
- `crates/ui/src/grid/walk.rs`, beside `steps` and `gait`:
  `tile_at(path, tiles) -> Option<Pos>` (`path.get(steps(..))`),
  `arrived(len, tiles) -> bool` (`steps(len, tiles) + 1 >= len`) and
  `entered(len, from_tiles, to_tiles) -> usize` (steps between,
  saturating). Their docs say NaN and negative distances act as
  `steps` has them.
- `UiAction::dir(self) -> Option<Dir>`
  (`crates/assets/src/keymap/action_set.rs`) if no other ticket added
  it (below), and beside it `UiAction::of_dir(dir: Dir) -> UiAction`.
  Snake and Trails use the two: Snake's `turns_of`
  (`examples/snake/src/rules.rs:73`) and Trails' `turns_of`, `dir_of`
  and `action_of` (`examples/trails/src/rules.rs:125`, 135, 143) go.
- `Camera::follow` takes a view of 0 or fewer tiles on either axis
  without a panic, as `centered_on` does. Today `follow_axis`
  (`crates/ui/src/grid/camera.rs:46`) gives `clamp` a lowest above its
  highest for a view of 0 and panics, and `SpriteSkin::view_tiles`
  (`crates/ui/src/grid/sprite.rs:144`) can answer 0.
- The toy's `Field` holds a `Viewport` and uses `tile_at`, `arrived`
  and `UiAction::dir` (**from 2096 (done)** it is `#[non_exhaustive]`,
  built with `Field::new` or `Field::glyphs`). Hello, Grid uses `tile_at`, `arrived` and
  `UiAction::dir`; its camera stays centred on its hero (its own look).
- Hello, Grid's `point` returns before it calls `tile_at` unless
  `pointer.moved` or `pointer.released` (about three lines). No new
  method: a caller that needs only the tile can already hand
  `GridSkin::tile_at` a bare `MapScene::new(origin, view)`, since the
  engine's skins read only a scene's origin and size for it. The skill's
  line says so.
- `skills/shuyi-stage-grid/SKILL.md`: a line on `Viewport`, `cycle` and
  the walk helpers beside its `Camera::centered_on` line; `check-skills`
  passes.
- **What changes for the game:** the API grows; no break, no
  `Breaking:` line. The game's PR that moves the pin follows (game#1217).

**From 2354 (done):** `UiAction::dir` exists (`Some` for the four
directions, `None` for the rest), and the toy's grid screen uses it:
add nothing to either. 2355 and 2787 use it too.

**Out (do not do):**
- Camera feel: smoothing, look-ahead, rooms, blends (2362, parked).
- A walk value type that keeps time: each caller keeps its own clock.
- Unit facing on `MapUnit`, or frames as clips (2359, parked).
- The tutorial's boards (`site/tutorial/*/board.rs`), which centre on
  the player as Hello, Grid does.
- `ListCursor` in two dimensions (2354): a widget's cursor, not a map's.

## Implementation steps

1. Read `grid/cursor.rs`, `grid/camera.rs`, `grid/walk.rs`, `toy/grid.rs`
   (`Field`) and Hello, Grid's `screens/stage.rs`. Check whether 2355
   is done.
2. Write `viewport.rs` and its tests in `grid/viewport/tests.rs`.
3. Add the three walk helpers and their tests.
4. Add `UiAction::of_dir` (2354 added `UiAction::dir`). Move Snake and Trails onto them.
5. Move the toy and Hello, Grid; their Harness tests and snapshots pass
   unchanged.
6. The skill's line; run the gates, `thumbv7em-none-eabihf` included.
   Expect about 150 production lines added and 50 removed, about 410
   changed in all.

## Acceptance criteria

- [x] `Viewport::step` at the map's edge returns false and moves neither
      cursor nor camera; a step past the margin scrolls the camera as
      `Camera::follow` does (unit tests).
- [x] `refit` with a new size centres on the cursor and returns true;
      with the same size returns false and changes nothing.
- [x] `cycle` over unsorted tiles goes forward and back in `(y, x)`
      order and wraps at both ends; `None` for no tiles (unit tests).
- [x] Property: for random paths and distances, `tile_at` is
      `path.get(steps(..))`, `arrived` is `steps + 1 >= len`, and
      `entered(len, a, b)` is `steps(b) - steps(a)` for `a <= b`, and 0
      for `a > b`.
- [x] `Viewport::step`, `jump`, `follow` and `refit` with a view of
      (0, 0), (0, 5) and (5, 0) never panic, and a later `refit` to a
      real size shows the cursor.
- [x] `camera.rs`'s property test draws views from 0, asserting that the
      target is visible only where the view has tiles (the `Guard:`).
- [x] No example has its own map between the direction actions and
      `Dir`: `turns_of`, `dir_of` and `action_of` are gone.
- [x] The toy's `Field` holds a `Viewport`; neither the toy nor Hello,
      Grid calls `walk::steps` or matches `UiAction` onto `Dir` itself.
- [x] With the pointer resting over the map, Hello, Grid's `update` builds
      no scene (by the code); its pointer tests
      (`examples/hello-grid/tests/it/pointer.rs`) pass unchanged.
- [x] Every existing test and snapshot passes unchanged.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `Viewport` moves, `refit`, `followed` (nothing moves), `cycle`;
  `of_dir` as `UiAction::dir`'s inverse.
- Property: the walk helpers against `steps`.
- Snapshot / integration: the toy's and Hello, Grid's existing ones.

## Completion notes

`shuyi_ui::grid` has `Viewport` and `cycle` (`grid/viewport.rs`), `walk`
has `tile_at`, `arrived` and `entered`, and `UiAction::of_dir` is beside
`dir`. The toy's `Field`, Hello, Grid, Snake and Trails use them.

Deviations:

- Trails' test `the_direction_actions_map_both_ways` went with the
  functions it tested; the engine's `of_dir_is_the_inverse` covers it.
  Trails' other tests changed only how they name a direction's action.
- `Camera::follow` treats a negative view as 0: the origin goes to the
  target, as `centered_on` does.

Follow-ups: none

Game: game#1217

Searched the game for `toy::grid` and `Camera::follow`: only tickets name
them, and its `follow` call sites have a real view.

Breaking: shuyi-ui: `toy::grid::Field`: the fields `cursor` and `camera` are now one, `viewport`.

```migration
since: 0.1.1
what: The toy field keeps its cursor and camera in a Viewport.
old: shuyi_ui::toy::grid::Field::cursor
new: shuyi_ui::toy::grid::Field::viewport
before: |
  let at = field.cursor.pos;
  let origin = field.camera.origin;
after: |
  let at = field.viewport.cursor.pos;
  let origin = field.viewport.camera.origin;
find: ["field.cursor", "field.camera"]
```

Behaviour: shuyi-ui: `Camera::follow` with a view of 0 or fewer tiles no longer panics.

Book: none, no chapter covers the grid kit's cursor and camera; `shuyi-stage-grid` says it.

Guard: `follow_keeps_target_visible_and_map_filling_the_view` draws views from 0.
