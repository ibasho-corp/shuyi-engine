---
id: "2330"
title: "UI declared in a file: a .ui.ron of nodes and widgets bound to text keys and actions, built into a screen, and reloaded while the game runs"
type: feature
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: ["2329", "2220", "2355", "3230"]
nick_input: none
completed:
---

# 2330 — UI declared in a file

## Context

Nick, 2026-10-20 ([`docs/decisions.md`](../../docs/decisions.md)): every feature
on Bevy's homepage. Bevy UI "can be composed in code or declared in the
Bevy Scene format". 2329 gives the layout in code, and 2355 the focus
between laid-out widgets. This ticket lets a
screen's layout and widgets live in a text file, so a change shows in
the running game with hot reload (2220), and a future editor (2507,
parked) has a file to edit. ADR-0009 already asks for settings as data.

## Nick input

None.

## Scope

**In:**
- **`UiDoc`**, an asset kind in `shuyi-ui`, and its format `*.ui.ron`:
  ```ron
  UiDoc(
    root: Column(gap: 1, padding: 2, children: [
      Text(key: "title.main", align: Center),
      Menu(id: "main", items: [
        (label: "menu.start", value: "start"),
        (label: "menu.options", value: "options"),
      ]),
      Fill,
      Text(key: "footer.help"),
    ]),
  )
  ```
  - every `Style` field of 2329 as a field on any node (**from 2329,
    done:** `shuyi_ui::layout`'s types don't derive serde: this ticket
    adds it or reads types of its own; a node there is found by a
    number, `NodeKey`, so an `id` maps to one);
  - widgets: `Text`, `Menu` (items carry values, ADR-0020), `Meter`,
    `TitledBox`, `Question`, `TextBox`, and `Slot(id)` for a part the
    game's code draws;
  - any widget may have an `id`, unique in the file (a repeat is an
    error): the game's code and the `focus` fields name a widget by it;
  - `Menu`, `TitledBox`, `Question` and `TextBox` take an optional
    `frame: "name"`: a nine-slice that the game's `GameData::nine_slice`
    resolves (2338), drawn in place of the `"panel"` or `"focus"` frame
    (`Ctx::panel_frame`) the widget wears with no `frame`. It names a
    picture, so it is not text and not a text key. **From 2338
    (done):** add the field here; 2235 leaves it to this ticket;
  - **From 3296 (done):** `Text` takes an optional `font` (an id in
    `GameData::fonts`, 2334). A `Text` that names one is drawn as
    `widgets::TextLabel` in a layout in pixels, its text plain
    (`Ctx::label`): a `{Confirm}` in it is the key's name in words, in
    the run's one colour, with no key role. A `Text` with no `font` is
    drawn in cells, as the next bullet says;
  - **From 2347 (done, ADR-0122):** a `Text` node with no `font` paints
    its text with `Ctx::label_styled` and `GlyphBuffer::print_styled`
    (colours from `Palette::text_colors_on`), so a `{Confirm}` in it
    gets the key role;
  - a widget node's `focus` field, mapped onto 2355's `FocusNode`:
    `keeps` (directions the widget never gives away) and a neighbour
    per direction by `id`, as in `focus: (right: "buy")`; a `Menu`
    node's `wrap` (default true, as `Menu`; false is
    `Menu::without_wrap`), and a wrapping menu keeps Up and Down;
    `wrap_focus: true` on the doc (`FocusMap::wrapping`). A
    `FocusError` becomes an error naming the file and the node path;
  - **text is always a text key**, translated when painted (ADR-0020);
    a literal string is an error; a key whose text takes values (`{n}`,
    or a message's plural and select, ADR-0127) gets them from the game's code
    (`DocScreen::set_arg(id, name, value)`, on the node with that
    `id`), never from the file. The values are typed as `Label`'s args
    are: `set_arg` takes `value: impl ToArg` and keeps an `Arg`, as
    `Label::with_arg` does since 3218 (done);
    - a `.ui.ron` may name the engine's own keys. **Either order with
      2351:** if 2351 is done, they resolve through the engine's
      English (`Lang::with_engine_english`), so the moved engine screen
      needs no English of the game's, and this PR makes 2351's
      `engine_english` test (`crates/ui/tests/it/engine_english.rs`)
      also collect the keys of the engine's `.ui.ron` files, so
      `crates/ui/lang/en/ui.ron` keeps them; if not, 2351 does it;
  - **never a key:** a widget acts on the game's actions, and help text
    names keys through the keymap (`AGENTS.md` rule 8). The format has
    no field that names a key, and `shuyi check-keys` already reads a
    `.ui.ron` in a game's asset folders as it reads any `.ron`
    (`crates/cli/src/check_keys.rs`); a test here shows it;
    - **From 2006 (done):** add the folder of the moved engine
      screen's `.ui.ron` to the root `shuyi.ron`'s `check_keys`
      `assets`, unless a folder there covers it already;
  - **From 3230 (done, ADR-0266):** a `Widget(kind: "name", id: ..., args: (...))` node
    builds a game's own widget through `GameData::widget_kinds` (3230's
    `WidgetKinds::build`; the node holds its `args` as a `WidgetArgs`), with every `Style` field and `focus` field
    like any widget. An unknown kind, or args its builder refuses, is
    an error naming the file, the node path and the builder's message.
    A `BasicGame` can't hand its kinds over yet (`BasicData` keeps
    `GameData::widget_kinds`' default): give it a method that does, as
    `BasicGame::modules` does for modules, so the short path has them.
    `DocScreen` holds its widgets as `Box<dyn Widget<G>>` and lays them
    out, focuses and paints them through the contract. `Slot(id)` stays
    for a part the game paints that is not a widget;
  - errors name the file, the node path (`root.children[1]`) and the
    problem.
- **`DocScreen<G>`**, a screen built from a `UiDoc`: it lays out with
  2329, draws the widgets (menus without the focus with
  `MenuView::active` false), moves the focus between them with 2355's
  `Focus` over a `FocusMap` built from the layout (each widget gets a
  direction first, and only a direction it leaves unused moves the
  focus), paints each widget with `PaintCtx::with_focused`, implements
  `Screen::widget_focus`, and returns a
  `ScreenResult` (ADR-0018) with the chosen item's value. A game fills
  a `Slot` with a closure.
  **From 2355 (done, ADR-0327):** a `Button` and a card show the focus
  and take Confirm by their own `set_focus`, which a `Box<dyn Widget<G>>`
  can't reach: give the contract a way to tell them if a file may name
  one.
- **Reload:** a `DocScreen` holds a `Hot<UiDoc>` (2220); a changed file
  rebuilds it, keeping the focus on the item with the same value and on
  the same widget (`Focus::rebuild`).
- **`shuyi check`** lays out every `.ui.ron` at the game's console size
  (and at each target's with `--target`) and fails when
  `FocusMap::unreachable` lists a widget, naming the file and the node
  path.
- One engine screen with a menu (2310's profiles screen, or another)
  moves to a `.ui.ron`, with its snapshot unchanged.

- **Either order with 3234:** if 3234 is done, add its widgets as nodes here (`Toggle`, `Choice`, `Slider`, `ScrollPanel`, `TabBar`, `Image`, and the `tip` field), with `DocScreen::set_value`, as its *`.ui.ron` nodes* bullet says; if not, nothing to do (3234 adds them when it lands).
- **From 4130 (done):** add `Button` and `Card` nodes to the `.ui.ron` widget list.

**Out (do not do):**
- the folding tree widget (3265). **Either order with 3265:** if 3265 is
  done, add its `tree` node; if not, nothing to do (3265 adds it).
- grid layout and anchors (3266). **Either order with 3266:** if 3266 is
  done, add `grid`, `tracks`, `span` and `anchor` to the node format; if
  not, nothing to do (3266 adds them).
- the colour picker's nodes (3269). **Either order with 3269:** if 3269
  is done, add its `swatches` and `colour` nodes; if not, nothing to do
  (3269 adds them).
- logic in the file (no conditions or scripts; scripts are 2101's);
- an editor (2507).

## Implementation steps

1. Write the `UiDoc` types and format, with errors.
2. Write `DocScreen` over 2329's layout and 2355's `Focus`.
3. Add reload, the reachability check in `shuyi check`, and a
   `check-keys` test over a `.ui.ron` in a game's asset folder.
4. Move that screen over.
5. Add 3296's `font`, and do the either-order parts whose tickets are
   done: 2338's `frame`, 2347's styled text, 3218's typed values for
   `set_arg`, 2351's test over the engine's `.ui.ron` keys, and the
   moved screen's folder in the root `shuyi.ron` (2006, done).
6. Run the gates.

## Acceptance criteria

- [ ] The moved screen, built from `.ui.ron`, has the same snapshot as
      before.
- [ ] A literal string or a key name in a `.ui.ron` is an error naming
      the node path.
- [ ] Changing the file in a running harness test (2220's script)
      changes the screen and keeps the focus.
- [ ] A `.ui.ron` with a list and a menu side by side moves the focus
      Right and Left between them in a harness test.
- [ ] A `.ui.ron` with a widget under a wrapping menu fails
      `shuyi check`, naming its node path; the moved screen's file
      passes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each widget's parse; each error.
- Fuzz-style: random bytes never panic the format (ADR-0007).
- Snapshot: the moved screen.
- Integration: the harness test of the focus between two widgets;
  `shuyi check` on a `.ui.ron` with a widget no direction reaches.

## Completion notes

*(Filled in by the session that completes the ticket.)*
