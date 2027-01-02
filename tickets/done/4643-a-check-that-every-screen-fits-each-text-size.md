---
id: "4643"
title: "A check that every screen fits each text size the game offers: a Harness walk that names the screen, the size and the text cut or drawn past an edge"
type: feature
milestone: "Engine: accessibility"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: done
blocked_by: ["2323"]
nick_input: none
completed: 2027-01-02
---

# 4643 — A check that every screen fits each text size

## Context

Split from 2323 for its size. 2323 lets a game offer text sizes
(`GameData::text_sizes`) and the player pick one: the font is drawn 2 or
3 times its size, in cells as many times bigger, so fewer of them fit. A
screen laid out from the buffer's size keeps working; one that assumes 80
columns prints past the edge or cuts its text, and today only someone
looking finds it.

What 2323 leaves ready, used by nothing yet:

- **Text past an edge** is noted while something watches the buffer:
  `GlyphBuffer::watch_lost_text`, `lost_text` and `LostText`
  (`crates/ui/src/frame/glyph_buffer/lost.rs`), and the frame made for a
  new size goes on watching (`Game::sync_text_size`).
- **Text cut to its box** is noted by `GlyphBuffer::cut_text` and
  `cut_styled`, which no painter calls: each calls the free `cut` or
  `StyledText::cut` with the buffer's widths.
- **The toy** offers two sizes with `Toy::with_two_text_sizes()`: 80 × 40
  cells, and 40 × 20 at scale 2 (`crates/ui/src/toy.rs`).

## Nick input

None.

## Scope

**In:**

- **The painters cut through the buffer**, so a cut is noted. The frames
  don't change. The callers: `crates/ui/src/frame/draw.rs` (`panel`,
  `print_centered`, `print_cut`), `crates/ui/src/screens.rs` (two),
  `crates/ui/src/screens/key_bindings/glyph.rs` and
  `crates/ui/src/dialogue/preview/glyph.rs`. Grep `cut(` for any added
  since.
- **`shuyi_platform::harness::check_text_sizes<G>(start: impl Fn() ->
  Harness<G>, stops: &[Stop<G>]) -> Vec<TextSizeProblem>`**, behind the
  `harness` feature. For each stop and each of `Ctx::text_sizes()`: a
  fresh Harness, the size set with `Ctx::preview_settings`, the stop's
  `reach`, then the last frame's `lost_text()` and its text runs whose
  `TextRun::cut` is set. A stop that ends with another screen on top is a
  finding too. The harness needs a way to turn the watch on before
  `reach` and to draw one frame after it.
- **`Stop { screen, reach, skip }`**, as 2353 describes it: the screen's
  name, the script that opens it from the start, and the cells not to
  read.
  **Either order with 2353:** if 2353 is done, use its `Stop` and its cut
  finding (`shuyi_platform::harness::walk`), and make its walk run at
  every offered size; if not, build `Stop` here, and 2353 moves its walk
  onto it.
- **`TextSizeProblem`**, `#[non_exhaustive]`, with a `Display` naming the
  screen, the size's label, the cell, the text, and the text key when
  exactly one message of `Lang::texts` gives that text (a message with
  placeholders matches around them).
- **The toy's test:** every toy screen has a stop, and the check finds
  nothing at either size. Fix the toy screens it finds.
- **The options screen at 40 columns** is one it will find: the values
  start in a fixed column, so the volume bars lose their number and
  `Right-handed` ends under the panel's edge (2323's snapshot
  `options_large`). Give the values the room there is.
  The profiles screen's help line is another: with its folder, export and
  import actions it is cut there (`profiles_large`).
- **The guide:** a paragraph on the check in `docs/accessibility.md`,
  *Text size*.

**Out (do not do):**
- fixing a game's own screens (the game's tickets, once the check says
  which);
- `shuyi_assets::dialogue::lines_at_longest`: it needs a box width the
  screens keep private. A text box too wide shows as text past an edge;
- text not from a key, and the pseudo-language (2353);
- the four consoles of an `Aspect::Expand` game (2376).

**Estimated size:** about 700 lines (code 350, tests 300, docs 50).

## Implementation steps

1. Read `lost.rs`, `crates/platform/src/harness.rs`, 2353's *Scope* and
   whether it is done.
2. Move the painters to `cut_text` and `cut_styled`, with a test per
   caller that the cut is noted; no snapshot changes.
3. Write `Stop`, `TextSizeProblem` and `check_text_sizes`, in
   `crates/platform/src/harness/text_sizes.rs`.
4. Write the toy's stops and its test, and the failing screens' tests.
5. The guide, `cargo xtask api`, and the gates.

## Acceptance criteria

- [x] The toy game at both its sizes draws every screen with no text cut,
      by the check.
- [x] A screen that prints at column 79 at every size passes at 80
      columns and fails at 40, the finding naming the screen and the size.
- [x] A text cut to its box and a cut text run are each a finding, with
      the text key when one gives the text.
- [x] A stop whose script ends on another screen is a finding.
- [x] No existing snapshot changes but `options_large`, which shows each
      value whole, and `profiles_large`, its help line whole; and, as the
      toy's own console is 40 columns too (see the notes),
      `options_with_the_language_row` and the pictures
      `lobby_fade_half_way` and `lobby_dissolve_half_way`.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) names the check beside the Text size row, or the notes have a `Skills:` line.
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each painter's cut is noted; the key found for a text, with and
  without placeholders, and none when two keys give it.
- Harness: the toy at both sizes; a bad screen, a cut run and a missed
  stop, each with its finding's text.

## Completion notes

`shuyi_platform::harness::check_text_sizes` starts the game once for each
stop and text size, and lists the text cut, or printed past an edge, with
its text key when one message alone gives it. The engine's painters cut
their text through the buffer, so the check sees each cut. In
`crates/ui/tests/it/text_sizes.rs` every screen of the toy and of the
engine passes at 80 × 40 cells and at 40 × 20. Three guards there and in
the crates fail a new engine screen with no stop, a painter that cuts by
hand, and a screen that stops fitting.

What the check found at 40 columns, fixed here:

- Options: the values start as near the labels as they can where a value
  would not fit.
- Profiles: the help line takes two rows when it is too long for one.
- Key bindings: each action takes two rows, its slots under its label, the
  panel is as wide as the console, the switch's second name may have a row
  of its own, and the help line may take two.
- The layout picker: its panels are as wide as the console at most, the
  legend goes under the keyboard, or stands alone where both don't fit, and
  the panels that fit show round the focused one, with `▲` and `▼`.

Deviations:

- `Stop` is named `ScreenStop`: the test prelude, where a game finds the
  check, already has `shuyi_core`'s `Stop`.
- `ScreenStop::skip` is a `fn(ConsoleSpec) -> Vec<Rect>`, not a `Vec<Rect>`: the
  cells of a part of the screen change with the text size. 2353 is amended.
- Three more snapshots changed than the ticket foresaw: the toy's own
  console is 40 columns, so its options (`options_with_the_language_row`,
  `lobby_fade_half_way`) and its Key bindings (`lobby_dissolve_half_way`)
  follow the same rules. Each was looked at.
- The picker's small layout is the one 4108 and 4646 planned; both tickets,
  and 4198 (the mouse can't reach a layout that is scrolled away), say what
  is there now.

Behaviour: shuyi-ui: on a console too narrow for a value, the options screen's values start further left
Behaviour: shuyi-ui: a profiles screen's help line too long for the console takes two rows, and the line saying where the saves are goes up a row
Behaviour: shuyi-ui: on a console too narrow for key names of three cells beside the labels (40 columns, with the toy's), the Key bindings screen shows each action's slots under its label
Behaviour: shuyi-ui: where its panels don't fit, the layout picker narrows them, shows those round the focused one and records a hit area only for a panel shown
Behaviour: shuyi-ui: a `GlyphBuffer` that watches for lost text also notes a text the engine's own painters cut

No break: the additions are `Game::watch_lost_text` and the harness's
`ScreenStop`, `TextSizeProblem` and `check_text_sizes`.

Size: 1,720 counted lines, the toy passes the check only with every screen it found fixed, and that work was finished and tested with it

Follow-ups: none
Coordinated: no peers told (the conductor's instruction)
