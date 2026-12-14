---
id: "3818"
title: "`ron_text` and the bundle's RON layout read every RON `ron` writes, raw names and deep nesting included, under one property"
type: bug
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3818 — `ron_text` and the bundle's RON layout read every RON `ron` writes

## Context

Found by CodeRabbit's review of 3773 (PR #919), and widened to its class
by the retro of PRs #838–#941 (2026-12-14). Checked on `main` at
18d91cffd.

**Deep nesting.** `shuyi_assets::ron_text` (2244, 3417) has its own
comment-keeping parser, `ron_text::parse`. It recurses once per level of
nesting with no limit (`Parser::value` and the container parser in
`crates/assets/src/ron_text.rs`). A text nested 100,000 deep, such as
`[[[[…]]]]`, runs the thread out of stack and aborts the process. The
`ron` crate stops at 128 levels (`Options::recursion_limit`,
`Error::ExceededRecursionLimit`), so a game never loads such a file. But
every caller of `ron_text` parses the text before `ron` does:

- `ron_text::apply` (3417): `parse` comes before `read_by_ron`, and each
  edit's value goes through `one_value` too;
- `set_field`, `append_to_list`, `set_entry`, `remove_entry`;
- `shuyi compare` (`contract/clip.rs`, through `set_field`);
- `shuyi new`'s template merge (`template/ron_merge.rs`, through `parse`).

3773's `patch` guards its own calls: it reads the file, and each op's
value, with `ron` first, and refuses what `ron` doesn't read
(`crates/cli/src/contract/patch.rs:476-503`, `applied`). That guard
covers one caller only, and parses each text twice (`ron`, then
`ron_text`, then `apply`'s own `ron` check).

**The class, and the guard that doesn't cover it.** This is the parser's
fourth gap of one class, "a text `ron` reads that `ron_text` reads
otherwise": 3819 (raw identifiers, `r#steps`), 3821 (Unicode
identifiers, #941), 3823 (white space, open) and this one. 3821 left the
class's guard, the property
`every_text_ron_writes_is_read_with_its_names`
(`crates/assets/src/ron_text/tests.rs:765-781`). It doesn't draw the
class's members:

- its names come from `names()` (`tests.rs:652-655`),
  `[A-Za-z_éñ日Жß][A-Za-z0-9_éñ日Жß]{0,5}`: never a `-`, `.` or `+`, and
  never a digit first. Those are the names `ron` writes as raw
  identifiers (`r#foo-bar`, `r#a.b+c`, `r#1a`), 3819's own cases
  (`tests.rs:461-466`), held by a fixed test, not the property;
- its shapes nest at most 4 deep (`prop_recursive(4, …)`, `tests.rs:685`),
  never near `ron`'s 128.

So 3821's fix held, but its guard would not have caught 3819's bug, nor
this one.

**A second RON scanner sits outside the guard.**
`crates/ui/src/storage/bundle/layout.rs` (`compact`, `layout`) walks a
bundle's RON entries by hand. Its property,
`laying_out_is_undone_by_compacting_and_changes_nothing_twice`
(`crates/ui/src/storage/bundle/layout/tests.rs:85-120`), draws field names
`[a-z_]{1,6}` and atoms `[A-Za-z_][A-Za-z0-9_]{0,6}`, 4 levels deep: no
raw or Unicode name. A text it lays out wrong isn't lost (`bundle.rs:181`
keeps a value as written when `compact` doesn't give it back), but the
layout's promise is untested over the names `ron` writes.

## Nick input

None.

## Scope

**In:**
- **A depth limit** in `ron_text`'s parser equal to `ron`'s default
  (128), past which the parser answers a `ParseError` ("nested deeper
  than RON reads") at the line and column where it went too deep. The
  counter is in `Parser::value` itself, so both entry points that
  recurse have it: `parse`, and `one_value` (`ron_text.rs:940-949`), which
  reads each of `apply`'s edit values with `Parser::value` directly.
  Every public function that parses (`parse`, `apply`, `set_field`,
  `append_to_list`, `set_entry`, `remove_entry`) gets it, an edit's
  value included.
- **The class's property draws the class.** `names()` also draws names
  with `-`, `.` and `+` inside and a digit first, so `ron` writes some
  as `r#…`; the property `every_text_ron_writes_is_read_with_its_names`
  then reads them by name as it reads the others. A second property: a
  text nested `n` deep, `n` in `120..=136`, parses in `ron_text` exactly
  when `ron` reads it.
- **`patch` parses once.** `applied`'s own `ron` reads of the file and of
  each value (`patch.rs:476-479,494-503`) go: `apply` refuses what `ron`
  refuses. Its errors keep their codes (`SH3004`, `codes::FILE`, for the
  file; `SH0001`, `codes::WRONG_ARGUMENTS`, for a value) and their prefixes (`<file>: not RON: …`, `op N: its value
  is not RON: …`), mapped from `apply`'s `EditError::Parse` and
  `NotAValue`; the text after the prefix may change (a `Behaviour:` line).
- **The bundle's layout under the same names.** `layout/tests.rs`' value
  strategy draws its field names and atoms from the same alphabet as
  `names()`, raw identifiers (`r#foo-bar`) and Unicode names included,
  and nests to 8. Fix what it finds in `layout.rs`.

**Out (do not do):**
- Changing `ron`'s limit, or reading deeper files.
- White space: 3823's, which has its own property over `ron`'s white
  space set.
- `ron_text`'s edits going through `apply` (3824): the limit is in
  `Parser::value`, under every one of them, whichever lands first.

**Estimated size:** about 500 lines (code 150, tests 300, docs 50).

## Implementation steps

1. Add a depth counter to `ron_text`'s parser and the error.
2. Widen `names()` and add the depth property (`ron_text/tests.rs`).
   Run them; fix what fails in `ron_text.rs`.
3. Take `patch`'s own `ron` reads out of `applied`, mapping `apply`'s
   errors to the codes and prefixes above; run `patch`'s tests
   (`crates/cli/src/contract/patch/tests.rs`, whose `stage.map: not RON`
   and `its value is not RON` cases keep their prefixes).
4. Widen the layout's strategy (`layout/tests.rs`); fix what fails in
   `layout.rs`.
5. The module doc's rules, and `docs/formats.md`'s section on editing a
   RON file, say the limit.

## Acceptance criteria

- [ ] `ron_text::parse` of `[` × 100,000 then `]` × 100,000 answers an
      error and doesn't abort, and so do `apply`, `set_field`,
      `append_to_list`, `set_entry` and `remove_entry`; `apply` on a
      small text with one edit whose value is nested 100,000 deep
      answers `EditError::AtEdit` over `NotAValue` and doesn't abort.
- [ ] A text nested 128 deep, as `ron` reads it, still parses; the depth
      property passes.
- [ ] `names()` draws `-`, `.`, `+` and a digit first, and
      `every_text_ron_writes_is_read_with_its_names` passes with them.
- [ ] `patch.rs`' `applied` has no `ron::from_str` of its own, and
      `patch`'s tests pass with their codes and prefixes.
- [ ] The bundle layout's property draws raw and Unicode names, nests to
      8, and passes.
- [ ] The completion notes' `Guard:` line names the two properties and
      the layout's, and says 3821's guard drew none of the raw names.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each public function past the limit and at it.
- Property: the widened names; the depth property; the layout's widened
  strategy.

## Completion notes

*(Filled in by the session that completes the ticket. A `bug` adds a
`Guard:` line.)*
