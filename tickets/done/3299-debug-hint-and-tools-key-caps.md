---
id: "3299"
title: "The Debug key's hint and the debug tools name their keys in key caps"
type: feature
milestone: MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-15
---

# 3299 — The Debug key's hint and the debug tools name their keys in key caps

## Context

A request from the game: game#0266
([ticket](https://github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/0266-the-debug-hint-and-the-debug-tools-name-keys-in-key-caps.md)).
Nick watched the game's title cinematic with the debug tools on and saw
the hint `F2 debug` in plain text while every other hint draws its keys
as key caps. The game's design says every key name in a hint is a cap.
Engine 2347 gave hints key caps (`StyledText`'s key spans, drawn by
`GlyphBuffer::print_styled`) but left the debug tools plain: the hint
(`debug::hint`, a `String`), its painter (`debug::glyph::paint_hint`,
which prints plain cells), and the help lines of the debug menu, the
"Debug view" screen and the scene camera (`help_line` and `key_name`,
plain `String`s).

**The job in one sentence:** the debug tools' hint and help lines show
each key the way every other hint does.

**Friction numbers:** no friction review: a missing feature. The game
builds and paints the styled hint itself meanwhile (game#0266, marked
`engine#3299, moves (game 1519 deletes it)`); game#1519 deletes that
and moves the pin.

**The generic shape:** the engine's debug-tools text (the Debug key's
hint and its screens' help and status lines) holds each key's name in a
key span, and the engine's debug skins print it with
`print_styled`, so the frame draws caps where a game turned them on.
Nothing in it names a game concept.

**A game that isn't tactics:** a platformer with debug tools on shows
the same `F2 debug` hint in its corner and the same debug menu; its
hints draw caps, so its debug hint should too.

## Nick input

None. Nick approved this engine change for game#0266 (2026-12-15).

## Scope

**In:**
- `debug::hint` returns `Option<StyledText>`: the Debug key's name in a
  key span, then ` debug`. Its words and when it is `None` don't change.
  The Debug key is keyboard-only, so it stays a key span with a
  controller in use.
- `debug::glyph::paint_hint` takes `&StyledText` and prints it with
  `print_styled` (key colours, caps where the buffer has them),
  right-aligned one cell in from the edge, measured with the buffer's
  widths (a cap's extra cells counted), keeping its rule of not
  printing over text.
- `DebugMenuView::help`, `DebugViewView::help` and `status`, and
  `SceneCameraView::help` become `StyledText`, each key in a key span
  (the cursor keys as `cursor_keys_styled` gives them); their skins
  print them with `print_styled` / `print_centered_styled`.
- **Breaking:** the four fields' type and `hint`'s and `paint_hint`'s
  signatures change. The game's follow-up game#1519 adapts to it when it
  moves the pin; this PR merges first. The views are
  `#[non_exhaustive]` already (ADR-0039); no new type.

**Out (do not do):**
- Rewording any hint, the debug menu's items or the status words.
- How a controller's buttons read in hints (engine#3251).
- Help bars outside the debug tools.

## Implementation steps

1. `crates/ui/src/debug.rs`: `hint` builds a `StyledText`
   (`push_key(&key_name(keys, debug))`, `push_plain(" debug")`). A
   private `help_line` helper joins `(Option<StyledText>, &str)` hints
   with `SEPARATOR`, as `help_line_styled` does for named keys, so the
   cursor keys keep their arrows span.
2. The three views (`debug.rs`, `debug/view.rs`, `debug/camera.rs`)
   build their help (and the debug view's status) with it.
3. `crates/ui/src/debug/glyph.rs`: `paint_hint`, `paint`, `paint_view`
   and the camera's painter print the styled text, in the colours
   `Palette::text_colors_on` gives on the engine's background.
4. Update `debug/tests.rs` and any snapshot whose key cells change
   colour.

## Acceptance criteria

- [x] `debug::hint`'s key span holds the Debug key's name; a rebound
      Debug key changes it; it is a key span with a controller in use.
- [x] `paint_hint` draws the key as a cap (its box under the key's
      cells) where the buffer has caps, right-aligned one cell in, and
      prints nothing over text.
- [x] The debug menu's, the debug view's and the scene camera's help
      lines hold each key in a key span (tests read the views' spans).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the hint's spans (bound, rebound, a controller, debug tools
  off); `paint_hint` with caps and over text; each debug screen's help
  spans.
- Snapshot / integration: snapshots re-blessed only in the key cells'
  colours.

## Completion notes

- `debug::hint` returns `Option<StyledText>`: the Debug key's name in a
  key span, then ` debug`; a key span with a controller in use too (the
  Debug key is keyboard-only).
- `debug::glyph::paint_hint` takes `&StyledText`, measures it with the
  buffer's widths (a cap's extra cells counted) and prints it with
  `print_styled` in `text_colors_on(TextDim, Background)`; it still
  prints nothing over text.
- The debug menu's, the "Debug view" screen's and the scene camera's
  help lines, and the debug view's status, are `StyledText`, built with
  a crate-private `debug::help_line` (hints whose keys are styled:
  `cursor_keys_styled` for the cursor, `debug::key_span` for one key)
  and painted with `print_centered_styled` / `print_styled`.
- Amended engine#3202's step 3 (the sprite test's view) to build its
  help the same way, since the game's copy draws it in caps from
  game#0266 on.
- Searched the game (pin 5307ffc5) for the changed items:
  `gh search code --repo ibasho-corp/visions-of-shuyi 'debug::hint'`
  and `'paint_hint'` find `crates/ui/src/screens/mod.rs`, which game#0266
  replaces by its own styled hint marked for game#1519; no game code
  reads the three views' `help` or `status`.

Game: game#1519 adopts it (moves the pin, deletes game#0266's workaround)

Follow-ups: none (the game's pin move and the removal of its workaround
are game#1519)

Breaking: shuyi-ui: debug::hint: returns Option<StyledText> instead of Option<String>

```migration
since: 0.1.0
what: The Debug key's hint is styled text, its key in a key span.
old: 'shuyi_ui::debug::hint(ctx) -> Option<String>'
new: 'shuyi_ui::debug::hint(ctx) -> Option<StyledText>'
before: |
  let hint: Option<String> = shuyi_ui::debug::hint(ctx);
after: |
  let hint: Option<StyledText> = shuyi_ui::debug::hint(ctx);
find: ["let hint: Option<String> = shuyi_ui::debug::hint(ctx);"]
```

Breaking: shuyi-ui: debug::glyph::paint_hint: takes &StyledText instead of &str

```migration
since: 0.1.0
what: paint_hint prints the styled hint, its key a key cap where the buffer draws caps.
old: 'paint_hint(palette, hint: &str, buf, y)'
new: 'paint_hint(palette, hint: &StyledText, buf, y)'
before: |
  paint_hint(&ctx.palette, "F2 debug", buf, y);
after: |
  paint_hint(&ctx.palette, &hint, buf, y);
find: ["paint_hint(&ctx.palette, \"F2 debug\", buf, y);"]
```

Breaking: shuyi-ui: DebugMenuView::help, DebugViewView::help and status, SceneCameraView::help: StyledText instead of String

```migration
since: 0.1.0
what: The debug screens' help lines (and the debug view's status) are styled text, each key in a key span.
old: 'view.help: String'
new: 'view.help: StyledText'
before: |
  let help: String = view.help;
after: |
  let help: String = view.help.plain();
find: ["let help: String = view.help;"]
```

Book: none, the debug tools have no chapter of their own; the book's
key caps section already says hints hold keys in key spans.

Skills: none, no schema, template, format or problem code changes.
