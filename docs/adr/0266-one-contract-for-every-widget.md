# ADR-0266: One contract for every widget: measure, input, kept directions and paint, the same for the engine's and a game's own

- **Status:** Accepted
- **Date:** 2026-12-28
- **Related tickets:** 3230 (this); 2329, 2330, 2355, 2371 and 2322
  (they build on it); 2409 (the pointer on every widget); 4197 (a menu
  takes a whole frame)
- **Extends:** ADR-0134 §3 (a painter records its hits under the widget's `key`, inside the rectangle it is given)
- **Governs:** `crates/ui/src/widgets.rs`, `crates/ui/src/widgets/`

## Context

The engine's widgets (`Menu`, `Ask`, `NameBox`, `NameEntry`, `PopupMenu`)
each had their own `handle`, their own way to be measured and their own
painter's arguments. Layout (2329), focus (2355), the look (2371) and the
accessibility tree (2322) each planned a protocol of its own over them, so
every new widget would have been written once for each. A game's own widget
could join none: a file of UI (2330) had only a slot the game's code draws
in, which layout can't measure and focus can't reach.

Godot's `Control`, Unity's `VisualElement`, Bevy's UI nodes and egui's
`Widget` are each one contract a widget implements once.

## Decision

1. **One object-safe trait, `shuyi_ui::widgets::Widget<G: GameData>`**
   (`crates/ui/src/widgets/contract.rs`), for the engine's widgets and a
   game's alike. A screen may hold `Box<dyn Widget<G>>`.
   - `kind`: a stable `snake_case` name, for errors, tests and tools.
   - `key`: the `WidgetKey` its hits are recorded under.
   - `measure(ctx, room) -> Size`: the smallest size it needs, in whole
     units of the frame. It gets the `Ctx` and no buffer, as layout runs
     before anything is painted: what changes a text's size must be
     readable from the `Ctx`.
   - `handle(ctx, input) -> Handled`: `Used`, `Unused` (the input is the
     screen's, and a direction moves the focus), or an `Event`.
   - `keeps`: the directions it uses itself. `handle` never answers a
     kept direction with `Unused`, even where it moves nothing (Up on a
     menu of one item), so focus can trust the list.
   - `paint(paint, buf)`: its view, painted in `paint.rect`.
   - `update(ctx, frame)`, provided: the pointer and what was typed
     first, in one `handle`, then each action. It stops at an event that
     ends the widget's turn (`Chosen`, `Cancelled`, `Done`). A `Changed`
     doesn't stop it: a slow frame may hold two letters.
2. **A cross-cutting feature is a method with a default body, or a field
   of `WidgetInput` or `PaintCtx`; never a second trait.** Both, and the
   enums `Handled` and `WidgetEvent`, are `#[non_exhaustive]` (ADR-0039). 2371's look and
   2355's "has the focus" are fields of `PaintCtx`; 2322's description is
   a method.
3. **Typed results stay on a widget's own methods.** `Chosen` carries the
   item's index: a value of the game's type can't cross a `dyn`. A
   question's Cancel is `Cancelled`, and the answer it stands for is
   `Ask::cancel`'s, as a yes/no doesn't show its no. The widgets' own
   `handle` and `point` stay; the contract is a thin layer over them.
4. **Views stay plain data** (ADR-0002 §4). `paint` is `view()`, then the
   skin's painter, and changes nothing.
5. **`WidgetInput` has the characters and the key chords typed**, for a
   box that is typed in. Only a text box reads them, by its fixed keys;
   every other widget reacts to actions (`AGENTS.md` rule 8).
6. **A name box is a widget with its title**, `Titled<NameBox>` or
   `Titled<NameEntry>`, as their views need a title they don't hold.
7. **An open pop-up uses every input** and places itself beside its
   anchor; its outside hit covers the frame. It is the one widget that
   paints out of its rectangle.
8. **A game's kinds are data on the game**: `WidgetKinds` maps a kind's
   name to what builds it from RON arguments, and
   `GameData::widget_kinds` hands it over (`None` by default).

## Consequences

- A new widget is written once, and layout, focus, looks and files of UI
  reach it with no code of their own for it.
- A method call on a widget of a known type is the widget's own
  (`menu.handle(action)`); the contract's is `Widget::handle(&mut menu,
  ..)`, or a call on a `dyn Widget`. `Ask::key` is its text key, and the
  contract's `key` its widget key.
- The arguments are an engine type, `WidgetArgs`, over the RON value they
  were written as (ADR-0119 keeps `ron` out of the public API). Its `read`
  gives a game's own type, so a game needs no `ron` of its own, and it
  deserializes, so a file's type (2330's node) holds one.
- A screen that needs a menu's typed value from a `dyn Widget` maps the
  index.

## Alternatives considered

- **A trait for each concern** (`Measure`, `Focusable`, `Paint`) — a
  `Box<dyn ..>` holds one trait, so a screen of mixed widgets needs their
  union anyway, and a game's widget implements each.
- **An associated event type** — the trait stops being object-safe, or
  every widget on a screen must share one type.
- **`update` stops at every event** — a slow frame's second letter or a
  slider's key repeat would be lost.
- **`measure` with the buffer** — layout would need a frame before it
  knows where anything goes.
- **A closure per slot, as 2330 first had** — neither layout, focus nor a
  check can see into it.
