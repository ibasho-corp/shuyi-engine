---
id: "3829"
title: "lines_at_longest is a true upper bound, so a line the dialogue check passes fits the box with any player's name, held with oracle properties over the check and the player"
type: bug
milestone: After MVP
tier: 0
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2027-01-02
---

# 3829 — lines_at_longest is a true upper bound: a line that passes fits with any name

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (turn every bug we have ever fixed into a property test).

The dialogue check counts a line's box rows with `lines_at_longest`
(`crates/assets/src/dialogue/check.rs:277-300`). It writes each name
token as an unbroken run of `W`s of the longest name's width, and its
doc says "A line that fits the box here fits it with any player's name"
(line 282). That claim is false: a name may hold single spaces between
words (`crates/ui/src/widgets/name_entry.rs:12`), and the box (`word_wrap`,
`crates/assets/src/text.rs:193`) then
breaks the name at a space, which can take one more row than the
unbroken run.

A counterexample, checked by hand: `{n:a}cb.` in a box 9 cells wide,
with the name `x yyyxyxy` (9 cells). The check sees `WWWWWWWWW` then
`cb.`: 2 lines. The filled text wraps to `x` / `yyyxyxycb` / `.`: 3
lines. A scratch oracle comparing `word_wrap(filled).len()` with
`lines_at_longest` found about 9,800 counterexamples in 1.2 million
tries in English with spaced names, and about 1,700 in 0.5 million in
Japanese (kinsoku breaks).

A second, cheaper property has no counterexample today: when the check
accepts every token (`token_problems(text, &NoTokens, Some(&names))` is
empty), `Named::fill` leaves no `{n:` or `{N:` behind. 2240 added
`Named`; its `Hello, {n:smith}.` case is a fixed case here.

This is the class of a check and the player disagreeing; 2240 tested it
by example only.

## Nick input

None.

## Scope

**In:**
- An oracle property: the filled line's rows never exceed
  `lines_at_longest`'s count.
- The fix in `lines_at_longest`, and its doc at `check.rs:282` made true.
- A property over the check and `Named::fill`.
- **Either order with 2241:** if 2241 is done, run the oracle with a
  speaker's own limit too (its per-speaker width); if not, nothing to do
  (2241 keeps this ticket's oracle green when it adds the speaker's
  limit).

**Out (do not do):**
- A speaker's own limit (2241).
- Changing how the box wraps (`word_wrap`): the check follows the box.
- Changing `NameRules`.

## Implementation steps

1. In `crates/assets/src/dialogue/tests.rs`, write the oracle proptest.
   Generator: a language (English, Japanese), lines from that
   language's alphabet with kinsoku characters and 0..3 name tokens;
   names valid under `NameRules` with `text_width <= longest`, with
   0..3 single spaces; box widths `2..=48`; `longest` in `1..=16`.
   Property: `word_wrap(fill(line, name), width).len() <=
   lines_at_longest(line, width, longest, ..)`.
2. Fix `lines_at_longest` to take the worst case over the name broken
   at each possible word gap and at each wide-character break. Let the
   property decide which form is sound; record the reasoning in the
   function's doc, which replaces the false sentence at line 282.
3. In the player's tests (`crates/ui/src/dialogue/player/tests.rs`;
   `Named` is at `crates/ui/src/dialogue/player.rs:77`), add a
   property: for generated texts and
   names, if `token_problems(text, &NoTokens, Some(&names))` is empty,
   `Named::fill` leaves no `{n:` or `{N:` in its output.
4. Keep as fixed cases: `{n:a}cb.` at width 9 with `x yyyxyxy`; the
   other two counterexamples the oracle prints first on today's code
   (one English, one Japanese), written into the test with their exact
   inputs; and 2240's `Hello, {n:smith}.`.

## Acceptance criteria

- [x] The oracle property holds over 1,024 cases per language after the
      fix, and fails on today's code (checked before the fix).
- [x] `{n:a}cb.` at width 9 with `x yyyxyxy` counts 3 lines.
- [x] The check/player property holds.
- [x] The doc of `lines_at_longest` states a bound the property proves.
- [x] Guard (AGENTS.md rule 14): the two properties and the fixed
      counterexamples.
- [x] The completion notes have a `Behaviour:` line: some game lines
      that passed may now fail the check at the next pin bump.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the box oracle (step 1); the check/player agreement (step 3).
- Unit: the fixed cases (step 4).

## Completion notes

`lines_at_longest` is now the most rows over every text a token may
become, found in `crates/assets/src/text/most.rs`:
- **Where every word fits the box**, the worst is the longest name as one
  unbroken word, kept together with the character before it: any other name
  only adds places to break and takes cells away, and the box's greedy
  wrap is the shortest for its places to break. One pass counts it, with
  no allocation but the list of the line's parts.
- **Where a word is wider than the box** it is cut, and a break before the
  cut can cost a row. There every filling is followed at once, keeping the
  most rows for each place the last line can end.

**Before the fix** the oracle failed in both languages. English, after 10
cases: `{n:a}a.aaaa`, width 4, longest 13, name `'yy'7 'x'éyxx`: 6 rows, 5
counted. Japanese, after 34: `{n:a}aa`, width 3, longest 6, name `あああ`:
4 rows, 3 counted. Both are fixed cases beside `{n:a}cb.`.

**How tight.** For one token the count is exact: a property compares it
with every text of up to 3 cells (and, run once, 4). For text with spaces
another property holds it equal to the old count while no word, its token
filled in, is wider than the box. Three places it can be higher than a
typed name needs: a name that breaks without a space (narrow kana) counts
in every game, as the widths don't say what else the font draws; any
closing punctuation counts as part of a name; and a name used twice in a
line counts at its worst each time.

**The repository's own scenes:** no `.dlg` file here has a token, so none
counts differently and none is newly refused.

Deviations:
- The oracle is in `crates/assets/src/dialogue/tests/longest.rs`, not in
  `tests.rs`, which is long.
- Left out of the bound is a text that ends with an opening bracket or a
  no-break space: no name box types one, and counting it would refuse
  Japanese lines no name breaks.
- A token left as written (unknown, or a name with no table) now wraps as
  written, not as one run.

No ticket: `{N:<id>}` makes a first `ß` into `SS`, a cell more than
`Names::longest` counts; no word starts with one.

2241 is open, so the oracle runs with the box's width alone.

Guard: `no_english_name_takes_more_rows_than_counted`, `no_japanese_name_takes_more_rows_than_counted` and `some_text_takes_every_row_counted` hold the count to the box, and `a_text_the_check_passes_is_shown_with_no_name_token_left` holds the player to the check
Behaviour: shuyi-assets: a dialogue line with a token may now be refused as taking more lines than the box shows, where a name could push it there: in text with spaces, only a line with a word wider than the box once its token is filled in; in Japanese or Chinese, also a line where the name must stay with the character before it. `dialogue::lines_at_longest` counts so too.
Book: none, no chapter says how the check counts a line's rows
Skills: none, no schema, template, format or problem code changed, and `shuyi-dialogue` says only that a line must fit the box
Coordinated: no peers told (the conductor's instruction)
Follow-ups: none
