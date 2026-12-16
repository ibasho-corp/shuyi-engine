---
id: "3829"
title: "lines_at_longest is a true upper bound, so a line the dialogue check passes fits the box with any player's name, held with oracle properties over the check and the player"
type: bug
milestone: After MVP
tier: 0
model: opus-5.5 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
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

- [ ] The oracle property holds over 1,024 cases per language after the
      fix, and fails on today's code (checked before the fix).
- [ ] `{n:a}cb.` at width 9 with `x yyyxyxy` counts 3 lines.
- [ ] The check/player property holds.
- [ ] The doc of `lines_at_longest` states a bound the property proves.
- [ ] Guard (AGENTS.md rule 14): the two properties and the fixed
      counterexamples.
- [ ] The completion notes have a `Behaviour:` line: some game lines
      that passed may now fail the check at the next pin bump.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the box oracle (step 1); the check/player agreement (step 3).
- Unit: the fixed cases (step 4).

## Completion notes

*(Filled in by the session that completes the ticket.)*
