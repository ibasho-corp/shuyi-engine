---
id: "4192"
title: "Text in cells and text in a proportional font break lines by one rule, and the rule is right for Japanese, Chinese, Korean and French"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["4117"]
nick_input: none
completed:
---

# 4192 — One line-breaking rule for cells and text runs

## Context

Found by the audit of 2026-12-22, read in the code. The engine wraps text
in two places, by two rules.

**In cells** (`word_wrap`, `crates/assets/src/text.rs`) there is a
Japanese and Chinese rule, with gaps:

- `NO_START` (line 30) says it holds "the small kana". It lacks
  `ゎ ヮ ヵ ヶ`, the iteration marks `々 ゝ ゞ ヽ ヾ` and the closing
  brackets `］ ｝ 〗 〙 〟`. `NO_END` (line 34) lacks `［ ｛ 〖 〘 〝`.
  **The case:** `今日は時々雨` in 8 cells, each character wide, puts `々`
  at the start of the second line. `時々` and `人々` are everyday words.
- `breaks_at` (line 56) spares only U+00A0. `char::is_whitespace` is also
  true for U+202F and U+2007, which don't break. French puts U+202F
  before `?`, `!` and `;`, so a `?` can start a line. `print`
  (`crates/ui/src/frame/glyph_buffer.rs:1741`) draws only U+00A0 as a
  space, so U+202F needs a glyph of its own.
- U+3000, the wide space, is whitespace too, and `Lines::add` puts one
  narrow space in its place.
- Hangul is in none of `breaks_around`'s ranges (line 64). Korean breaks
  at spaces until the atlas has wide Hangul, and then between any two
  syllables. The function's comment promises the same breaks either way.

**In a proportional font** (`wrap`, `crates/ui/src/frame/text.rs:341`)
there is no such rule: a line breaks at its last U+0020, or before the
glyph that doesn't fit. So a Japanese line may start with `。` or end with
`「`, and a Latin name inside it is cut in half. Where the text holds one
early space, the line breaks there and stays nearly empty. Ticket 2334
(done) left this out on purpose, and no open ticket takes it up.

## Nick input

None.

## Scope

**In:**
- **The tables complete.** Each character added is on a "not at the start"
  or "not at the end" list of JIS X 4051 or of Unicode's line-breaking
  classes (UAX #14: CL, CP, NS, CJ, OP), and a comment says which. Settle
  `〜`, `～`, `％` and `‥` the same way: add one only where the source has
  it. `‥` goes beside `…` in the wide-only table.
- **No break** at U+202F and U+2007, as at U+00A0. Both are drawn as a
  space in cells, and in a font that lacks them.
- **U+3000** keeps its own width inside a line, and is dropped where the
  line breaks. At a text's start it is dropped, as today.
- **Korean** breaks at spaces. A syllable is split off only in a word
  wider than the line. Wide glyphs or not makes no difference.
- **One pair rule, public in `shuyi_assets::text`:** whether a line may
  break between two characters, given which characters are wide. Cells and
  text runs both call it.
- **Text runs use it.** `wrap` remembers the last place it may break: a
  space, which is dropped, or a pair the rule allows. With none, it cuts
  before the glyph, as today.
- **The language's wide quotes in a run.** `TextStyle` gains
  `wide_punctuation: bool`, `false` in `TextStyle::new`. A caller sets it
  from `CellWidths::wide_punctuation`. It turns on the quote, ellipsis and
  dash rules only: a run's widths stay the font's. The struct is
  `#[non_exhaustive]`, so the field is additive.
- `docs/formats.md:638-647` and the module docs say the rule.

**Out (do not do):**
- A font for each language in a run (4641 does it).
- `\n`, leading spaces and U+00A0 in runs (4117 does it).
- Styled spans in a run (3267 does it) and text areas (3268 does it).
- Thai, Khmer and other scripts that need a dictionary (2908, parked).
- Hyphenation, and U+2060.

**Estimated size:** about 550 lines (code 180, tests 320, docs 50).

## Implementation steps

1. In `crates/assets/src/text.rs`, write the failing cases first, then
   complete the tables and `breaks_at`.
2. Take Hangul (U+1100–11FF, U+3130–318F, U+A960–A97F, U+AC00–D7FF) out
   of `breaks_around` even where it is wide. `Lines::add` already cuts a
   piece wider than the line.
3. Give `Lines::add` the space it stands for (none, a space, or the run's
   U+3000s) in place of `spaced: bool`.
4. Make the pair rule public. It takes a closure that says which
   characters are wide, so a run can call it without a `CellWidths`.
5. In `crates/ui/src/frame/text.rs`, replace `space: Option<usize>` with
   the last allowed break. The characters on each side of a glyph come
   from its `cluster`: the last one before it in the text, and the one at
   it. So the code still holds when a shaper replaces `shape`.
6. In `print` and `shaped`, draw U+202F and U+2007 as a space, in the same
   place 4117 puts U+00A0.

## Acceptance criteria

- [ ] `今日は時々雨` in 8 cells doesn't start a line with `々`, and one
      fixed case stands for each character added to a table.
- [ ] `Vraiment` + U+202F + `?` is never split, in cells and in a run, and
      no path draws the fallback glyph for it.
- [ ] A Korean sentence breaks at the same places with narrow widths and
      with wide Hangul.
- [ ] A Japanese run never starts a line with `。`, `、` or `」`, never ends
      one with `「`, and keeps a Latin name inside it whole when the name
      fits a line.
- [ ] **Guard:** a property test over Latin, Japanese, Chinese, Korean and
      French text: wrapped in cells, and in a pixel font whose wide
      characters have double the advance, the lines are the same. It
      widens the line-count property 4117 adds.
- [ ] Every existing snapshot of Latin text is unchanged.
- [ ] The completion notes have a `Behaviour:` line for cells and one for
      runs, since a Japanese, Chinese or Korean line can now break
      elsewhere. The worker first searches the game for committed Japanese
      or Chinese frames and names what it finds.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each table character at a line's edge; U+202F, U+2007 and U+3000;
  Korean with both widths; a run with no allowed break is still cut.
- Property: cells against a run, as above; no line past its width but one
  of a single wide character.
- Snapshot: one Japanese paragraph in a text run.

## Completion notes
