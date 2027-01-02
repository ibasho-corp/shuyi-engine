# ADR-0327: Focus between widgets comes from the layout, and a check finds the widget no direction reaches

- **Status:** Accepted
- **Date:** 2027-01-01
- **Related tickets:** 2355 (this); 2330 (the same in a screen's file),
  3233 (a carried item), 3268 (a tab order) and 2322 (the accessibility
  tree) build on it; 2405 (the pointer)
- **Extends:** ADR-0266 §1 (who reads `keeps` and `Unused`), §2 (the
  `focused` field of `PaintCtx`); ADR-0272 §5 (what reads a `Layout`);
  ADR-0134 §1 (the pointer moves the focus between widgets)
- **Governs:** `crates/ui/src/focus.rs`, `crates/ui/src/focus/`

## Context

A layout (ADR-0272) puts widgets side by side. On a pad there is no
pointer to fall back on, and ADR-0008 §3 wants the default controls to
reach all content. Each screen hand-coded which direction goes where.

Bevy 0.18, Godot and Unity UI work the moves out from where the controls
sit, and a link set by hand wins. None checks that every control can be
reached.

## Decision

1. **The widget first.** The focused widget gets each direction; only one
   it answers with `Handled::Unused` goes to `Focus::pass`. A direction it
   keeps (`Widget::keeps`, copied to its `FocusNode`) never moves the
   focus, even where the widget does nothing with it.
2. **Then, by the first that gives a node with room on the screen:**
   1. the neighbour set by hand;
   2. the way back: the opposite of the last move returns to where it came
      from, if that lies that way. Any other move, `set` and `rebuild`
      forget it;
   3. the geometry: of the nodes wholly beyond the edge, one level with
      this one first, then the nearest (the gap along and the gap across,
      added), then the one level over the most units, then the first
      listed;
   4. on a `wrapping` map, the furthest level node the other way.

   `FocusMap::next` is these without the way back, `Focus` holds it. All in
   `i64` over whole units: the same on every machine.
3. **`FocusMap::unreachable` plays the moves**, the way back among them,
   from the first node, and lists the nodes never reached. The way back
   can hide a node the geometry leads to, so a walk over the geometry
   alone would pass a screen a player can't finish. A node the layout cut
   off is listed too.
4. **A map that can't be right is an error**: an unplaced or repeated key,
   a neighbour that isn't another node, two nodes that overlap.
5. **The focus shows by `PaintCtx::focused`**, which sets
   `MenuView::active`. An inactive menu has no bar and no note, in a box
   of the same size, so nothing moves with the focus.
6. **`Screen::widget_focus` hands it to tests and tools**, `None` by
   default; a host of pages passes its page's on.
7. **The pointer** moves it through `Focus::point`, on motion or a click,
   never by staying still (ADR-0134).

## Consequences

- A screen moved by a pad is its layout and a list of nodes, and one test
  line holds that all of it is reached.
- The check starts from the first node. It doesn't say whether each widget
  can be left again: two that keep the same directions can need a
  neighbour set by hand.
- A menu above or below another widget needs `Menu::without_wrap`; menus
  still wrap by default, and the check finds the one that hides a widget.
- A `Button` and a card have a focus of their own (`set_focus`), which the
  screen sets from `Focus::at`.
- The engine's own screens have one focused widget at a time and stay as
  they are.

## Alternatives considered

- **Links written by hand for every widget** — wrong after each change of
  the layout, and a screen from a file would need them all.
- **A tab order only** — one button steps through everything; a direction
  that goes elsewhere than it points is the bug players report.
- **The way back in `FocusMap`** — the map would change as the player
  moves, and couldn't be compared or shared.
- **Distance between centres** — a tall list beside a short panel is far
  by its centre, and near by its edge.
