---
id: "3823"
title: ron_text reads white space as ron does
type: bug
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-14
---

# 3823 — ron_text reads white space as ron does

## Context

Found by CodeRabbit's review of #939 (ticket 2273). `shuyi_assets::ron_text`
(2244, 3417) skips white space with `u8::is_ascii_whitespace`
(`crates/assets/src/ron_text.rs`: `Parser::trivia`, the token end in
`key_text`, and `Parser::atom`'s end, at about line 633). The `ron`
crate, which reads the same files, takes another set as white space:
`is_whitespace_char` in `ron` 0.12.3 (`src/parse.rs`) is space, tab, LF,
CR, vertical tab (U+000B), form feed (U+000C), U+0085, U+200E, U+200F,
U+2028 and U+2029. That is not `char::is_whitespace`'s set: it has no
U+00A0, and has U+200E and U+200F. A file `ron` reads, with such a character between two
entries, is refused by `ron_text::parse` (`a map entry with no ':'`). So
a tool that edits it in place refuses it: `MapText::write_back` (2273)
returns `WriteError::Edit`, and `ron_text::apply`, `set_field` and
`append_to_list` refuse it too. Nothing is written wrong; the file is
refused.

Checked 2026-12-14: no done ticket fixed white space in `ron_text`
before (`grep -rln "white space" tickets/done` names 2244 and 3417,
which chose ASCII). The class is every place `ron_text` decides what is
white space: the parser's trivia, the end of an atom (`Parser::atom`:
a value's span must stop before the white space, or `set_field` replaces
it with the value), the key text's normalisation, the line rules of the
edits (`starts_its_line`, the removal's `trim_start`), and 2273's
`keep_trailing_comment` (`crates/assets/src/grid_map/write.rs`), which
skips what the removal skips. They must agree with each other and with
`ron`.

## Nick input

None.

## Scope

**In:**
- One white-space rule for `ron_text`, the set `ron` reads with (its
  `is_whitespace_char`; read the pinned version's source,
  `~/.cargo/registry/src/*/ron-0.12.*`, as its set may change), as a
  `pub(crate)` function used by the parser's trivia, `Parser::atom`'s
  end, `key_text`, `one_value` (which trims an edit's value with
  `trim`: a value wrapped in U+200E must be accepted, as one wrapped in
  spaces is), the edits' line rules, and `keep_trailing_comment` in
  `grid_map/write.rs` in place of its `trim_start` (both where it looks
  for the comma and after it).
- A test over the whole class: for each character `ron` reads as white
  space, a text with it between two entries parses in `ron_text`, and
  each edit (`set_entry`, `remove_entry`, `set_field`,
  `append_to_list`, `apply`) gives what `ron` then reads.
- 2273's test `a_moved_features_comment_stays_where_it_was` pins
  U+0085 as a refusal (`WriteError::Edit`): it becomes a kept comment.

**Out (do not do):**
- Anything of `ron_text` but its white space: raw identifiers in keys
  are 3819's.

## Implementation steps

1. Read `ron_text.rs` (`Parser::trivia`, `Parser::atom`, `key_text`),
   `ron_text/edit.rs` (`starts_its_line`, the removal),
   `grid_map/write.rs` (`keep_trailing_comment`) and the pinned `ron`'s
   white-space test.
2. Put the rule in one function and use it in each place.
3. The class test in `ron_text/tests.rs`; turn 2273's U+0085 case into
   a kept comment.

## Acceptance criteria

- [x] Every character the pinned `ron` reads as white space parses as
      white space in `ron_text`, between entries and inside a key.
- [x] A map entry removed after such a character (U+0085, U+200E,
      U+2028 among them) keeps its `//` comment through
      `MapText::write_back`.
- [x] `set_field` on `(foo: true\u{200E}, bar: 1)` replaces `true` and
      keeps the U+200E.
- [x] `set_field("(foo: 1)", &[], "foo", "\u{200E}2\u{200E}")` sets
      `foo` to `2`, as a value wrapped in spaces does.
- [x] U+00A0 stays refused, as `ron` refuses it.
- [x] One function decides white space for the parser and the edits.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the class test above; 2273's U+0085 case.
- Property: random texts with random white space between entries parse
  in `ron_text` where `ron` reads them.

## Completion notes

- `ron_text::is_ron_space` (`pub(crate)`) is the one rule: `ron`'s
  `is_whitespace_char` of 0.12.3, with `is_line_space` (it but `\n`) and
  `trim_ron_space` built on it. It is used by `Parser::trivia`,
  `Parser::atom` (which now steps by `char`), `key_text`, `one_value`,
  `apply`'s value trimming, `add_last`'s empty-line test, the removal's
  rules (`starts_its_line`, the comma's and the line's white space),
  the pointer's raw-name trim, and `keep_trailing_comment` and
  `comma_after_comments` in `grid_map/write.rs`. The old
  `RON_SPACE_PAST_ASCII` list (3821) is gone into it.
- The old reader missed U+000B too: `u8::is_ascii_whitespace` has no
  vertical tab.
- Tests: `ron_space_is_rons` holds the rule to `ron` over every `char`
  (`["a"<c>, 2]` reads only where `<c>` is white space);
  `every_white_space_of_ron_is_read_and_kept_by_the_edits` runs each
  edit (`set_entry`, a key with the character inside, `remove_entry`,
  `set_field` with a wrapped value, `append_to_list`, `apply` and its
  undo) for each of the eleven and compares what `ron` reads;
  `a_value_ends_before_rons_white_space`, `a_no_break_space_stays_refused`
  and the property `random_ron_white_space_reads_as_ron_reads_it`.
  2273's `a_moved_features_comment_stays_where_it_was` now keeps the
  comment after each non-ASCII white space, and after it before the
  entry on its line.
- Deviation: none. `only_spaces_in` (`grid_map/write.rs`, `{  }` written
  `{}`) stays ASCII spaces: it is a choice of the writer's layout, not a
  reading of white space; `{\u{200E}}` is left as it is, which `ron`
  reads.
- Game: searched `gh search code --repo ibasho-corp/visions-of-shuyi
  ron_text` — its tuning tools (`crates/content/src/battle/tune.rs`,
  `crates/tools/src/lettering.rs`) use the edits.

Behaviour: shuyi-assets: `ron_text` reads U+000B, U+0085, U+200E, U+200F, U+2028 and U+2029 as white space, as `ron` does: a text with one between entries is read and edited, not refused; an edit's value is trimmed of `ron`'s white space only, so one wrapped in U+00A0 or U+3000 is now refused as `ron` refuses it.
Guard: `ron_space_is_rons` fails when `is_ron_space` and the pinned `ron` disagree on any `char`, and `every_white_space_of_ron_is_read_and_kept_by_the_edits` runs every edit over every one of them.
Follow-ups: none
Skills: none, the skill pack names no white-space rule of `ron_text`: a game sees `ron` and `ron_text` agree, nothing to do differently.
Book: `assets-and-formats.md` says the tool reads white space as `ron` does; `docs/formats.md` has the rule.
No break.
Nick input: none.
Coordinated: no overlap answered; told 3822, 3795, 3792, 3946, 3791, 3796, 3781 (three delivered, four queued).
Coordinated: 3822 (#947 and this PR each add a paragraph to `docs/formats.md`, in different sections; the second to land keeps both. The .dlg writer doesn't go through `ron_text`.)
