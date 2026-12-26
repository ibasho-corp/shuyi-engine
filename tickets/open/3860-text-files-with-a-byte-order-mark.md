---
id: "3860"
title: "A text asset saved with a UTF-8 byte order mark reads like any other, whatever its format"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3860 — A text asset saved with a byte order mark reads

## Context

Found by the audit of 2026-12-22, by reading. No hit is on record.
Step 1 reproduces it.

Some programs start a UTF-8 text file with the mark U+FEFF (the bytes
`EF BB BF`): Windows PowerShell 5.1's `Set-Content -Encoding utf8` and
`Out-File -Encoding utf8`, and some editors. No editor shows it.
PowerShell 7 and the agents' own write tools don't add it.

Two formats read such a file: `Csv` (the `csv` crate strips the mark,
`crates/assets/src/csv/tests.rs:141`) and `BmFont`, which strips it by
hand (`crates/assets/src/font/bmfont.rs:45`, `:60`, `:82`). Every other
text format gets its text from a bare `from_utf8`, which keeps the mark:

- `format::text` (`crates/assets/src/format.rs:467`), for every
  `TextFormat`;
- `text_of` (`crates/assets/src/bundle.rs:1007`), for `Bundle::file` and
  `LayerCopy::text`;
- `import_settings::sections` (`import_settings.rs:215`), for `.meta`;
- `sfx::read` (`sfx.rs:544`), for the sound hook.

What the author then sees:

- **RON**: `ron` 0.12.3 doesn't read U+FEFF as white space
  (`is_whitespace_char`, its `src/parse.rs:37`), so the file is a syntax
  error at 1:1, about a character nobody can see. JSON is the same.
- **`.dlg`**: `Parser::line` trims spaces only
  (`dialogue/parse.rs:271`), so a first line `@scene gate` doesn't start
  with `@`. It is refused as an unknown line, and each line after it is
  "outside a scene".
- **`ron_text`**: `is_name_start` (`ron_text.rs:895`) takes any character
  past ASCII, so the tree reads the mark as a struct's name where `ron`
  refuses the file.

`grep -rn "feff" crates/assets/src` finds no other handling. The two
formats above were fixed one at a time: this is the class.

## Nick input

None.

## Scope

**In:**
- One helper in `crates/assets/src/format.rs`:
  `pub(crate) fn without_mark(text: &str) -> &str` (one leading U+FEFF
  taken off), and its form for bytes.
- **The shared readers use it**: `format::text`; `text_of` (a borrowed
  slice, or the first 3 bytes drained from an owned one);
  `import_settings::sections`, before `base` is taken, so its places stay
  right; `sfx::read`.
- **The parsers a caller hands a text to directly** (an `include_str!`, a
  `read_to_string` in the CLI) use it too: `parse_ron`,
  `parse_ron_implicit_some`, `parse_ron_seed` (`ron.rs`),
  `grid_map::parse`, `grid_map::header_lines` and `parse_dlg_file_with`.
- **`ron_text` keeps it**: `parse` and `read_by_ron` skip one mark at
  offset 0, and `is_name_start` refuses U+FEFF. Spans stay byte offsets
  into the whole text, so an edit gives the mark back unchanged, as the
  module promises for everything outside the edited span.
- **`shuyi patch`** (`crates/cli/src/contract/patch.rs:468`, `:524`) reads
  such a file, and writes it back with its mark: also a `.map` or a
  `.dlg`, edited through its value.
- **`shuyi.ron`** (`crates/cli/src/project.rs:45`, `:241`) reads with a
  mark.
- `BmFont::decode` drops its own strip where `format::text` now does it.
  `sniff`, and the check for the XML form, keep theirs: they see raw
  bytes.
- `Bundle::bytes` stays exact, so fingerprints and packs don't move.
- One sentence in `docs/formats.md`, *The rules*, and out of the CSV
  rules.
- A `Behaviour:` line: `Bundle::file`, `LayerCopy::text` and
  `format::text` give a text without its mark.

**Out (do not do):**
- UTF-16 files: they stay `SH2002`, not text.
- A mark anywhere but at the start.
- The engine's own Markdown front matter (3546 does it).
- Files a player's machine writes for the game to read back (saves,
  settings, session records): the game writes them itself.

## Implementation steps

1. Write the guard test below and see it fail on every format but `csv`
   and `bmfont`.
2. Add the helper, use it in the four shared readers, and take the
   strip out of `BmFont::decode`.
3. Use it in the parsers of the Scope.
4. `ron_text`: skip the mark, refuse it in a name, and test an edit of a
   marked file, by `apply`, `set_field` and `append_to_list`.
5. `patch` and `shuyi.ron`, with their tests.
6. Write the sentence in `docs/formats.md`.

## Acceptance criteria

- [ ] **Guard:** a test walks the text formats of `fuzz::registry()` and
      checks that each one's fixture with a mark in front decodes to the
      same outcome as without it, errors and their places included. A
      format registered later is covered with no new line.
- [ ] A broken RON, `.map` and `.dlg` file with a mark reports the line
      and the column it reports without one.
- [ ] `parse_ron` of a text with a mark reads (unit test).
- [ ] `shuyi patch` on a marked `.ron`, `.map` and `.dlg` changes only the
      edited span: the file still starts with its mark, and the inverse
      gives the first bytes back.
- [ ] A game whose `shuyi.ron` starts with a mark answers `shuyi check`
      (contract test).
- [ ] The completion notes have the `Behaviour:` line and a `Guard:` line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-assets`' and `shuyi-cli`'s clippy and tests pass locally.

## Tests required

- Unit: the helper on no mark, one, two (one goes) and an empty text;
  `text_of` borrowed and owned; `ron_text::parse` of `<mark>(a: 1)` reads
  no struct name, and its spans are offsets into the whole text.
- Integration: the walk over the registry; `patch`; `shuyi.ron`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line.)*
