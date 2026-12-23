---
id: "3879"
title: "The RON text tools read every form ron reads, and a merge never cuts a comment or changes a string"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/assets/src/ron_text.rs", "crates/assets/src/ron_text/edit.rs", "crates/cli/src/template/ron_merge.rs"]
---

# 3879 — The RON text tools read every form, and a merge keeps its text

## Context

Found by the audit of 2026-12-22, by reading `ron_text`, `ron_merge` and
the pinned `ron` 0.12.3 side by side. Nothing was run: step 1 confirms
each case first.

**`shuyi_assets::ron_text` refuses text that `ron` reads.** `Parser::value`
(`crates/assets/src/ron_text.rs:702`) knows `b"…"` and no other `b` form.

- `(key: b'a')`, a byte (`ron`'s `parse.rs:332`), and `br"…"` or
  `br#"…"#`, a raw byte string (`parse.rs:1186`), fall to `atom`, which
  stops at the quote: "expected `,` or `)`".
- `key_text` (line 1081) keeps the `b` of `br"…"`, then takes the `r` as
  part of a word, so the string is read with escapes it doesn't have.
- `parse` (line 979) wants `#!` with no space and ends the attribute at
  the first `]`. `ron` takes `# ! [` with spaces, and a string that holds
  a `]` in `#![type = "a]b"]` (`parse.rs:786-829`).

So `patch` refuses such a file as "not RON" though the game loads it, and
`sequence::parse` and `quest::parse` lose the lines of its problems, since
they skip a tree that doesn't parse (`sequence.rs:215`, `quest.rs:312`).

**`template::ron_merge` damages two forms.**

- `leading` (`crates/cli/src/template/ron_merge.rs:97`) cuts the text
  above an item into lines and drops the first and the last. A block
  comment that ends on the item's own line loses its `*/`, and the rest of
  the file becomes a comment.
- `reindent` (line 80) moves every later line of an item, those inside a
  string too: the value changes.

`merge` returns its text unread, and `compose::merged` (`compose.rs:439`)
writes it.

**How bad it is today:** rare. `ron::to_string` writes none of the literal
forms, no `.ron` file under `templates/` has a block comment, and no game
file is known to hold any of these. It is worth doing before the merge
reads games' own files, which 3491 plans.

**The last time:** 3818 (done) held this parser to `ron`, with a property
over what `ron` writes. These are forms `ron` reads and never writes. The
merge's property, `a_merge_never_panics_on_any_text`
(`ron_merge/tests.rs:222`), joins random tokens, which are almost never
two whole RON texts, so it tests the parser and not the merge.

## Nick input

None.

## Scope

**In:**
- `Parser::value`, `key_text`, and the test for a literal key in
  `edit.rs`' `new_key` (line 523) read `b'…'`, `br"…"` and `br#"…"#`. A
  plain name `b` or `br` stays a name: `(br: 1)`, `br(1)`, `[b]`.
- An attribute is read as tokens: `#`, `!`, `[`, then strings and spaces
  and comments, to its `]`.
- One public function in `ron_text` that lists a text's strings and
  comments with their byte ranges, from the same `Parser`. The merge uses
  it, and has no scanner of its own for them.
- `leading` keeps whole comments. A comment on the line of the item before
  belongs to that item and isn't copied.
- `reindent` leaves a line alone that starts inside a string or a block
  comment.
- `merge` parses its result and fails when it isn't RON.

**Out (do not do):**
- How many times `apply` parses its text (3824 does it).
- A three-way merge (3491 does it).
- The bundle's own RON reader in `shuyi-ui` (`storage/bundle/layout.rs`),
  which knows the `b` forms, and the map writer's: 3881 moves both, and
  the merge, onto one iterator that takes the place of the function above.
  Keep that function `#[doc(hidden)]`, so it can go.

**Either order with 3491:** if 3491 is done, its merge takes the new
function and these fixes, and the property below runs over it too; if not,
nothing to do (3491 builds on this splice).

## Implementation steps

1. Write each case above as a failing test. Drop from this ticket what
   doesn't fail, and say so in the notes.
2. The parser, `key_text` and `new_key`.
3. The attribute.
4. The function that lists strings and comments; then `leading`,
   `reindent` and the check of the result.
5. The two guards.

## Acceptance criteria

- [ ] Guard: a table of every literal form `ron` 0.12.3's parser accepts,
      each as a root, a field, a list's item and a map's key: when
      `ron::from_str::<ron::Value>` reads the text, `ron_text::parse`
      does, with the right span. The table says which `ron` version it was
      read from, so an upgrade looks at it again.
- [ ] `patch` edits a field of a file that holds `b'a'`, `br"x\"` and a
      `# ! [enable(implicit_some)]` line, and the other bytes stay.
- [ ] Merging `(\n    /* about\n       b */ b: 2,\n)` into `(\n    a:
      1,\n)` keeps the comment whole.
- [ ] Merging an item with a string over two lines into a file with
      another indent keeps the string's value.
- [ ] Guard: a property over pairs of generated RON trees that can merge
      (equal scalars, no `id` twice, comments of both kinds, strings with
      line breaks, varied indents): the result parses, `merge(a, a)` is
      `a`, merging `b` twice is merging it once, and every value of both
      sides is there, lists read as unions.
- [ ] `plans.golden` doesn't change.
- [ ] The completion notes have the `Guard:` line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the table; the names `b` and `br`; the attribute's forms; a
  comment before, beside and after an item.
- Property: the merge, with generators modelled on
  `crates/assets/src/ron_text/tests.rs`. The random-token test stays, for
  the parser's errors.

## Completion notes

*(Filled in by the session that completes the ticket.)*
