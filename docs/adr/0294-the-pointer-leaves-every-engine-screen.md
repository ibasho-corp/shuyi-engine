# ADR-0294: The pointer leaves every engine screen and answers its questions: a Back mark where a click can reach it, and one outside hit for every open box

- **Status:** Accepted
- **Date:** 2026-12-31
- **Related tickets:** 4134
- **Amends:** ADR-0276 (a question takes the click outside its box too, and `Count::OUTSIDE` is `Hit::OUTSIDE`); ADR-0266 §3 (a yes/no shows its no)
- **Extends:** ADR-0134 (what the engine's screens left to the keys)
- **Governs:** `crates/ui/src/screens/back.rs`, `crates/ui/src/screens/pages.rs`, `crates/ui/src/widgets/ask/`, `crates/ui/src/frame/hit.rs`

## Context

ADR-0134 put the pointer beside the keys, but left some answers to the
keys alone: Cancel out of a screen, a yes/no question, the end of the
volume box, and the end of a key capture. A player with only a mouse or a
finger got into each and could not get out. ADR-0276 closed this for the
how-many question alone, and said `Ask` stays as it is.

## Decision

1. **A Back mark.** Every engine screen that Cancel leaves and that has no
   row to leave by holds a `BackMark`, shows it in its view as
   `back: Option<BackView>`, and does on its click what it does on Cancel.
   Skins paint it with `paint_back_mark`, under the key `BACK_WIDGET`.
2. **It shows where a click can reach it:** the platform has a pointer or
   a touch screen, and the game takes the pointer (ADR-0288). Elsewhere
   the view's `back` is `None` and the screen is painted as before.
3. **A `PageHost`'s mark is placed by its layout**
   (`PageLayout::with_back`), under its own key, `HOST_BACK_WIDGET`, as
   its pages have theirs. Without a place there is none: the frame is the
   game's, and a host may be the game's root, which Back would quit.
4. **`Hit::OUTSIDE` is the one item of a click outside an open box**, a
   hit over the whole frame recorded before the box. `Ask`, `Count`,
   `PopupMenu`, the volume box, the Key bindings' choices and the
   profiles' boxes use it, and the click does what Cancel does there. An
   `Ask` painted through `Widget::paint`, laid out among other widgets,
   leaves it out, so they keep their clicks.
5. **A yes/no shows its two answers** (`ask.yes`, `ask.no`) over its line
   of keys. None is lit but the one hovered, as Confirm always answers yes.
6. **A text a game lacks is a mark** (`√` for yes, `◄` for no and Back), not a panic: these
   controls join screens that games already ship.

## Consequences

- A screen the engine gains that Cancel leaves takes the mark, and joins
  the list in `crates/ui/src/screens/back/tests.rs`, which clicks each.
- A game's own painter that records neither the mark nor the outside hit
  works as before, by keys.
- The box of a yes/no is a row taller.
- A `PageHost` made before this has no mark until its layout places one.

## Alternatives considered

- **A mark painted by `Game` over any screen**: it doesn't know which
  screens Cancel leaves, nor where one has room.
- **A right click as Cancel**: a touch screen has none, and nothing shows it.
- **A default place for a `PageHost`'s mark**: it would paint over a
  header or a panel of games that already lay theirs out.
