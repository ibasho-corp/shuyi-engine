---
id: "4116"
title: "Each PanelKind has one engine look in shuyi-ui: the palette-only painters and the 14 hand-built PanelLook copies go"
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

# 4116 — One engine look per `PanelKind`

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (delete half the codebase without breaking anything: find the fluff (same behaviour, far fewer lines)).

`crates/ui` builds the same panel looks by hand and paints each widget
through two tiers of painters:

- 14 `PanelLook::new(` calls in non-test code
  (`grep -rn "PanelLook::new(" crates/ui/src`, tests excluded), each
  building the look of one `PanelKind` (`frame/draw.rs:260`) from the
  palette.
- `widgets/ask/glyph.rs` has `look` (:65), `paint` (:79, palette only)
  and `paint_in` (:85, through `Ctx`).
- `widgets/name_entry/glyph.rs` has `look` (:32), `paint_box` (:44),
  `paint_typing` (:52), `paint_typing_in` (:58), `paint_grid` (:99) and
  `paint_grid_in` (:105).
- The help footer, `print_centered_styled(buf, bottom, ...)`, appears 6
  times.

A search of the game shows it calls `ask_glyph::paint_in` (its
`save/glyph.rs` and `battle/glyph/shop.rs`) and `menu::glyph::look`,
never the palette-only `paint`. Redo the search at the game's pin before
deleting (`gh search code --repo ibasho-corp/visions-of-shuyi
'glyph::paint'`) and name the result in the notes.

## Nick input

None.

## Scope

**In:**
- `PanelKind::engine_look(&Palette) -> PanelLook` and `Ctx::look(kind)`.
- The inline looks and the `look` fns call it; `menu::glyph::look`
  stays as a one-line call, because the game uses it.
- Delete `ask::glyph::paint`, and `name_entry`'s `paint_typing`,
  `paint_grid` and `paint_box`; fold each palette-only painter into its
  `_in` form.
- A `print_help` helper for the six footers.
- **Either order with 3230:** if 3230 is done, move the widget contract's
  callers to the `_in` painters. If not, nothing to do (3230 builds on
  them).
- **Breaking:** the five removed pub fns (no game caller, per the
  search): `Breaking:` lines.

**Out (do not do):**
- 2371's one-bit `WidgetLook` and 3230's widget contract: theirs. This
  ticket gives them one preset table to start from, whichever lands
  first.
- Any change to how a panel looks: no snapshot may change.

### Before and after

Before (`widgets/ask/glyph.rs:65` and 13 more like it):

```rust
pub fn look(palette: &Palette) -> PanelLook {
    let c = |e| palette.engine(e);
    PanelLook::new(BoxStyle::Double, c(EngineColor::Text), c(EngineColor::Panel))
        .with_border(c(EngineColor::Focus))
}
```

After:

```rust
pub fn look(palette: &Palette) -> PanelLook { PanelKind::Question.engine_look(palette) }
```

About 90 production lines go net.

## Implementation steps

1. Write the guard test first: for each `PanelKind`, the look today's
   code builds (call the old fns) equals what `engine_look` will return
   (a table of the current values).
2. Add `engine_look` and `Ctx::look`; point the 14 sites at it.
3. Delete the palette-only painters; fold into the `_in` forms.
4. Add `print_help`; replace the six footers.

## Acceptance criteria

- [ ] `grep -rn "PanelLook::new(" crates/ui/src`, outside tests, finds
      only `engine_look`'s.
- [ ] Guard (AGENTS.md rule 14): the test above holds, and `crates/ui`'s
      insta snapshots and glyph tests pass with no snapshot change.
- [ ] CI's `api` job lists the five removed fns, and the completion
      notes have their `Breaking:` lines with the game search's result.
- [ ] The completion notes count the lines removed (about 90 net
      expected).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `engine_look` for each `PanelKind`, equal to the old looks.
- Snapshot: every existing `crates/ui` snapshot, unchanged.

## Completion notes

*(Filled in by the session that completes the ticket.)*
