---
id: "4641"
title: "Text runs draw Chinese: a language names its text fonts, and text-font bakes only the characters its text uses"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["4195"]
nick_input: none
completed:
---

# 4641 — Text runs draw Chinese: a language names its text fonts, and text-font bakes only the characters its text uses

> **For 0.2.0** (Nick, 2026-12-30, `docs/decisions.md`, D-2026-12-30.6): translation is in this release.

## Context

1. **The request:** a request from the game Tarrowby Idle
   (https://github.com/ibasho-corp/tarrowby-idle), which draws all its text
   as text runs, in fonts it bakes. Its first language is Simplified
   Chinese.
2. **The job:** a game that draws in proportional fonts is shown in
   Chinese, in a Chinese font, with no code that picks one.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** what a cell atlas has per language
   (`LangInfo::wide_font`, and the characters `AtlasChars::of_lang` gathers
   from the packs), for proportional fonts.
5. **An example from another genre:** a visual novel in Japanese and in
   Chinese, whose shared characters are drawn differently in each.

**What there is, and who does the rest:**
- **Line breaks** between characters, with no comma at a line's start and
  no opening bracket at its end, exist in cells alone. 4192 (open) gives
  text runs the same rule, and this ticket doesn't.
- **Fallback fonts** inside a run: 4195 (done), with
  `FontTable::set_fallbacks` and `Face::fallbacks`. It left out an order
  for each language, which is this ticket. One order for all
  draws a character that Japanese and Chinese share in one shape for both.
- **`text-font`** (`crates/cli/src/text_font.rs`) keeps fixed ranges and
  `--glyphs`. It never reads the game's text, so a Chinese font needs its
  characters listed by hand, again at each new line.
- **Its one page** is 256 pixels wide, or the widest glyph, and is refused
  past 4,096 (`MAX_SIDE`) tall. Glyphs of 16 × 16 with an outline page fit
  about 3,100 times; of 32 × 32, about 800. A game's Chinese text uses one
  to three thousand characters (an estimate), so a heading size doesn't
  fit, though a wider page would hold it.

## Nick input

None.

## Scope

**In:**
- **A language names its text fonts.** `LangInfo` gains `text_fonts`
  (`#[serde(default)]`): for a font's id, the ids to draw from in this
  language. `text_fonts: {"fonts/body": ["fonts/body_zh"]}`. A pack that
  names none takes its chain's (`Lang::chain`).
- **The order for a character:** the run's font, the language's, then
  4195's fallbacks. So Latin letters and digits keep the game's own look
  inside a Chinese line. When the language has `wide_punctuation`, the
  characters of `WIDE_PUNCTUATION` (`“ ” ‘ ’ … —`) come from the language's
  font first: a Latin font has them too, too narrow for Chinese.
- **No call changes.** The font table makes a language's faces when it is
  handed the languages, and a new `Ctx::face(id)` gives the one for the
  language shown. `FontTable::get` stays as it is. A changed language draws
  the next frame in its fonts.
- An id the table lacks is a problem of `shuyi check`, with its file.
- **`text-font --text <tag>`** keeps the characters of that language's text
  (`Lang::texts`, of the packs on its chain and not the source's) and
  `--glyphs`, and not the fixed ranges. A character the font lacks is
  listed, not refused.
- **A wider page when one is needed:** the width doubles from 256 until the
  glyphs fit, at most `MAX_SIDE`. A font that fits today gives the same
  bytes. Past 4,096 × 4,096 it is refused as today.
- **`shuyi check` keeps it true:** in a language that names text fonts,
  each character of its text is in the font or one it names, else a problem
  names the character, the key, and the `text-font` command that bakes it.
  A language that names none isn't checked, since its text may be drawn in
  cells.

**Out (do not do):**
- Line breaks (4192 does it).
- Fallbacks that are the same in every language, and `TextRun::missing`
  (4195 does it).
- Several pages for one font. A ticket of its own when a size needs it.
- Shipping a Chinese font with the engine. The game brings one, under a
  license it may ship.
- Baking at build time or while the game runs.
- Vertical text, and shaped scripts (2908, parked).

**Additive:** no break. `LangInfo` may grow (ADR-0039 kind 5).

**Estimated size:** about 750 lines (code 300, tests 350, docs 100).

## Implementation steps

1. `text_fonts` in `LangInfo`, `docs/formats.md` and the pack's checks.
2. A language's faces in `crates/assets/src/font/table.rs`, over what 4195
   shipped, and `Ctx::face`.
3. `--text` in `text_font.rs`, with the game's tools as `font-atlas` has
   them; share the walk of `AtlasChars::of_lang`.
4. The page's width.
5. The check and its problem code.
6. An amendment to ADR-0178, the book's part on text runs, and the skills
   `shuyi-import-art` and `shuyi-screen`.

## Acceptance criteria

- [ ] With two toy fonts for the same character, a run in `ja` and one in
      `zh-Hans` draw different pictures, by the packs alone.
- [ ] In `zh-Hans`, `HP 12` inside a Chinese line is drawn from the game's
      own font, and `“` from the Chinese one.
- [ ] A game with no `text_fonts` has the same frames as before.
- [ ] `--text zh-Hans` bakes a character that only the pack `zh`, on the
      chain, uses, and none that no text uses.
- [ ] Glyphs that need more than 4,096 pixels at a width of 256 are baked
      on a wider page, and every font baked in the tests today has the same
      bytes.
- [ ] After a new character is written in a pack, `check` fails, naming it
      and the command; after that command it passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the order for a character, a pack that takes its chain's fonts, the
  page's width at each step and one glyph past the last.
- Snapshot: a run that mixes Latin and Chinese on one baseline.
- Integration: the last criterion, on a temporary game.

## Completion notes

*(Filled in by the session that completes the ticket.)*
