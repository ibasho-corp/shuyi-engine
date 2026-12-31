# ADR-0272: UI layout is a small flexbox of our own, in whole units

- **Status:** Accepted
- **Date:** 2026-12-30
- **Related tickets:** 2329 (this); 3266 (grids and anchors), 2330 (a
  screen in a file) and 2355 (focus between laid-out widgets) build on it
- **Extends:** ADR-0266 §1 (who calls `measure`, and with what room; a
  widget may measure in pixels)
- **Governs:** `crates/ui/src/layout.rs`, `crates/ui/src/layout/`

## Context

Each engine screen computed where its title, menu, panel and help line go,
with arithmetic of its own for each console size. A game's screens did the
same.

The frame is whole cells (glyph skins) or whole pixels (sprite skins), views
are tested by equality, and `shuyi-ui` builds without `std` for the
Playdate. `taffy` (MIT), which Bevy uses, is the complete CSS flexbox and
grid, in `f32`: its results need rounding to cells, by a rule of ours.

## Decision

1. **`shuyi_ui::layout`**: a tree of `Node`s, each with a `Style`, solved by
   `layout(&Node, Size) -> Layout` into a `Rect` for each `NodeKey`. All
   `i32`, in the frame's own units; which unit is the caller's choice.
2. **The names and defaults are flexbox's** (direction, grow, gap, align,
   justify, wrap; `Stretch` and `Start`), as people and agents know them.
   Three things differ:
   - **Nothing shrinks.** A node too big is cut at its parent's inner edge,
     and `Layout::overflows` lists it. A label squeezed without a word is
     the bug a check is to find.
   - **Units a division leaves go to the first children**, one each, so
     what is shared adds up exactly.
   - A negative length counts as 0.
3. **Children stay inside their parent**, less its padding, and siblings
   never overlap. Property tests over random trees hold both, and that a
   column is a row with its axes swapped.
4. **A leaf's size is its `content`, or its widget's.** `layout_widgets`
   takes the widgets by key and asks each to `measure` in the room its node
   really has, so a text that wraps is as tall as its width makes it. A
   `Node` stays plain data, and holds no widget.
5. **`Layout` says where, and nothing else.** Painters record hits as they
   paint inside its rectangles (ADR-0134).

## Consequences

- The options screen and the level select are laid out this way, with the
  same picture. The other screens move when a ticket next changes them.
- 3266 adds fields to `Style`, which is `#[non_exhaustive]`.
- One layout holds widgets of one unit: a `TextLabel` measures in pixels, a
  menu in cells.
- We keep a solver of about 400 lines, and leave out what a CSS author may
  look for: shrinking, baselines, `align-content`, reversed rows.

## Alternatives considered

- **`taffy`, rounded**: a dependency every game would carry, floats in what
  tests compare, and a rounding pass whose rule we would own anyway.
- **Cutting rectangles by hand** (split off the top row, then the left
  column): enough for a fixed screen, but it can't size a box to its
  widgets, nor be written in a file (2330).
- **The widget inside the `Node`**: the tree would borrow the screen's
  widgets and carry the game's type, and couldn't be compared or read from
  a file.
