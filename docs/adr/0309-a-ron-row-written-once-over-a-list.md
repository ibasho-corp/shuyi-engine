# ADR-0309: A RON row written once over a list: `Over(<list>, <row>)`, written out on the text's tree before the typed read

- **Status:** Accepted
- **Date:** 2026-12-31
- **Related tickets:** 3853, 3893
- **Extends:** ADR-0007 (a second RON format, `ron-templated`, of a game's own kinds)
- **Governs:** `crates/assets/src/ron_template.rs`, `crates/assets/src/ron_template/`, `crates/assets/src/ron.rs`

## Context

A game with thousands of data rows writes many of them the same row in
several materials. `ron::Value` drops an enum variant's name, so a game
can't expand a template after a generic parse, and doing it on the raw
text loses the lines its errors are reported at.

## Decision

- A template is a list's item `Over(<list>, <row>)`: RON already, so
  editors, `ron_text` and other tools read the file unchanged.
- `ron_template::expand` writes the copies into a new text from
  `ron_text`'s tree, and keeps a map from each part of it to the source.
  The typed read then runs on that text, and every place it gives is
  mapped back.
- It is read only when asked for (`Ron::templated`,
  `parse_ron_templated`). `Ron` itself is unchanged.
- Placeholders are `{m}`, `{M}` and `{m.<field>}`, in strings only. There
  is no arithmetic, condition, nesting or inheritance: a field holds any
  per-entry value.
- The copies of a file are bounded (`MAX_EXPANDED`).

## Consequences

- A file with templates is in the engine's own RON dialect: `Over` is
  reserved as a list's item, and a plain `ron` reader sees the template,
  not the rows.
- A tool that counts a file's items to find a row must look through the
  expanded text, as a table's wrong references do.
- A game that reckons numbers per entry gives them as fields.

## Alternatives considered

- **Expand a `ron::Value`:** loses variant and struct names.
- **A field of the row (`over: [..]`):** the row's type would have to hold
  it, and a row that isn't a struct can't.
- **A `for` language of its own:** more than the job asks, and no longer
  RON.
