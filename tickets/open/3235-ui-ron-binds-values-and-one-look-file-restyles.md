---
id: "3235"
title: "One look file restyles every engine screen and widget: box style, colour roles, focus bar, scroll marks and padding join the `.look.ron`"
type: feature
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2371", "3230", "4103"]
nick_input: none
completed:
---

# 3235 — One look file restyles every engine screen and widget

> **Sprint of 2026-12-15** (`docs/ROADMAP.md`, *The sprint of 2026-12-15*): 4103 writes the first form of the one look file (`.look.ron`: fonts, panel frame, cursor, sounds, backdrop, transition, over the palette themes). This ticket grows that file. It adds no second one, and keeps every field 4103 defined as it is.

## Context

Found by the blind-spot audit of 2026-11-23 (UI area, its proposal 44).

**No one file restyles the UI.** 4103 makes the first `.look.ron` and has
the Options, run, Key bindings and level select screens read it. It leaves
Profiles, the layout picker and reloading to this ticket. What a box, a focused
row or a disabled row looks like still comes from code: `PanelLook`
(`crates/ui/src/frame/draw.rs`: a `BoxStyle` and the colours of a panel),
2371's `WidgetLook` (`GLYPH` and `ONE_BIT`, built in code), and the
palette's roles (`EngineColor`, `crates/ui/src/frame/color.rs`). To change
those, a game hooks `GameData::panel_look` and `focus_row` in Rust, or
replaces a screen's whole painter: `painted_by` on Options, Key bindings
and Profiles, each a `fn(&Ctx<G>, &View, &mut GlyphBuffer)`. The game
showed the cost: 617 production lines of one-bit painters for this
engine's screens, and a copied menu skin because `widgets/menu/glyph.rs`
hard-codes `BoxStyle::Single` and its roles (2371, Context item 3; game
ADR-0091 says the game's Options and Key bindings use `painted_by`, found
with `gh search code --repo ibasho-corp/visions-of-shuyi 'painted_by'`,
game pinned at engine `50472bbc`). 2371 (done) and 4646 fix the one-bit case in code.
The next game with its own look pays the same again.

**Why "look", not "theme".** In this engine a theme is already a palette:
`GameSettings::Theme` and `GameData::theme_def` (`crates/ui/src/ctx.rs`)
let the player pick colours, and 2324 (parked) checks them for colour
vision. A look names colour roles, never colours, so a palette theme still
recolours it.

**Where the types are.** 4103's file type is in `crates/assets`, which
can't name `EngineColor`, `BoxStyle` or `PanelLook`: they are in
`shuyi-ui`, above it (`tools/layers.ron`). So the file type holds its
roles and its box style as names or as enums of its own, and `shuyi-ui`
resolves them into a `WidgetLook`.

Other engines do this as data: Godot's Theme resource, Unity UI Toolkit's
style sheets, Defold's and GameMaker's GUI skins.

**An example from a game that isn't tactics:** a puzzle game restyles
every engine screen with a double frame and a different focus bar, with
one file and no painter.

Builds on: 4103 (the file, its type and how a game gives it), 2371
(`WidgetLook`), 3230 (the `Widget` contract, through which the look
reaches every widget), 2220 (done, `Hot<T>`).

Amended 2026-12-22 (audit): this ticket is the look file alone, so it no
longer waits on the `.ui.ron` chain; the `.ui.ron` bindings it also held
move to a ticket of their own in step 1.

Amended 2026-12-31: it no longer waits on 4646, which moved to after 0.3.0
with the Playdate (D-2026-12-31.2). The clause with 4646 says what it does
without it.

## Nick input

None.

## Scope

**In:**
- **4103's look type grows.** Each look may also set, every field
  optional: the box style, the frame's border, title, text and background
  roles (`EngineColor` names), the focus bar's role, the disabled role,
  the note rule, the scroll marks (two characters, `▲` and `▼` by
  default), and padding and gap in whole cells. An unknown role or field
  is an error naming the file and the path. A file 4103 accepts parses as
  before and looks the same.
- **Named looks.** The file has its look and, beside it, optional named
  ones (`shop`, `parchment`). If 4103 shipped a place for them, use it; if
  its file is one look alone, add an optional map of looks beside its
  fields, which breaks no file.
- **From a file's look to a `WidgetLook`:** one function in `shuyi-ui`
  gives the `WidgetLook` (and so its `PanelLook`) of the file's look or of
  a named one, starting from `WidgetLook::GLYPH` or `ONE_BIT` as
  `Ctx::widget_look()` (2371) picks by the screen, and changing what the
  file sets. There is still one look type in code; the file is its data
  form. A look's panel frame (4103's field, a name resolved by
  `GameData::nine_slice`) goes on through `WidgetLook::framed`.
- **Every engine screen and widget reads it:** the screens 4103 did,
  Profiles and the layout picker, and the menu, question and name entry
  widgets, in the glyph and the one-bit look. The guard 4103 leaves over
  `crates/ui/src/screens/` then lists no exception. The order: the
  game's look file, then `Ctx::widget_look()`'s default. The result still
  goes through `GameData::panel_look`, and a game that passes its own
  painter with `painted_by` keeps it. It reaches a widget through 3230's
  contract, as the `look` field of `PaintCtx`, never as a new painter
  parameter.
- **One way in:** the look reaches the screens as 4103 threads it. No
  second method, no second format, no second golden row.
- **Reload:** the look is held in a `Hot` value (2220): a changed look file
  repaints the screens without a restart, a `BasicGame`'s too.
- **Docs:** the book's section on the look file (2802) lists the new
  fields.

**What changes for the game:** nothing breaks. The new fields are
additive. The game's one-bit painters stay until it chooses to move them
onto a look file (game#1184 follows 2371). No `Behaviour:` line is
expected: every existing snapshot is unchanged.

**Out (do not do):**
- Binding a `.ui.ron` to a game's values, and a `.ui.ron` node's own
  `look`: the ticket step 1 files.
- Eased transitions between a widget's states (normal, focused,
  disabled): 3270.
- The look's fonts, cursor, menu sounds, backdrop and transition, and a
  `BasicGame` reading its look from its files: 4103.
- Colours in the look file: roles only; colours stay in the palette and
  its themes (`GameSettings::Theme`, 2324).
- A text size the player picks (2323, done) and the accessibility tree
  (2322, parked).
- An editor for the look file (2507, parked).
- Moving engine screens into 3231's window layer: a follow-up when a
  game asks (3231's Out says so too).

**Either order with 4646:** if 4646 is done, Key bindings, Profiles, the
layout picker and name entry already take a `WidgetLook`: read the file into
it; if not, this ticket gives those four painters the look (a
`paint_in_look` beside `paint`, as `screens/options/glyph.rs` has), starting
from `WidgetLook::GLYPH` on a black and white screen too, so that with no
look file their pictures don't change. Their one-bit look and the layouts
that fit a 50 × 15 console stay 4646's.

**Either order with 3234:** if 3234 is done, the look file styles every
widget it added; if not, nothing to do (3234 covers them in the look
file).

**Estimated size:** about 950 lines (code 480, tests 370, docs 100).

## Implementation steps

1. **File the bindings ticket.** Write it with the `write-ticket` skill
   from *The bindings ticket* below, `blocked_by` 2330 and this ticket
   (its `enabled` paints in the look's disabled role, its nodes name a
   look). Point at its id the lines on bindings in 3230's part 9 and
   Out, and in 3234's clause with this ticket and its Out. Then delete
   that section here.
2. **Read** 4103's file type, format, check and guard as they landed,
   2371's `WidgetLook` and the screens' painters, `frame/draw.rs`
   (`PanelLook`), `frame/color.rs` (`EngineColor`), 3230's `PaintCtx`,
   and `crates/assets/src/hot.rs` (`Hot<T>`).
3. **The fields** in 4103's type, with their check and its errors, and the
   named looks.
4. **The resolving function** in `shuyi-ui`, in the order above.
5. **The painters** of the engine's screens and widgets reading it,
   Profiles and the layout picker first.
6. **Reload**, then the docs and the gates.

## Acceptance criteria

- [ ] 4103's three built-in look files load unchanged, and their golden
      row's value and pictures don't change.
- [ ] With no look file, every existing glyph and one-bit snapshot is
      unchanged.
- [ ] A look file that sets the box style to double and another focus-bar
      role changes the Options, Key bindings, Profiles, layout picker and
      run screens and the three widgets (snapshots), with no `painted_by`
      and no `panel_look`.
- [ ] A screen given `painted_by` keeps its painter under a look file (a
      test).
- [ ] A menu painted with a named look differs from its siblings, which
      keep the file's own look (a snapshot); asking for an unknown name is
      an error that names it.
- [ ] A look file with an unknown role fails to load and fails
      `shuyi check`, naming the file and the path.
- [ ] Changing the look file in a running harness test (2220's script)
      repaints the screen in the new look.
- [ ] 4103's guard over the engine's screens lists no exception.
- [ ] There is one type for a look file, one way a game gives it, and one
      look row in the golden tables.
- [ ] The bindings ticket is in `tickets/open/`, blocked by 2330 and this
      ticket, and 3230 and 3234 name it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each new field's parse and its error; the resolving function over
  `GLYPH` and `ONE_BIT`; the order (file, screen's default).
- Fuzz-style: 4103's random-bytes test covers the new fields (ADR-0007).
- Golden: 4103's `look: ron` row, its fixture unchanged; a second fixture
  with every new field in the same row's test.
- Snapshot: the engine screens and three widgets under a test look file; a
  named look.
- Integration: the reload.

## The bindings ticket

Not this ticket's work: the text step 1 files. Its outcome: `.ui.ron`
nodes bind values, visibility and repeated rows.

**Why.** 2330's `UiDoc` takes a value from the game only through
`DocScreen::set_arg(id, name, value)`, which fills a text key's `{n}`.
Everything else falls back to a `Slot(id)` closure. 2330 lists a `Meter`
widget, but no field says where its value comes from. Nothing says
whether a node is shown or enabled, and nothing repeats a row for each
item of a list: a shop's wares, a party, the save slots. 2330's Out rules
out logic in the file, and that rule stays: a binding is a lookup by
name, never an expression. Without it every screen that shows live data
goes back to Rust, and hot reload (2220, done) can't show those parts. A
farming game's shop lists its wares as repeated rows with a price, and
greys out what the player can't afford; a platformer's HUD shows a health
meter, and a key icon only while the key is held.

**Scope:**
- **`UiValues`**, a plain-data view the game fills: named values of a few
  kinds, and lists of rows that are themselves `UiValues`. Built with
  `UiValues::new()` and `with_number(name, i64)`, `with_flag(name, bool)`,
  `with_arg(name, impl ToArg)` (kept as an `Arg`, as `Label::with_arg`
  does), `with_list(name, Vec<UiValues>)`. `#[non_exhaustive]` with that
  constructor (ADR-0039). No floats.
- **A doc declares its bindings:** an optional `binds: { "hp": Number,
  "has_key": Flag, "party": List({ "name": Arg, "hp": Number }) }`. Every
  binding a node names is declared, with the kind its field needs, so
  `shuyi check` checks a file with no game code, and a running
  `DocScreen` checks the game's `UiValues` against it.
- **Fields that bind**, each optional, each a name in `binds`:
  - `Meter(value: "hp", max: "hp_max")`;
  - `Text(key: "gold.count", args: { "n": "gold" })`; `set_arg` still
    works, and a node with both for one arg is an error;
  - `shown: "has_key"` on any node: when false it takes no space and isn't
    in the `FocusMap`;
  - `enabled: "can_buy"` on a widget: when false it paints in the look's
    disabled role and isn't in the `FocusMap`;
  - `Repeat(over: "party", max: 6, template: <node>)`: the template once
    for each row, laid out by the `Repeat`'s own `Style` (2329). A name
    inside the template is looked up in the row first, then in the doc's
    values. An `id` inside it becomes `id[i]`, and a `focus` neighbour
    names a node of the same row. Rows past `max` aren't shown;
  - `Menu(id: "saves", items_over: "slots", label: "slot.label", value:
    "id")`: one item a row, its label's args and its value (ADR-0020) from
    the row. `items` and `items_over` together are an error.
- `shown` and `enabled` are handled once in `DocScreen`, for every widget
  kind, through 3230's contract. 3234's `Toggle`, `Choice` and `Slider`
  nodes bind their value too (`Flag`, `Number`, `Number`).
- **A node takes `look: "shop"`**, a named look for that widget and the
  nodes under it; an unknown name fails `shuyi check`. The look's font
  (4103) is used by a `Text` node under it that names no `font` of its
  own (3296, done).
- **`DocScreen::with_values(fn(&Ctx<G>) -> UiValues)`**, read on each
  `update` and kept for painting. A value whose name or kind doesn't match
  is an error naming the file, the node path and the binding; in a release
  build the node paints as if it were 0, false or empty, logged once.
- **Focus across a change of rows** stays on the row with the same value,
  or the same index clamped to the last one (`Focus::rebuild`).
- **`shuyi check`** reports an undeclared binding, a kind that doesn't fit
  and a template `id` repeated inside one row. Its reachability check
  (2330) lays out each `Repeat` with `max` rows and with none.
- The format change is additive: a `.ui.ron` with no `binds` parses as
  before.
- **Out:** expressions, conditions or arithmetic in a `.ui.ron` (a game
  computes `can_buy` itself and binds a flag); writing back to the game's
  state by a binding (ADR-0018); scrolling a `Repeat` past `max` (3234's
  scroll panel).

**Criteria:**
- a `Meter` bound to 3 and 10 paints the cells `meter(rect, 3, 10, ..)`
  paints in code;
- a node with `shown` false takes no space and no focus, and appears on
  the next `update` after the flag turns true;
- a widget with `enabled` false paints in the disabled role and the D-pad
  passes over it;
- `Repeat(max: 5)` over 7 rows shows 5; over none it shows none and the
  screen still has a reachable widget;
- with the focus on row 4 of 5, shrinking the list to 3 rows puts it on
  row 3, and growing it back keeps it there;
- `Menu(items_over: ..)` over 3 save slots returns the chosen row's value
  in its `ScreenResult`;
- `shuyi check` fails an undeclared binding, a `Flag` where a `Number` is
  needed, both `items` and `items_over`, a `Text` arg both bound and set,
  and an unknown `look`, each naming the file and the node path;
- 2330's moved screen keeps its snapshot; random bytes never panic the
  format with `binds`; a fixture with bindings joins 2330's golden row.

**Size:** about 1,100 lines, estimated (code 500, tests 450, docs 150).
Past 900 lines, split off `Repeat` and `items_over`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
