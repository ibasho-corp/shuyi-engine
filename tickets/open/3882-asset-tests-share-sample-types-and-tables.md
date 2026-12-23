---
id: "3882"
title: "shuyi-assets' tests say each thing once: one set of sample types, one line a format, and tables for the keymap's errors"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3882 — shuyi-assets' tests say each thing once: one set of sample types, one line a format, and tables for the keymap's errors

## Context

The audit of 2026-12-22 read `crates/assets`' largest test files. Four
things are written again and again:

- **The sample types, twice.** A game's shots, steps, data table, its CSV
  row, the terrains, and the map, tile and picture rules are in
  `crates/assets/src/fuzz.rs:54-117` and again in
  `format/builtin_tests.rs:150-331` (`Shot`, `Act`, `Table`, `TableRow`,
  `terrain`, `MAP_FORMAT`, `TILE_LOOKS`, `TILE_RULES`, `PICTURE_RULES`),
  with the same variants, fields and numbers. Someone adding a format of a
  game's type writes its sample in both.
- **A loop a format.** `builtin_tests.rs:1722-1961`, the property tests
  that no bytes make a format panic, run 16 three-line loops of the form
  `for bytes in random_text.iter().copied().chain([x.as_bytes()]) {
  decodes(&F, "path", bytes); }`.
- **The keymap's error tests.** About a dozen tests of
  `keymap/tests.rs` have one shape: a source with one bad entry, one
  error, its message, and sometimes its line or code.
- **The `.dlg` writer's edit tests.** About 14 tests of
  `dialogue/tests/write.rs` repeat `scene_of`, an edit, `write`,
  `assert_eq!` and `reads_as`.

There is also a weak pattern. 27 lines of `keymap/tests.rs` load a file
with `KeymapDef::from_source(..).unwrap_or_default()`. When the file is
refused, the test goes on with an empty keymap and fails later with a
message that says nothing of the refusal. Where the test expects the
default (`:1118`, `:1157`, `:1282`) it passes. The comment at `:1152` says
the crank's notch is 30° by default. It is 45 (`keymap.rs:689`), and the
assertion under it compares the default with itself, so nothing noticed.
No bug is hidden there today: `:356` checks that the same source has no
errors.

The property tests are required (ADR-0172) and stay, with the same
fixtures, the same fixed seed and the same formats.

## Nick input

None.

## Scope

**In:**
- `fuzz.rs`'s sample types and rules become `pub(crate)`, with the derives
  both sides need (`Act` gains `Clone`). `builtin_tests.rs` re-exports them
  with `pub(crate) use crate::fuzz::{…}` and drops its own, so
  `golden_tests.rs`, `pack/tests.rs` and `tileset/def/tests.rs` keep their
  imports. The crate's tests always build with `fuzz` and `csv` (the
  self dev-dependency in `Cargo.toml`).
- `fn decodes_each<F: Format>(format: &F, path: &str, inputs: &[&[u8]])`
  in `builtin_tests.rs`; each such loop becomes one call.
- `keymap/tests.rs`: `fn load(src: &str) -> KeymapDef`, which panics with
  the file's errors, in place of all 27 `unwrap_or_default()` loads. The
  default notch is asserted as 45, and the comment says so.
- `keymap/tests.rs`: a `CASES` table (name, source, message, line, code)
  for the tests that check exactly one error and nothing more, run by one
  test that lists every mismatch by name.
- `write.rs`: `fn edits(source, |steps| …, expected)` for the shared
  steps, used by the tests that do no more than that.

**Out (do not do):**
- Running the property tests through the fuzz registry. It holds the
  default formats, while the tests also use `PaletteRon::requiring`,
  `FontAtlasRon::requiring`, `ProportionalFontRon::requiring`,
  `BmFont::requiring` and `Dlg::<Cue>`, which would lose their checks.
- Fewer cases, or damaging more fixtures a case: a damaged fixture is the
  dear input, and nothing here is timed.
- The keymap test helpers that leave required actions as `[]`: 2427
  rewrites them.
- Moving the fixtures' texts into files (2236).
- Any change to a format, a message or a problem code.

About 260 test lines fewer, an estimate: 50 for the sample types, 35 for
the loops, 120 in `keymap/tests.rs`, 55 in `write.rs`.

## Implementation steps

1. The sample types. The golden table (`format/golden_tests.rs`) and the
   pack's snapshot read them, so run both first: neither may change.
2. `decodes_each`, then the loops. A test that also calls `resolve` or a
   font's `problems` keeps its own loop.
3. `load` in place of the 27 loads. A test that now fails was running on
   an empty keymap: fix its source, and name it in the notes.
4. The keymap table. Move a test only when it checks one error by its
   whole message or its start, with an optional line and code. A line the
   test computes (`pad_line`, `first_picker_line`, the second layout's) is
   a `fn() -> Option<u32>` in the row. Tests with two errors, a passing
   half, or a loop of their own stay.
5. `edits` in `write.rs`. Tests that also check the scene before the edit
   (`a_changed_continued_line_…`) or write a second scene stay as they are.
6. In the PR body, map each old test name to its row, as 4027 asks of
   xtask's tables. Every expected message is kept word for word.

## Acceptance criteria

- [ ] `rg -n "enum (Shot|Act)\b|struct (Table|TableRow)\b|fn terrain\(" crates/assets/src/format crates/assets/src/fuzz.rs`
      finds one of each, in `fuzz.rs`.
- [ ] `rg -n "from_source\(.*\)\.unwrap_or_default\(\)" crates/assets/src/keymap/tests.rs`
      finds nothing.
- [ ] The golden table and the pack's snapshot are unchanged.
- [ ] Every format the property tests decode today is still decoded, at
      the same path, from the same inputs (the PR body lists them).
- [ ] Guard: `CASES.len()` is asserted against a literal, so a row can't
      go missing, and a keymap file refused by mistake fails its test with
      the file's errors.
- [ ] The notes have the lines removed and added.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-assets`' clippy and tests pass locally.

## Tests required

- The tables and the converted tests themselves.
- Unit: the default crank notch is 45, asserted as a literal.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
