---
id: "4651"
title: "A game paints a panel once for a color screen and a black and white one, with a pen that takes roles"
type: feature
milestone: After MVP
tier: 0
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-31
touches: ["crates/ui/src/widgets/look.rs", "crates/ui/src/frame/draw.rs"]
---

# 4651 — A game paints a panel once for a color screen and a black and white one, with a pen that takes roles

## Context

Found by an audit of the game's code on 2026-12-31, read at the game's `main`
`d3f0d2e92`, which builds on engine 0.1.0. Line counts leave out blank lines
and comments.

1. **The game ticket:** none yet. Open game tickets game#1046, game#1058,
   game#1067 and game#1746 would each write another black and white painter
   without this.
2. **The job in one sentence:** a game writes one painter for a panel of
   text, numbers and bars, and it is right on a color screen and on a
   black and white one.
3. **The friction numbers:** no friction review. The game has a pair of
   painters for each such panel (lines, color / black and white):

   | Panel | Color | Black and white |
   | ----- | ----- | --------------- |
   | combat forecast | 329 | 274 |
   | experience and level up | 142 | 125 |
   | shop | 171 | 131 |
   | rewind list | 100 | 74 |
   | unit details | 281 | 207 |
   | fight box | 44 | 48 |

   Three of these files already hold a private `Pen` that prints and cuts text
   at an offset in one of the two looks. The audit estimates 400 to 450 net
   lines gone; the layouts that differ in structure stay two painters.
4. **The generic shape:** ADR-0289 §2 says "One painter takes either look",
   and does it for the engine's widgets: `WidgetLook`
   (`crates/ui/src/widgets/look.rs`) has the roles of a box, a focus bar and a
   hint. A game's own panel can take the box from it, but nothing draws text
   by role, and `WidgetLook::asked`, which applies the game's own frame, is
   `pub(crate)`. So the game's painters look up each color themselves, and a
   second painter follows for the other screen.
5. **An example from a game that isn't tactics:** a farming game's crop panel
   (a name, days left, a water bar) on a PC and on a one-bit handheld.

## Nick input

None.

## Open questions

- Q1 [technical] Does the pen keep the last column inside the border free too? | default: yes, as a menu does, so a panel's text has the same air on both sides | settled by agent: ADR-0319 §5
- Q2 [technical] What does `right` do with an `x` past the panel, or a text longer than its room? | default: `x` counts as the panel's side, and the text is cut with `…` | settled by agent: the doc comment of `PanelPen::right`
- Q3 [technical] Who marks a focused row that can't be chosen, where both bars are one color? | default: `focus_row` itself, in the first column | settled by agent: ADR-0319 §4

## Scope

**In:**
- **`PanelPen`** (`crates/ui/src/widgets/pen.rs`), a panel being painted. Its
  positions are cells of the panel's inside, `(0, 0)` its top left:
  - `PanelPen::open(ctx, buf, rect, title: Option<&str>)`: draws the box in
    `ctx.widget_look()`, through `WidgetLook::asked` as the engine's widgets
    do, with a new `PanelKind::Game` for a box of the game's own.
    `open_in(ctx, look, kind, …)` takes the look and the kind.
  - `size()`: the inside's columns and rows, for a painter that places things
    by the room it has.
  - `text(x, y, role, text) -> i32`: prints and returns the column after it.
    `cut(x, y, w, role, text)` cuts to `w` cells and `right(x, y, role, text)`
    ends at `x`.
  - `meter(x, y, w, filled, of)`: a bar of `█` and `░`, by
    `GlyphBuffer::meter`, in the text's and the hint's role. A sibling takes
    the two roles.
  - `rule(y)`: a line across. It joins the border as a menu's rule does: only
    of a box in single lines with no frame.
  - `focus_row(y, enabled, |pen| …)`: the bar, then what the closure prints on
    it, in the bar's text color, then `Ctx::focus_row`. The game's hook paints
    over a finished row, so it must come last.
  - `buffer()` and `rect(x, y, w, h)`: the way out, for a picture or a
    cell the pen has no method for.
- **`PenRole`**: `Text`, `Highlight`, `Hint`, `Warning`, `Off`, resolved by
  the look, and `Game(C)` for a color of the game's palette, which a
  black and white look prints in its text role. `WidgetLook` doesn't say today
  which kind it is: add a field, `game_colors`, true in `GLYPH` and false in
  `ONE_BIT`. Text in `Off` gets the look's `off_mark` where it has one
  (ADR-0289 §4), in the cell before the text. The pen keeps the inside's first
  column free for it, as a menu does, so `x` counts from the second.
- **The proof, before the API is final:** in an example or a test, one painter
  of a panel with a title, cut text, a right-aligned number, a bar and a
  focused row, snapshotted in both looks.
- Additive only: no API break. The game's PR that moves the pin follows.

**Out (do not do):**
- Panels whose layout differs in structure between the two screens: two
  painters, as ADR-0289 §2 says.
- The engine's own painters moving onto the pen, unless one gets shorter:
  4646 owns the four left.
- A look from a file: 3235. The pen reads the look through the context, so it
  follows 3235 with no change.
- Rows in aligned columns: 4652, on this pen.

**Estimated size:** about 950 lines (code 400, tests 400, docs 150).

## Implementation steps

1. Write the painter of the proof as you would want to read it, then the
   pen it needs. Compare it with the game's rewind list
   (`crates/ui/src/screens/battle/glyph/rewind.rs` and `playdate/rewind.rs`),
   the smallest pair: the pen must say all it draws, or the notes say what
   is missing.
2. `PenRole` and its resolving in `WidgetLook`.
3. The pen, method by method, with a test in each look.
4. An amendment to ADR-0289: a game's panels take the look too.
5. The book's section on looks, and `skills/shuyi-screen`.

## Acceptance criteria

- [x] One painter gives both snapshots of the proof, and names no color and no `BoxStyle`.
- [x] A panel opened with the pen wears the frame the game names (`GameData::nine_slice`), and not in the black and white look. A frame that the game's `panel_look` picks stays in both (ADR-0289 §5).
- [x] A game that paints a focused row its own way (`GameData::focus_row`) sees the row with its text on it.
- [x] Nothing the pen prints leaves the panel's inside, for any position and text, but the two ends of a `rule`.
- [x] The notes say which of the game's six pairs could become one painter.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each method in both looks; `Off` with and without a mark.
- Property: for any rectangle, position and text, only cells of the panel
  change, and of its border only a rule's ends.
- Snapshot / integration: the proof, in both looks.

## Completion notes

`PanelPen` and `PenRole` (`crates/ui/src/widgets/pen.rs`), with
`WidgetLook::color`, the field `WidgetLook::game_colors` and
`PanelKind::Game`. The proof is a field of crops painted by one function in
both looks (`one_painter_of_a_field_in_both_looks_snapshot`), and Moon
Garden's shed in the book's snippets. ADR-0319 has the choices.

Deviations:
- **The last column inside the border stays free too**, not the first alone:
  `size()` is the panel's less four columns and two rows, the room a menu's
  text has.
- **`right` and `cut` return a column too:** `right` the one its text starts
  in, so a painter cuts the name before a number to the room that is left.
- **`focus_row` marks a row that isn't enabled itself**, in the first
  column: a black and white look has one color for both bars.
- **`WidgetLook::color` is public**, for what a painter draws through
  `buffer()`.
- **Text cut by the panel's side is noted as lost** (`GlyphBuffer::lost_text`),
  as text past the frame's edge is.
- The menu's rule and the pen's are one function (`WidgetLook::rule_on`).
- The amendment to ADR-0289 is an ADR of its own that extends it, as
  `write-adr` says.

Which of the six pairs of the Context could become one painter:

| Panel | One painter? |
| ----- | ------------ |
| fight box | yes: two columns placed by `size()` |
| experience and level up | the experience bar and the class box, yes; the level-up page, no: its face and its rows are laid out differently |
| rewind list | the list, yes; its question, no: in the panel on one screen, a window on the other |
| shop | the box that asks about a sale, yes; the list, no: a line says what an item is on one screen, a row under the list on the other |
| combat forecast | no: on the small screen it drops rules and notes to fit |
| unit details | no: one page on one screen, four on the other. The lines of a weapon and of a piece of gear could be shared |

What the pen doesn't say of what the rewind list draws, each reached through
`buffer()`: the marks in the border where there is more, which 4652 paints for
its lists, and an entry wrapped over several rows in focus, which is a
`focus_row` for each row, so the game's hook is asked once a row. The fight
box inverts a name alone, not its row, and the forecast's bar shows in a third
shade what would be lost: both are cells through `buffer()` too.
No ticket: a panel that needs one of these as a method hasn't been written
on the pen yet.

No break.

Game: game#1046

Skills: `skills/shuyi-screen` has the pen beside the widgets.

Coordinated: no peers told (the conductor's instruction)

Open pull requests that touch the same files: #1281 (3201) adds
`PanelKind::Credits` where this adds `PanelKind::Game`, and both take tile 8
of the toy's card for theirs. Whoever lands second keeps both kinds, gives its
own tile 9, and lists both in `marked_rows`; the card's size is the same in
both. #1247 (4134) and #1237 (3257) change other lines of the book's page
and the skill: a merge keeps both sides. `cut` is one cell too wide where the
`…` takes two, as for every caller: 4117 fixes it.

Follow-ups: none
