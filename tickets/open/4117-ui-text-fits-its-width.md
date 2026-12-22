---
id: "4117"
title: "Make UI text fit its width: cut overflows by one cell when the ellipsis is wide, wrap makes an empty first line on leading spaces, and a line break and a no-break space mean the same in every text path"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4117 — Make UI text fit its width

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (find all implicit invariants, prove them or find counterexamples).

Two text-fitting contracts in `shuyi-ui` break on inputs no test tries:

- **cut.** `draw::cut` (`crates/ui/src/frame/draw.rs:49-62`) keeps
  `w.saturating_sub(1)` cells and appends `…`, assuming the mark is one
  cell wide. `CellWidths::is_wide` (`crates/assets/src/font.rs:704-707`)
  is true for wide punctuation when `punctuation` is on (a Chinese
  pack), and `…` is such punctuation. **The counterexample:**
  `cut("Backspace", 5, &widths)` with `punctuation` on returns `"Back…"`,
  six cells in a width of five: a Chinese UI overwrites its border.
  `StyledText::cut` (`crates/ui/src/text.rs:435`) has the same rule.
- **wrap.** `wrap` (`crates/ui/src/frame/text.rs:336` on, used by
  `layout`) sets `space = Some(0)` on a leading space. When the first
  word doesn't fit, the backward search from the space finds no
  non-space glyph and pushes an empty line (`start..start`,
  `text.rs:378-386`). **The counterexample:** `" A"` laid out with a
  `max_width` narrower than `" A"` but at least `"A"` puts `A` on the
  second line; with `max_lines: Some(1)` it shows nothing.

**From the audit of 2026-12-21:** a written line break and a no-break
space mean different things in the two text paths, and `shuyi check` says
nothing:

- `breaks_at` (`crates/assets/src/text.rs:56`) counts `\n` as any other
  whitespace, so `word_wrap` turns it into a space. Pixel text breaks the
  line there.
- `GlyphBuffer::print` draws a `\n` as the fallback glyph, a question
  mark. `font::undrawn` (`crates/assets/src/font.rs:844`) skips control
  characters, so the font check passes.
- The no-break space is the other way round: cells draw it as a space,
  and `shaped` (`crates/ui/src/frame/text.rs:176`) looks U+00A0 up as it
  is, and so draws the fallback in a font without it.

Visions of Shuyi wrote a `wrap` of its own that keeps line breaks.

## Nick input

None.

## Scope

**In:**
- Both `cut`s reserve `widths.of_char('…')` cells for the mark, and with
  `w` smaller than the mark, clip with no mark.
- `wrap` skips leading spaces instead of pushing an empty line.
- `word_wrap`, `wrap_hanging` and `TextBox` start a new line at `\n`. An
  empty line stays a blank row.
- `print` never draws a `\n` as a glyph: it stops there, and a debug
  build's log says to wrap the text first.
- A pixel run draws U+00A0 as the font's space when the font lacks it,
  and doesn't report it missing.
- Proptests for both contracts, and the counterexamples as fixed cases.
- **Either order with 3267:** if 3267 is done, `StyledText::cut` cuts
  styled spans: apply the same mark width there; if not, fix today's
  `StyledText::cut` (3267 keeps the rule when it changes it).

**Out (do not do):**
- Changing which characters are wide.
- Hyphenation or any other new break rule.
- A written line break in `.dlg` files.

## Implementation steps

1. In `crates/ui/src/frame/draw.rs`, compute `mark =
   widths.of_char('…')`; if `w < mark`, return the prefix that fits in
   `w` with no mark; else keep `w - mark` cells and append the mark. Same
   in `StyledText::cut`. Update the doc examples.
2. In `crates/ui/src/frame/text.rs`'s `wrap`, when the line found would
   be empty (`end == start`), advance `start` past the leading spaces and
   go on instead of pushing.
3. Split at `\n` in `word_wrap` and `wrap_hanging`, stop `print` at it,
   and look U+00A0 up as a space in `shaped`.
4. Add the proptests and fixed cases in each module's tests.

## Acceptance criteria

- [ ] `cut("Backspace", 5, …)` with wide punctuation returns 5 cells or
      fewer; `cut("Backspace", 1, …)` with a 2-cell mark returns `"B"`
      (fixed tests).
- [ ] `" A"` at the width above lays out on one line, and with
      `max_lines: Some(1)` shows `A` (fixed test).
- [ ] The proptest `a_cut_never_runs_past_its_width` passes under
      narrow, wide and wide-punctuation widths (the guard, `AGENTS.md`
      rule 14).
- [ ] The proptest `wrapping_keeps_every_glyph_once_in_order` passes:
      every non-space glyph appears once and in order; no empty line
      unless the paragraph has no glyph; no line past `max_width` unless
      it is one glyph; `max_lines` gives a prefix of the lines.
- [ ] `"a\nb"` is two lines through `word_wrap`, `wrap_hanging`,
      `TextBox` and a pixel run, and `"a\n\nb"` is three.
- [ ] No text path draws the fallback glyph for `\n`, or for U+00A0 in a
      font that has a space.
- [ ] The completion notes have a `Behaviour:` line for each change (cut
      text can be one cell shorter with a wide mark; a line break now
      breaks the line in cells) and a `Guard:` line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-ui`'s clippy and tests pass locally.

## Tests required

- Unit: the two counterexamples, and `w` of 0, 1 and 2.
- Property: `text_width(cut(t, w)) <= w` (generator: strings of ASCII,
  CJK and wide punctuation, `w` 0 to 40, three `CellWidths`).
- Property: wrap (generator: strings of words and runs of spaces,
  leading ones included, `max_width` 1 to 200 pixels, `max_lines` none
  or 1 to 4; properties above).
- Property: the same text through cells and through a fixed-width pixel
  font gives the same count of lines (words, spaces, `\n` and U+00A0).

## Completion notes

*(Filled in by the session that completes the ticket.)*
