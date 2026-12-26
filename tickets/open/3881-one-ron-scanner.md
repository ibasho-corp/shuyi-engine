---
id: "3881"
title: "One scanner knows RON's white space, comments, strings and characters: the save bundle's layout and the map writer use `ron_text`'s"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3879"]
nick_input: none
completed:
touches: ["crates/assets/src/ron_text.rs", "crates/assets/src/grid_map/write.rs", "crates/ui/src/storage/bundle/layout.rs"]
---

# 3881 — One scanner of RON's tokens

## Context

Found twice by the audit of 2026-12-22. Three hand-written scanners know
where a RON comment, string, raw string or character starts and ends:

- `shuyi_assets::ron_text`'s private `Parser`
  (`crates/assets/src/ron_text.rs:530-699`), which refuses an unclosed one.
- `crates/assets/src/grid_map/write.rs`, in the same crate:
  `comma_after_comments` (291), `comments` (350), `block_comment` (373)
  and `literal` (396), about 85 lines with their docs.
- `crates/ui/src/storage/bundle/layout.rs`: `is_space` (26), `gap_len`,
  `block_comment_len`, `atom_len`, `raw_string_len`, `quoted_len` and
  `word_len` (to 152), about 125 lines.

They have started to differ:

- **The white space.** 3823 made `ron_text::is_ron_space` "the one rule
  this module and its writers keep", moved `write.rs` onto it, and holds
  it to the `ron` crate's own set with `ron_space_is_rons`. `layout.rs`
  still has a copy of the eleven characters, and no test compares it with
  `ron`'s. If a new `ron` changes the set, that copy stays wrong silently.
- **Byte literals.** `layout.rs` reads `b'x'` and `br"…"`. `Parser::value`
  (722) knows only `b"…"`, so `parse("(a: b'x')")` stops at the quote.
  3879 mends the parser, and adds a function that lists a text's strings
  and comments for the template's merge. This ticket needs both: `pieces`
  below takes that function's place.

No player has met a bug from this. The gain is about 100 to 140 lines
fewer net (estimated: about 210 lines of copies, against 50 to 70 for the
shared iterator and what stays in each caller), and one place for the next
fix instead of three. Tickets 3819, 3821 and 3823 each fixed a rule of
RON's text in `ron_text`, and each had to ask whether the copies needed it.

## Nick input

None.

## Scope

**In:**
- **A piece iterator in `ron_text`** that never fails, `#[doc(hidden)]
  pub` so that `shuyi-ui` (which depends on `shuyi-assets` already) can
  call it with no promise to games:

  ```rust
  pub enum Piece<'a> {
      Space(&'a str),
      LineComment(&'a str),
      BlockComment(&'a str),
      Punct(char),
      Atom(&'a str),
  }
  pub fn pieces(text: &str) -> impl Iterator<Item = Piece<'_>>
  ```

  A line comment ends before its `\n`. An atom is a string, a raw string
  or a character, each perhaps with a `b` before it, or else a word up to
  the next space, comment, quote or one of `( ) [ ] { } , :`. A piece not
  closed runs to the text's end, as both copies do now. Every piece is at
  least one character, so the iterator always ends.
- It is built on `Parser`'s own steps (`trivia`'s parts, `block_comment`,
  `string`, `raw_string`, `char_literal`, `atom`), not beside them: a
  fourth scanner would be no gain. Those steps answer an error when a piece
  isn't closed, and may leave `at` past the text's end: `pieces` takes the
  error as "to the end", as `key_text` does (1129). `r#` with no quote
  after its hashes is a word (`r#true`), never an unclosed raw string: use
  `at_raw_identifier`, and fall back to a word where neither fits.
- **`layout.rs`** keeps `compact`, `layout`, `closing` and its `Token`
  (which joins spaces between two atoms), built from `pieces`. Its seven
  scanning functions go.
- **`write.rs`**: `comments` keeps the comment pieces (a line comment
  without its last `\r`); `comma_after_comments` skips spaces and comments
  and looks for a comma. `block_comment` and `literal` go.
- **`ron_merge.rs`** (`crates/cli/src/template/`) finds its strings and
  comments with `pieces`, and 3879's function that listed them goes.

**Out (do not do):**
- The byte literals in `Parser::value`, and the merge's own faults (3879
  does them).
- The edit functions `set_field`, `append_to_list`, `set_entry` and
  `remove_entry` (3824 does them).
- Stripping an embedded file's comments (3444 does it): it is in
  `shuyi-embed`, a build-script crate with no dependencies, which can't
  use `shuyi-assets`.
- `key_text`'s loop: it follows brackets and raw names, and stays.
- The scanners of Rust text in `xtask` and `shuyi-cli`.

## Implementation steps

1. Before removing anything, write a throwaway property test in each of
   the two callers' modules: on any text of RON's pieces
   (`ron_text/tests.rs` has an alphabet at about line 397), the new code
   and the old give the same tokens and the same comments. Where they
   differ, decide by what `ron` reads. A character literal with a
   backslash that isn't first (`'a\'b'`) is no RON: either reading will do.
2. Write `pieces` and its tests in `ron_text`.
3. Move `write.rs`, then `layout.rs`. Delete the old functions and the
   throwaway tests.
4. Move `ron_merge.rs`, whose tests stay as they are.
5. If `cargo xtask api` asks for `Piece` in `tools/exhaustive.ron`, add it
   as `closed`, with why.

## Acceptance criteria

- [ ] `rg "block_comment|raw_string|'\\\\u\{200E\}'"` over
      `crates/assets/src` and `crates/ui/src`, tests aside, finds RON's
      rules in `ron_text.rs` alone.
- [ ] Every existing test of `bundle/layout`, `bundle`, `grid_map` and
      `ron_text` passes unchanged, the property
      `any_text_compacts_and_lays_out_the_same_twice` and
      `unclosed_tokens_run_to_the_end` among them.
- [ ] A bundle's text is byte for byte what it was (its golden text).
- [ ] The pieces of any text, joined, are the text (a property test).
- [ ] The merge's tests and its property (3879) pass unchanged.
- [ ] The PR removes more lines than it adds, tests aside; the notes give
      the number.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `pieces` on each kind of piece, closed and unclosed, on nested
  comments, on `r#true`, `r#"a"#` and `br##"a"#b"##`.
- Property: the pieces joined give the text back; the existing properties
  of the three modules.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
