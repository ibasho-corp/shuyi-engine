# ADR-0276: A modal question's outside hit covers the frame, so a click outside its box backs out of it

- **Status:** Accepted
- **Date:** 2026-12-30
- **Related tickets:** 3205
- **Amends:** ADR-0266 §7 (an open pop-up is no longer the only widget with a hit outside its rectangle)
- **Governs:** `crates/ui/src/widgets/count/`

## Context

A widget records its hits inside the rectangle it is given (ADR-0134 §3,
as ADR-0266 extends it), and the pop-up menu was the one exception
(ADR-0266 §7). The how-many question (`Count`) is modal: a player with a
mouse or a finger alone must be able to back out of it, and a click beside
its box must never reach a row of the screen beneath.

## Decision

`Count`'s painter records a hit area over the whole frame, item
`Count::OUTSIDE`, under the widget's key, before its box, as the pop-up
does with `PopupMenu::OUTSIDE`. A click on it is `CountEvent::Cancelled`.
It paints no cell outside its rectangle.

`Ask` stays as it is: a click outside its box gives nothing.

## Consequences

- A `Count` painted in a layout takes the clicks of the whole frame while it
  is painted, so a screen shows it as a question over the screen, not as one
  control among others, and paints it last.
- A game's own painter of a `CountView` records the same hit area, or a
  click outside does nothing.

## Alternatives considered

- **A cancel mark alone** — a click beside the box would reach the screen
  beneath unless each screen guarded it.
- **The screen lays the outside hit** — every screen that asks would repeat
  it, and one that forgot would let the click through.
