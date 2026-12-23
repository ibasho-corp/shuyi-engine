---
id: "4199"
title: "The pause menu and the end of a run wear the game's panel frame, and the menu's text look its colours, as every other engine box does"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4199 — Every engine box wears the game's look

## Context

Found by the audit of 2026-12-22, by two auditors on their own, read in
the code.

A game reskins the engine's boxes in one place. `GameData::panel_look`'s
doc (`crates/ui/src/ctx.rs:281`) says "a game frames every engine box by
naming one picture", and `Ctx::panel_look`'s that "every engine skin that
draws a box asks this first" (ADR-0231). Two painters don't:

1. **The pause menu and the end of a run.** `paint` in
   `crates/ui/src/screens/run/glyph.rs:96` builds its `PanelLook` and
   hands it to `buf.panel` without asking. `PanelKind`
   (`crates/ui/src/frame/draw.rs:260`) has no variant for them. The menu
   inside does ask. So a game that names a `"panel"` picture gets a framed
   menu inside a plain lined box, on the two overlays most games show.
   Neither screen can be given a painter of the game's own, so the game
   can't mend it without writing both again.
2. **The menu's text look.** `crates/ui/src/widgets/menu/text.rs:150`
   fills its box with the palette's panel colour and takes only the
   `.frame` of the game's answer. The glyph look of the same menu uses the
   answer's background for the box, its rows and the text in focus. So a
   game that recolours its boxes gets one menu recoloured and one not. No
   engine screen or example uses the text look, so only a game that does
   both sees it.

A search for `.panel(` in `crates/ui/src` finds every other box a player
sees asking first: Options, Key bindings, the layout picker, Profiles, the
text box, questions, name entry and menus. The two debug painters don't,
and are the developer's.

No test paints either overlay in a framed look.

## Nick input

None.

## Scope

**In:**
- **`PanelKind::Run`** for both overlays. The enum is `#[non_exhaustive]`,
  so this is additive.
- `run/glyph.rs` passes its look through `ctx.panel_look`, and prints the
  title, the lines and the help on the look's background.
- The menu inside keeps its own box and its own kind, as today.
- `menu/text.rs` takes the whole look once: the rectangle and the text in
  focus use its background. The other colours stay the palette's, as in
  the glyph look.
- `GameData::nine_slice`'s doc lists the boxes that wear `"panel"`: add
  these two. `Ctx::focus_row`'s doc says that a menu in the text look isn't
  handed over, since a `FocusRow` holds cells.
- **Either order with 4116:** if 4116 is done, the new kind's look is a row
  of its `PanelKind::engine_look`, and `run/glyph.rs` calls that. If not,
  build it in `run/glyph.rs` as today, and 4116 moves it into its table.

**Out (do not do):**
- A dimmed screen under the overlays, and more rows in the pause menu
  (4159 does it).
- The look file (4103 does it).
- Title plates (3293 does it): these boxes have their title inside.
- The debug painters.

## Implementation steps

1. Write the guard test first and see it fail for the two overlays.
2. Add the variant and its docs. In `toy.rs`, `kind_tile` and the toy's
   card picture need a tile for it. Mend each `match` over `PanelKind` in
   the crate that the compiler names.
3. Change `run/glyph.rs`, then `menu/text.rs`.
4. Take snapshots of both overlays in the framed toy.

## Acceptance criteria

- [ ] In `toy::framed()`, the pause menu's and the run end's frames hold
      the tile of `PanelKind::Run` and the tile of `PanelKind::Menu`.
- [ ] Under `Toy::with_panel_look(recolored)`, both overlays and the text
      look's rectangle and focused run are in `RECOLORED`.
- [ ] With no frame and no hook, every existing snapshot is unchanged.
- [ ] **Guard:** a source scan over `crates/ui/src/screens`, `widgets` and
      `dialogue` fails on a function that calls `.panel(` with a look it
      built itself and doesn't ask `panel_look`, with the functions that
      are handed a look listed by name. And one test paints each engine
      box in `toy::framed()` and finds its kind's tile.
- [ ] The completion notes have a `Behaviour:` line: a game that names a
      `"panel"` frame, or overrides `panel_look` for every kind, sees its
      pause and run-end boxes change. The worker first searches the game
      for `PanelKind` and `panel_look`, and says what it finds.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-ui`'s clippy and tests pass locally.

## Tests required

- Unit: the framed and the recoloured cases above.
- Snapshot: both overlays in the framed toy.
- Source scan: the guard.

## Completion notes
