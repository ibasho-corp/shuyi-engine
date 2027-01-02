# ADR-0335: A console may grow by whole cells to the window's shape, from the game's own size, at that size's scale

- **Status:** Accepted
- **Date:** 2027-01-02
- **Related tickets:** 2376; 2323 (text sizes), 2333 (the scale modes),
  4643 (the check), 4819 (a console per screen shape)
- **Amends:** ADR-0140 §1 (the frame placed in a window may change size while
  a game runs)
- **Extends:** ADR-0072 (a frame's record says when the display changed)
- **Governs:** `crates/ui/src/frame/console/aspect.rs`,
  `crates/ui/src/game.rs`, `crates/platform/src/app.rs`,
  `crates/platform/src/harness/text_sizes.rs`

## Context

A game draws in a console of cells it picks once. A window of another shape
showed it with bars (ADR-0140): an 800 × 512 frame (100 × 32 cells) on a
1366 × 768 laptop leaves 283 pixels on each side at a whole scale. Godot's
aspect policy `expand` keeps the base size as the smallest view and shows
more of the scene instead. A console of text can't stretch, but it can have
more cells.

The player's text size already changes the console while a game runs (2323),
so the frame's buffer can be made again and screens are told to lay
themselves out from its size.

`check --target` works out how big the smallest text is from one frame size
in `shuyi.ron`. A console that changes size must not make that wrong.

## Decision

1. **The game picks an `Aspect`** (`shuyi_ui::frame::console`):
   `Keep`, the default, or `Aspect::expand(max_cols, max_rows)`, given by
   `GameData::aspect` (`BasicGame::aspect` on the short path). With
   `Expand`, `GameData::console` is the smallest console.
2. **It grows by whole cells only, at the smallest console's scale.**
   `expand(spec, aspect, mode, window)` takes the scale `spec` gets in the
   window and gives as many whole cells as fit at it, between `spec`'s own
   and the aspect's, and within `MAX_DRAW_PX` a side. `place` then gives the
   grown console the same scale, which a property test holds. What is left
   over, less than a cell, is bars. A window too small for a whole scale
   keeps `spec`.
3. **The text size divides the grown console.** `Game` keeps the console it
   started on and the grown one. One function makes the buffer and
   `Ctx::console` from the grown console and the text size, so a resize and
   a text size change give one answer in either order.
4. **`App` tells the game the display** before its first frame is shown and
   before each frame that runs it (`Game::fit_window`), with the scale mode
   its frames are shown in. A game paused without focus isn't run, so its
   console follows when it runs again. The rules never read the size.
5. **A session record notes the display when it changes**
   (`FrameRecord::display`). A pointer's place is in the frame's pixels, so a
   playback needs the console the player saw.
6. **The check looks at the corners.** `check_text_sizes` looks at each
   screen on the smallest, the widest, the tallest and the largest console at
   every text size, held there while the stop's script runs.

## Consequences

- A game that says nothing draws what it drew.
- `check --target` stays as it is: the `frame` in `shuyi.ron` is the smallest
  console's, and the text has the same size on a grown one.
- The scale doesn't jump as a window grows by a pixel; the cells do, one at a
  time.
- Every screen of a game that opts in must lay out from the buffer's size. A
  screen that keeps the console from when it opened is wrong after a resize,
  as it was after a text size change.
- The check's corners don't see a screen that fits both ends and not the
  middle.
- A record made by this version whose window was resized can't be read by an
  older engine, which refuses a field it doesn't know.

## Alternatives considered

- **The largest scale for the grown console** — the scale and the cells would
  both change as the window does, and the text `check --target` measures would
  not be the text shown.
- **Growing by part of a cell** — a half-drawn column holds no text, and a
  screen would have to know of it.
- **A setting of the player's** — only the game knows whether its screens can
  take more cells.
- **An aspect per target in `shuyi.ron`** — every window shows at least the
  smallest console, which is what the target's check needs.
- **Checking every size between the corners** — thousands of consoles for each
  screen. A game can call `Game::set_frame_cells` for one it doubts.
