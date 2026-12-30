---
id: "3856"
title: "A game's table is checked as it is read: each problem at its line, on load, import and reload"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2247"]
nick_input: none
completed:
---

# 3856 — A game's table is checked as it is read

## Context

A game keeps its own data in a table: a RON, JSON or CSV file read into
the game's type. The engine's `Ron<T>` (`crates/assets/src/ron.rs:17`),
`Json<T>` (`json.rs:42`) and `Csv<T, R>` (`csv.rs:63`) do that in one
line. But they only parse. `Ron<T>::read` (`ron.rs:69`) is a call to
`parse_ron`, so a rule of the game's own ("growth is at most 100 percent")
has no place to go.

The audit of 2026-12-21 looked at what follows from that:

- The book's garden plan checks `grow_percent` in a function of its own,
  after the load (`read_plan`, `site/snippets/src/assets.rs`, about
  line 56). Its error names no line.
- The same snippet reloads the plan with `Hot::load`, which never calls
  that function. A maker who saves 250 while the game runs gets it in the
  game.
- `shuyi check` and `shuyi import` read the file through its format too,
  so they say the file is fine.
- The one shorter way, `load_ron` (`ron.rs:76`), is in no book page,
  skill, example or template.
- Visions of Shuyi wrote readers of its own, over its own format types,
  to get checked tables with lines.

## Nick input

None.

## Scope

**In:**
- **`Ron::<T>::checked(check)`,** and the same for `Json` and `Csv`. The
  check gets the value and the file's text, and returns every problem it
  finds as `ContentError`s. It runs wherever the format reads: load,
  import, `shuyi check` and hot reload. A file with a problem doesn't
  load, and a reload keeps the old value, as a parse error does today.
- **Lines from 2247.** A problem is placed with 2247's `ContentError::near`,
  or `error::Entries` for an entry of a list keyed by `id:`. A problem that can't be placed still names
  the file.
- **A format from a function:** a public type built from
  `fn(file, source) -> Result<T, Vec<ContentError>>`, for a table with a
  reader of its own. With it, a game's reader is registered like any
  format without an `impl` by hand.
- **The book:** the garden plan uses `checked`. The chapter shows the
  error with its line, the reload that refuses 250, and `load_ron` for a
  file read once.
- The skill that teaches a game's data says the same in a few lines.

**Out (do not do):**
- Moving the game's readers. That is the game's work after its next pin.
- Checks across two files (a table that names another's entry). `shuyi
  check`'s own passes do that.
- A rule language in the data file.
- Trait bounds on formats (3832).

**Estimated size:** about 450 lines (code 160, tests 190, docs 100).

## Implementation steps

1. Read `ron.rs`, `json.rs` and `csv.rs`, and what 2247 shipped.
2. Add `checked` to `Ron` with the reload test, then to the other two.
   Keep `Ron::<T>::new` and what it accepts as they are.
3. Add the format from a function, and make `checked` use it if that is
   shorter.
4. Change the snippet and the chapter around it.

## Acceptance criteria

- [ ] A garden plan with two bad values gives two errors, each with its
      file and its line, from `load`, `shuyi import` and `shuyi check`.
- [ ] A running game that reloads the plan with 250 keeps the old plan and
      logs the error with its line (`Harness::change_file`). Saving 50
      after it loads.
- [ ] The same check over `Json` and over `Csv` gives the row's line.
- [ ] A table read by a plain function is registered, listed by `shuyi
      import`, and hot reloads.
- [ ] A value `print` writes back passes its own check.
- [ ] The book's snippet has no check after the load.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `checked` for each of the three (no problem, one, several, one
  with no place in the text), and the format from a function.
- Integration: load, import and reload of the garden plan through the
  headless harness.

## Completion notes

*(Filled in by the session that completes the ticket.)*
