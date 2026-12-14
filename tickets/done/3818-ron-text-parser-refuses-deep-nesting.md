---
id: "3818"
title: "`ron_text` and the bundle's RON layout read every RON `ron` writes, raw names and deep nesting included, under one property"
type: bug
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-14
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
  (128 guards, counted as `ron` counts them: one for a container, one
  more for each item, key or field in it, one for `Some`, none for `()`;
  so 64 lists inside each other, and 128 `Some`s), past which the parser
  answers a `ParseError` ("nested deeper than RON reads") at the line
  and column where it went too deep. The counter is in the recursion of
  `Parser::value` (its container reader, which only `value` calls), so
  both entry points that recurse have it: `parse`, and `one_value` (`ron_text.rs:940-949`), which
  reads each of `apply`'s edit values with `Parser::value` directly.
  Every public function that parses (`parse`, `apply`, `set_field`,
  `append_to_list`, `set_entry`, `remove_entry`) gets it, an edit's
  value included.
- **The class's property draws the class.** `names()` also draws names
  with `-`, `.` and `+` inside and a digit first, so `ron` writes some
  as `r#…`; the property `every_text_ron_writes_is_read_with_its_names`
  then reads them by name as it reads the others. A second property: a
  text nested `n` deep, `n` in `120..=136` (mostly `Some`, the one level
  that spends a single guard, with every other kind of bracket mixed
  in), parses in `ron_text` exactly when `ron` reads it; a third does the
  same at 50 to 80 levels of any bracket, around where lists stop.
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

- [x] `ron_text::parse` of `[` × 100,000 then `]` × 100,000 answers an
      error and doesn't abort, and so do `apply`, `set_field`,
      `append_to_list`, `set_entry` and `remove_entry`; `apply` on a
      small text with one edit whose value is nested 100,000 deep
      answers `EditError::AtEdit` over `NotAValue` and doesn't abort.
- [x] A text nested 128 deep, as `ron` reads it (128 `Some`s, 64 lists),
      still parses; the depth
      property passes.
- [x] `names()` draws `-`, `.`, `+` and a digit first, and
      `every_text_ron_writes_is_read_with_its_names` passes with them.
- [x] `patch.rs`' `applied` has no `ron::from_str` of its own, and
      `patch`'s tests pass with their codes and prefixes.
- [x] The bundle layout's property draws raw and Unicode names, nests to
      8, and passes.
- [x] The completion notes' `Guard:` line names the two properties and
      the layout's, and says 3821's guard drew none of the raw names.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each public function past the limit and at it.
- Property: the widened names; the depth property; the layout's widened
  strategy.

## Completion notes

- **The limit is `ron`'s, counted as `ron` counts it.** `ron`'s
  `recursion_limit` (128) is a count of guards, not of brackets: a
  container takes one, and each item, key or field name in it one more;
  `Some(v)` takes one; `()` none (measured on the pinned 0.12.3: 64
  lists inside each other read, 65 don't; 128 `Some`s read). The
  parser's container reader (`Parser::container`, which only
  `Parser::value` calls) keeps that count and answers `nested deeper
  than RON reads` at the bracket or item where it passes 128. So no text
  recurses more than 128 levels in it, an edit's value (`one_value`)
  included.
- **Deviation:** the ticket assumed 128 levels of any bracket. The
  scope and the criterion now say what `ron` reads (128 guards: 64
  lists, 128 `Some`s), and the depth property draws chains of 120 to
  136 levels, mostly `Some` with every other kind of bracket mixed in,
  around the one boundary that range holds; a second property draws 50
  to 80 levels of any bracket, around where lists stop. Both compare
  with `ron::from_str::<ron::Value>` directly. With `unwrap_variant_newtypes`,
  `ron` spends more guards on `Some(1, 2)` than the count: the parser is
  then the more lenient, never the stricter, and `apply` still refuses
  what `ron` refuses.
- **`names()`** draws, beside the plain and Unicode names, names of
  `[A-Za-z0-9_][A-Za-z0-9_.+-]{0,5}`, which `ron` writes as `r#…`; the
  class's property passes with them, with no change to the parser
  (3819's fix holds).
- **`patch` parses once.** `applied` has no `ron::from_str`: `apply`
  refuses what `ron` refuses. `EditError::Parse` of the file maps to
  `SH3004` `<file>: not RON: …`, `AtEdit` over `NotAValue` to `SH0001`
  `op N: its value is not RON: …`. A text that isn't RON is still
  refused as the file's before a file no kind reads and not named
  `.ron` is refused as no data file (`apply` writes nothing).
- **The bundle's layout** draws its atoms, struct names and field names
  from the same alphabet (plain, Unicode, `r#foo-bar`), nested to 8; it
  passes with no change to `layout.rs`, whose words already run to the
  next space, bracket, `,`, `:` or quote.
- Docs: the module doc and `docs/formats.md`'s *Editing a RON file
  keeping its comments* say the limit; the book's *A tool that edits a
  file* says a file nested deeper than the game loads is an error, never
  a crash.
- Searched the game: `gh search code --repo ibasho-corp/visions-of-shuyi
  ron_text` finds `content/battle/tune.rs` and the bots' write-backs,
  which call `parse`, `set_field`, `append_to_list` and `apply` on
  tuning files nested a few levels: they see the new error only on a
  file the game couldn't load.

Guard: `a_text_nested_near_rons_limit_parses_exactly_when_ron_reads_it` and `a_text_of_any_brackets_parses_exactly_when_ron_reads_it` (shuyi-assets) hold the parser's depth to `ron`'s over every kind of bracket; `every_text_ron_writes_is_read_with_its_names` now draws raw names (`r#foo-bar`, `r#1a`), which 3821's guard drew none of; `laying_out_is_undone_by_compacting_and_changes_nothing_twice` (shuyi-ui) draws raw and Unicode names nested to 8.
Behaviour: shuyi-assets: `ron_text`'s `parse`, `apply`, `set_field`, `append_to_list`, `set_entry` and `remove_entry` answer `nested deeper than RON reads` (an `EditError::Parse`, or `NotAValue` for an edit's value) for a text nested past `ron`'s limit, where they ran out of stack and aborted the process.
Behaviour: shuyi-cli: `patch`'s `not RON` and `its value is not RON` errors say what follows their prefix in `ron_text`'s words (`… at 1:66`), not `ron`'s; an op with a bad pointer on a file that isn't RON is refused as that op (`SH0001`) before the file is read.
No break.
Skills: none, the skill pack names no `ron_text` edit; the limit is `ron`'s, which a game's files already keep to load.
Book: updated, `site/content/learn/book/assets-and-formats.md` (*A tool that edits a file*).
Coordinated: 3783 (#961 splits `patch`'s `applied` into `applied` and `applied_to` and lands first; this PR then merges `main` and drops the `ron` reads in that shape, a `Parse` refused as SH3004 before the data-file check)
Follow-ups: none
