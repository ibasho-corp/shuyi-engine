---
id: "4116"
title: "The engine's boxes in shuyi-ui take their look from two presets, and the palette-only painters and the hand-built PanelLook copies go"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4116 — The engine's boxes take their look from two presets

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (delete half the codebase without breaking anything: find the fluff (same behaviour, far fewer lines)).

`crates/ui` builds the same panel looks by hand and paints each widget
through two tiers of painters:

- 12 `PanelLook::new(` calls in non-test code
  (`grep -rn "PanelLook::new(" crates/ui/src`, tests and the two doc
  examples excluded), each building its look from the palette. Eleven are
  one of two looks, in the palette's text on its panel colour, with a
  title colour or a border changed at some: **single** lines in the
  border colour, or **double** lines in the focus colour. The twelfth is
  the scene camera's edge (`debug/glyph.rs:151`), on the background
  colour.
- `widgets/ask/glyph.rs` has `look` (:65), `paint` (:79, palette only)
  and `paint_in` (:85, through `Ctx`).
- `widgets/name_entry/glyph.rs` has `look` (:32), `paint_box` (:44),
  `paint_typing` (:52), `paint_typing_in` (:58), `paint_grid` (:99) and
  `paint_grid_in` (:105).
- The help footer, `print_centered_styled(buf, bottom, ...)`, appears 6
  times: twice in `debug/glyph.rs`, and in Key bindings, the layout
  picker, Options and Profiles. The level select writes a seventh, with
  `last` for `bottom`.

A look can't come from the `PanelKind` alone (`frame/draw.rs:260`).
Profiles has a single-lined panel and a double-lined box of actions, both
`PanelKind::Profiles`. Key bindings has the same two. The layout picker's
panel changes with the focus. The run box and the camera's two boxes have
no kind.

A search of the game shows it calls `ask_glyph::paint_in` (its
`save/glyph.rs` and `battle/glyph/shop.rs`) and `menu::glyph::look`,
never the palette-only `paint`. Redo the search at the game's pin before
deleting (`gh search code --repo ibasho-corp/visions-of-shuyi
'glyph::paint'`) and name the result in the notes.

Amended 2026-12-22 (audit): two presets on `PanelLook` replace one look
per `PanelKind`, which three kinds can't have, and the counts are
corrected.

## Nick input

None.

## Scope

**In:**
- Two constructors on `PanelLook` (`frame/draw.rs`), both in the
  palette's text on its panel colour:
  - `PanelLook::single(&Palette)`: single lines in `EngineColor::Border`;
  - `PanelLook::double(&Palette)`: double lines in `EngineColor::Focus`.
- The eleven sites and the `look` fns call one, with `.with_title(..)` or
  `.with_border(..)` where they differ today: the title in
  `EngineColor::Highlight` on Options, Key bindings' panel, both of
  Profiles' boxes, the text box, name entry and the picker's focused
  panel; name entry's border in `EngineColor::Border`. The picker chooses
  the preset by `focused`. `menu::glyph::look` stays as a one-line call,
  because the game uses it. The camera's edge stays as it is.
- Delete `ask::glyph::paint`, and `name_entry`'s `paint_typing`,
  `paint_grid` and `paint_box` (private); fold each palette-only painter
  into its `_in` form. The widgets' tests that call them (`ask`'s and
  `name_entry`'s) call the `_in` forms.
- A `print_help` helper for the seven footers.
- **From 3230 (done):** the widget contract's impls
  (`widgets/*/contract.rs`) call the `_in` painters already.
- **Either order with 4199:** if 4199 is done, `run/glyph.rs` passes its
  look through `ctx.panel_look` as `PanelKind::Run`: build that look with
  `PanelLook::single` and keep the call. If not, `run/glyph.rs:96` calls the
  preset with no kind, and 4199 adds its kind over it.
- **Breaking:** the three removed pub fns, `ask::glyph::paint`,
  `paint_typing` and `paint_grid` (no game caller, per the search):
  `Breaking:` lines.

**Out (do not do):**
- 2371's `WidgetLook` (done; `ask::glyph::look` and `menu::glyph::look`
  are made from it) and 3230's widget contract: theirs.
- **Either order with 4646:** if 4646 is done, the name entry's look is
  made from `WidgetLook` too; if not, nothing to do (4646 gives the look
  to the painters this ticket leaves).
- A look chosen by `PanelKind`, and a `Ctx::look(kind)`.
- Any change to how a panel looks: no snapshot may change.

### Before and after

Before (`widgets/ask/glyph.rs:65` and 10 more like it):

```rust
pub fn look(palette: &Palette) -> PanelLook {
    let c = |e| palette.engine(e);
    PanelLook::new(BoxStyle::Double, c(EngineColor::Text), c(EngineColor::Panel))
        .with_border(c(EngineColor::Focus))
}
```

After:

```rust
pub fn look(palette: &Palette) -> PanelLook { PanelLook::double(palette) }
```

About 50 production lines go net (estimated from the bodies; most come
from the palette-only painters).

## Implementation steps

1. Write the guard test first: a table with one row for each look of the
   eleven sites (the picker has two rows, focused and not; Profiles' one
   call has two), holding the style and the text, background, border and
   title colours the site builds today. The title colour is in it where
   no title is drawn too, because `Ctx::panel_look` hands the look to the
   game.
2. Add the two presets; point the eleven sites at them.
3. Delete the palette-only painters; fold into the `_in` forms.
4. Add `print_help`; replace the seven footers.

## Acceptance criteria

- [ ] `grep -rn "PanelLook::new(" crates/ui/src`, outside tests and doc
      examples, finds only the two presets' and the camera's edge.
- [ ] Guard (AGENTS.md rule 14): the table test holds, a source test
      fails on a new `PanelLook::new(` outside those three places, and
      `crates/ui`'s insta snapshots and glyph tests pass with no snapshot
      change.
- [ ] CI's `api` job lists the three removed fns, and the completion
      notes have their `Breaking:` lines with the game search's result.
- [ ] The completion notes count the lines removed (about 50 net
      expected).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the table of the sites' looks, equal before and after; the source
  test.
- Snapshot: every existing `crates/ui` snapshot, unchanged.

## Completion notes

*(Filled in by the session that completes the ticket.)*
