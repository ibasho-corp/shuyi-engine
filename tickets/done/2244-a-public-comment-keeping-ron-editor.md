---
id: "2244"
title: "A public comment-keeping RON editor: shuyi new's span parser moved into shuyi-assets, with append-to-a-list and set-a-field edits"
type: feature
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-11-28
---

# 2244 — A public comment-keeping RON editor

## Context

A request from the game.

1. **The game ticket:** game#1220, tuning files edited with the engine's
   RON editor
   (`github.com/Zafnok/visions-of-shuyi/blob/main/tickets/open/1220-tuning-files-edited-with-the-engines-ron-editor.md`).
   It is not a blocker of this one.
2. **The job in one sentence:** a tool changes one value in a
   hand-written RON file, or adds an item to one of its lists, and every
   other byte (comments, layout, blank lines) stays as the author wrote it.
3. **The friction numbers:** game row 0509 (2026-10-25): estimate 290,
   measured 652, 2.2×, accepted, because about 230 of the lines were a
   private RON scanner writing a changed list back into a battle file,
   with the rule "a second game file written back this way would make it
   an engine (assets) piece". Game 0510 (#520) then wrote two more kinds
   of file back with it (a world map's `nodes` and `roads`, a pool file's
   `pool`). The game/engine boundary audit of 2026-11-03 found the rule
   met and the game's scanner (about 140 production lines) doing what
   this engine's own `crates/cli/src/template/ron_merge.rs` (2501) does,
   privately to `shuyi new`.
4. **The generic shape:** `shuyi_assets::ron_text`, `no_std` with
   `alloc`: the span tree of a RON text (where each value, container,
   field name and item starts and ends; never rewritten), and two edits
   on it, keyed by a path of field names from the root.
5. **Examples from games that aren't tactics:** a platformer's level
   tool appending a new level to `levels.ron`'s `levels` list, and a
   farming game's price tuner setting `price` in one crop's entry, both
   keeping the designer's comments. In this engine, `shuyi new`'s
   composer and 2517's `shuyi upgrade` read the same tree.

## Nick input

None.

## Scope

**In:**
- Move `ron_merge.rs`'s `Delim`, `Node`, `Container`, `Item`, `Parser`,
  `parse` and `indent_at` into `crates/assets/src/ron_text.rs`
  (`pub mod ron_text` in `lib.rs`). Public read-only access by methods:
  `Node::span()`, `Node::field(name) -> Option<&Node>` (in a struct),
  `Node::at(path: &[&str]) -> Option<&Node>`, `Node::items() -> &[Item]`
  (a container's), `Item::span()`, `Item::key()`. `ParseError` carries
  the byte offset and a message. The types are `#[non_exhaustive]`
  (ADR-0039), built only by `parse`.
- `ron_merge.rs` keeps `merge`, `Merge`, `normalized`, `shown`,
  `reindent` and `leading`, and calls `ron_text`; its tests in
  `template/ron_merge/tests.rs` pass unchanged.
- `ron_text::append_to_list(text, path, item) -> Result<String,
  EditError>`: `item` added as the last item of the list at `path`, on
  its own line at the indentation of the list's last item (of the
  list's line plus four spaces when it is empty), with the comma the
  list needs before it and a trailing comma after it.
- `ron_text::set_field(text, path, name, value) -> Result<String,
  EditError>`: in the struct at `path` (`&[]` for the root), field
  `name`'s value span replaced by `value`, or, when it has none,
  `name: value` added after its last field on that field's line
  (`(a: 1, name: value)`; a trailing comma stays after the new field).
- `EditError`: the text doesn't parse, or `path` names no list / no
  struct (`#[non_exhaustive]` enum, with `Display`).
- The module doc says what is kept: outside the edited span, the output
  equals the input byte for byte.
- **Either order with 2517:** if 2517 is done, the parser is already a
  public module of `shuyi-assets` beside `format::changes`: add the
  accessors and the two edits to it, rename nothing it relies on, and
  don't move it again; if not, move it here, and 2517's `find` walks this
  module's tree.
- No API break: `ron_merge` is private. The game's PR that moves the pin
  follows this one (game#1220).

**Out (do not do):**
- Editing a map entry by key: 2273 adds `ron_text::set_entry` and
  `remove_entry` for `.map` write-back. Removing an item or a field,
  JSON Pointer paths (`/units/3/hp`) and undo: 3417 adds one `Edit` list
  over this module. Both are blocked by this ticket, so the paths of
  field names and the two edits here stay as they are for them to build
  on.
- Writing RON through `Encode`/`PrettyConfig` (2218), and 2517's
  `Format::changes`, `find`, `apply` and `shuyi upgrade`.
- The game's use of it (game#1220).

## Implementation steps

1. Read `crates/cli/src/template/ron_merge.rs` and its tests, 2501 in
   `tickets/done/`, and 2517's *One RON span parser* bullet.
2. Move the parser (step one of Scope), keep `ron_merge`'s tests green,
   and check `cargo build -p shuyi-assets --no-default-features`.
3. Add the accessors, `append_to_list`, `set_field` and `EditError`,
   with unit and property tests in `crates/assets/src/ron_text/tests.rs`.
4. Docs: a short section in `docs/formats.md` (*Editing a RON file
   keeping its comments*) and the module's doc example.
5. Expected size: about 400 lines moved, about 120 new production lines
   (accessors, two edits, error), about 150 lines of tests.

## Acceptance criteria

- [x] `ron_merge`'s tests pass unchanged; `shuyi-cli` has no RON parser
      of its own (`grep -n "struct Parser" crates/cli/src/template`
      finds nothing).
- [x] `append_to_list` on a list with comments between and after its
      items, on an empty list and on a one-line list gives the expected
      text (unit tests); a path naming no list is an `EditError`.
- [x] `set_field` replaces a value whatever its spacing, never matches a
      name inside a string or a comment, and adds a missing field.
- [x] Property: outside the edited span the output equals the input; the
      output parses; neither edit panics on random text.
- [x] `shuyi-assets` builds with `--no-default-features` (no `std`).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the accessors and both edits, as above; `ron_merge` unchanged.
- Property: span preservation, the output parses, no panic.

## Completion notes

- Moved `ron_merge.rs`'s parser (`Delim`, `Node`, `Container`, `Item`,
  `Parser`, `parse`, `indent_at`) into `crates/assets/src/ron_text.rs`,
  public and `no_std` with `alloc`. 2517 isn't done, so the move is
  here, and 2517's clause now builds `find` on this module. `ron_merge`
  keeps `merge`, `Merge`, `normalized`, `shown`, `reindent` and
  `leading`, reads the tree through accessors, and its 12 tests pass
  unchanged (their error texts too: `ParseError` shows as
  `message at line:column`).
- Accessors: `Node::span`, `field`, `at`, `items`, `delim`, `container`;
  `Container::delim`, `name`, `open`, `close`, `items`,
  `trailing_comma` (what `ron_merge` needs); `Item::span`, `key`,
  `lead`, `value`; `ParseError::offset`, `message`, `line_column`. Every
  type is `#[non_exhaustive]` and built only by `parse`.
- `append_to_list`, `set_field` and `EditError` (`Display` and
  `core::error::Error`), with 14 unit tests (the parser's own among them, since CI's mutants run only this crate's tests), 3 property tests and the
  module's doc example.
- Deviations:
  - A one-line list or struct gains its piece on that line
    (`[1, 2]` gives `[1, 2, 3]`, `()` gives `(b: 2)`); only one across
    lines gets a line of its own. The ticket's "on its own line" read as
    every list would turn `[]` into three lines; its acceptance names
    the one-line list as its own case.
  - `set_field` adds a missing field to a struct across lines on a line
    of its own, as `append_to_list` adds an item, not on the last
    field's line: `a: 1, b: 2,` on one line of a hand-laid file is what
    a designer would undo. In a one-line struct it is the ticket's
    `(a: 1, name: value)`. 2273's `set_entry` clause now says the same.
  - `EditError::NotAValue`: the item or value is parsed first, and must
    be one value with nothing after it (`1 // c` would swallow a
    one-line list's closing bracket). Without it the property "the
    output parses" can't hold. 3417's list of variants to add now says
    it exists.
  - New lines end as the text's first line does (`
` or `
`), so a
    Windows file stays CRLF; 3417 planned this for its edits.
- Handoffs written: 2517 (the parser is here; build `find` on it), 2273
  (the field-adding rule), 3417 (`NotAValue` and line endings exist).
- No game change is needed for this PR: the game's own scanner keeps
  working until game#1220 replaces it. `gh search code --repo
  Zafnok/visions-of-shuyi 'ron_text'` finds only game#1220's plan
  (`parse(..)?.at(&["enemies"])`, `set_field(&text, &[], key, value)`,
  `append_to_list(source, &["nodes"], &node)`), which these signatures
  meet, and an unrelated `lettering::ron_text`.

Follow-ups: none

Game: game#1220

No break: every item is new (`shuyi_assets::ron_text`), and `ron_merge`
is private to `shuyi-cli`.

Book: the chapter *Assets and formats* gains *A tool that edits a file*.

Templates: none, the template format and the composer's behaviour are
unchanged: only `ron_merge`'s parser moved, and its tests pass as they were.

Skills: none, no format or registry changed; the shipped skills don't
teach writing a data file back, and game#1220 is the first user.

Size: 1,638 counted lines, about 940 of them the parser moved, counted
once as removed from `ron_merge.rs` and once as added to `ron_text.rs`;
the new code is about 350 lines and the tests 283, so neither half
alone is past 1,000.

Nick input: none.
