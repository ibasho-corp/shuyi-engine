---
id: "4130"
title: "A button widget and a pressable card widget, and a menu item that shows a picture"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4130 — A button widget, a pressable card widget, and a menu item with a picture

## Context

1. **The request:** a request from the game Wurmvor Idle
   (https://github.com/ibasho-corp/wurmvor-idle), an icon-driven idle
   game whose pages are grids of pressable cards (a picture, a name, a
   few numbers) and a side menu of entries with pictures. The request
   is this engine ticket.
2. **The job:** a screen places a button or a card, and gets "pressed",
   with hover, focus, disabled and a modifier-click, without writing hit
   handling itself; a menu's entries show a picture beside their label.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** `crates/ui/src/widgets/` holds `ask`, `list`,
   `menu`, `name_entry` and `text_label`; there is no standalone button
   or card. 3234 plans a toggle, a slider, a choice, a scroll panel, tabs
   and a tooltip, and 2330's `.ui.ron` lists no button either. A
   `MenuItem` (`crates/ui/src/widgets/menu.rs:57`) has a label and no
   picture. A hit is a `Hit` (`crates/ui/src/frame/hit.rs`), and a
   picture is a `Picture` (`crates/assets/src/image.rs:287`) drawn as a
   `Sprite`.
5. **An example from another genre:** a deckbuilder's shop of cards; a
   management game's build menu with an icon per entry; a level-select
   grid.

## Nick input

None.

## Open questions

- Q1 [technical] What is the API's shape? | default: as `menu` | settled by agent: Scope, *Settled by the cold read*
- Q2 [fact] What is 2415's modifier field? | default: `held` | settled by doc: `crates/ui/src/input/pointer.rs`
- Q3 [technical] (needs Q1) Who moves focus among cards? | default: the screen | settled by agent: Scope, *Settled by the cold read*
- Q4 [look] How do hover, pressed, focused and disabled look in the glyph skin? | default: the menu's focus style, the dim role for disabled | open
- Q5 [technical] (needs Q1) A picture's row height? | default: rounded up to whole cells | settled by agent: Scope, *Settled by the cold read*

## Scope

**In:**
- `Button`: a label (a text key or text), an optional `Picture`,
  enabled, and a value. Its plain-data view has `hover`, `pressed`,
  `focused` and `disabled`. A glyph painter draws it.
- `Card`: makes a laid-out `PxRect` one `Hit`, with hover, click and
  modifier-click (2415's `held` modifiers); the screen paints what is
  inside it. It plays `MenuSound` (`crates/ui/src/audio.rs:77`) on a
  press.
- `MenuItem::with_picture(Picture)`, painted left of the label as a
  `Sprite` by the glyph skin, with the row's height taken from the
  picture's when larger.
- Each is reachable by keyboard and pad (ADR-0134 §7): focus and
  Confirm press it.
- New public types follow ADR-0039 (`#[non_exhaustive]`, a constructor
  and `with_` methods).
- **Either order with 3230:** if 3230 is done, `Button` and `Card`
  implement its widget contract; if not, build them as `menu` is built,
  and 3230 moves them onto the contract with the others.
- **Either order with 2330:** if 2330 is done, add `Button` and `Card`
  nodes to `.ui.ron`; if not, nothing to do (2330 adds both nodes when
  it lands).
- **Either order with 4132:** if 4132 is done, its nav menu shows each
  page's picture through `MenuItem::with_picture`; if not, nothing to do
  (4132 uses the pictures when it lands).

- **Settled by the cold read:**
  - `Button` and `Card` take plain data in and give a result out, as `menu` does.
  - Modifiers come from 2415's `held` on the pointer input.
  - With 2354 open, the screen moves the focus among cards and passes `focused` to each.
  - A picture's height is rounded up to whole glyph cells for a menu row.

**Out (do not do):**
- Dragging (3233).
- Tooltips, toggles and tabs (3234).
- An inline picture inside a text run (3267).
- Layout (2329).

**Estimated size:** about 900 lines (code 400, tests 350, docs 150).

## Implementation steps

1. Read `menu`, `ask`, `Hit`, `grid_item` and 2415's modifier clicks.
2. Write `Button` and `Card` with their views and glyph painters.
3. Add `MenuItem::with_picture` and its paint.
4. Add Harness click and keyboard tests, snapshots, and a section in
   the book's UI chapter.

## Acceptance criteria

- [ ] A Harness click on a card yields its value once; a click outside yields nothing.
- [ ] A disabled button yields nothing on a click or on Confirm.
- [ ] A Shift-click on a card is reported with its modifier.
- [ ] A menu with pictures matches its snapshot, and a menu without them is painted as before (the existing snapshots pass unchanged).
- [ ] Each widget can be focused and pressed with the keyboard alone (a Harness test).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the views' states.
- Integration: Harness clicks, modifier-clicks and keyboard presses.
- Snapshot: a button in each state; a menu with pictures.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
