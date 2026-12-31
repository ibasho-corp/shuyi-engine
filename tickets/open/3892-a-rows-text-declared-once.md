---
id: "3892"
title: "A data row's translatable text is declared once, for the source text and for the lookup"
type: feature
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/assets/src/lang/source.rs"]
---

# 3892 — A data row's translatable text is declared once, for the source text and for the lookup

## Context

Found by an audit of the game's code on 2026-12-31, read at the game's `main`
`d3f0d2e92`, which builds on engine 0.1.0. Line counts leave out blank lines
and comments.

1. **The game ticket:** none yet. game#1234 tidies one of the four places
   below; the follow-up works in either order with it.
2. **The job in one sentence:** a game says once that an item has a name to
   translate, and the translation files, their check and the screen all
   know it.
3. **The friction numbers:** no friction review. In the game each such text
   is written in four places: a function that makes its key
   (`crates/content/src/lang/data.rs`, about lines 71 to 150), a loop that
   collects the source text (`from_tables`), a method that looks it up, and a
   method that a screen calls (`crates/ui/src/words.rs`, about lines 151 to
   350). The audit estimates 220 net lines gone (150 if game#1234 goes first),
   and about 14 lines less for each new text. A key that is spelled in two
   ways in two of the places shows the source language with no error.
4. **The generic shape:** a field of a row: the table's name, the field's
   name, how to get the row's id, and how to get the text. The engine has
   both ends, `SourceText::data` (a map the game fills) and `Lang::data_text`
   (a key the game makes), in `crates/assets/src/lang/source.rs`.
5. **An example from a game that isn't tactics:** a cooking game's recipes,
   each with a name and a hint.

## Nick input

None.

## Scope

**In:**
- **`RowText<T>`** (`crates/assets/src/lang/row_text.rs`), plain data that a
  `const` can hold:
  ```rust
  const NAME: RowText<Recipe> =
      RowText::new("recipes", "name", |r| &r.id, |r| &r.name);
  const HINT: RowText<Recipe> =
      RowText::optional("recipes", "hint", |r| &r.id, |r| r.hint.as_deref());

  source.add_rows(recipes.iter(), &[NAME, HINT]);
  let hint: Option<&str> = lang.row_text(&code, &HINT, recipe);
  ```
  - `RowText::key(&row)` is `<table>.<id>.<field>`, the form games write
    today, so no translation file changes.
  - `SourceText::add_rows` skips an optional text that isn't there, and returns
    the keys that were there already (`#[must_use]`): the game knows the file
    to put in its error, and this doesn't.
  - `Lang::row_text` and `Lang::row_text_in` find a text as `data_text` and
    `data_text_in` do, and build the key only when a pack may have it. They
    return an `Option`, `None` only for an optional text that the row lacks.
    One type for both lets a list hold both.
- **`Ctx::row_text(&NAME, &row)`** in `shuyi-ui`: the same in the player's
  language.
- The toy game gets a table of two rows with a name and a hint: no example or
  template translates a data row today.
- Additive only: no API break. The game's PR that moves the pin follows.

**Out (do not do):**
- A derive macro: the `const` says it in one line, with no new crate.
- A numbered list of texts in one row (a checklist): `data_text` stays for it.
- Names that a rule changes before they show (a player who named the hero):
  the game's.
- Tables loaded by `TableSet` finding their texts by themselves.

**Estimated size:** about 550 lines (code 180, tests 270, docs 100).

## Implementation steps

1. `RowText` with its key, and the two sides that use it.
2. `Ctx::row_text`.
3. A test that the keys of `add_rows` and of `row_text` agree for any row.
4. The toy's rows. The book's chapter on languages.

## Acceptance criteria

- [ ] One `const` is all a new text needs, beside its use on a screen.
- [ ] A translation made for a key written by hand still shows.
- [ ] An optional text that a row lacks is in no list, and its lookup gives `None`.
- [ ] With no language pack, a lookup builds no key.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the key; an optional text; a key added twice; a pack that is out of
  date for the row's text.
- Property: for any row, the key collected is the key looked up.
- Snapshot / integration: a toy game's row in two languages.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*
