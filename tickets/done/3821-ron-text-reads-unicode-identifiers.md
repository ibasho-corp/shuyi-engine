---
id: "3821"
title: "The RON text reader reads every identifier RON writes, Unicode ones (`café: 1`) included"
type: bug
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-13
---

# 3821 — The RON text reader reads every identifier RON writes, Unicode ones (`café: 1`) included

## Context

`shuyi_assets::ron_text::parse` (`crates/assets/src/ron_text.rs`) reads a
struct field's name with `Parser::field_name` (around line 692). That
function takes only an ASCII letter or `_` to start a name, and an ASCII
letter, digit or `_` after it. Rust allows Unicode identifiers
(`struct Menu { café: u8 }`), and `ron` 0.12 writes such a field plainly,
as `(café: 1)`, and reads it back. `ron_text` refuses that text at the
`é` (`expected `,` or `)``).

Found in the review of 2179 (#934): `shuyi_ecs::World::dump` writes a
component through `ron`, and `World::load` reads the dump's spans with
`ron_text::parse`. So a world with such a component dumps but doesn't
load. Checked on #934's branch: a component `Uni { café: u8 }` dumps as
`0: {"uni": (café: 1)}`, and `load` answers `Shape { at: "", message:
"expected `,` or `)` at 10:26" }`.

The same gap hits every other `ron_text` reader: `sequence::parse`
(2178), and the edits `set_field`, `append_to_list`, `apply` and `shuyi
patch`. 3819 fixes one member of this class, raw identifiers (`r#steps`).
This ticket fixes the class: whatever identifier `ron` writes,
`ron_text` reads.

## Nick input

None.

## Scope

**In:**
- **The scanner.** `Parser::field_name` (`crates/assets/src/ron_text.rs`,
  about line 692) is the one place `parse` reads a name as ASCII only.
  A struct's name before `(`, an enum variant and a word map key go
  through `atom()`, which scans to white space or a delimiter, so
  Unicode passes there already (a unit test holds each). `field_name`
  reads a name as `ron` 0.12 does (`parse.rs` at the locked version:
  `is_ident_first_char` is `_` or XID start, then XID continue), with one
  difference, decided here: `ron_text` finds spans and doesn't validate
  (the module's doc: `apply` checks with `ron` before and after each edit),
  so it takes `_`, an ASCII letter or any non-ASCII `char` to start a
  name, and those or an ASCII digit after. That is a superset of `ron`'s
  rule and needs no new dependency (no `unicode-ident` in
  `shuyi-assets`, so no line in `tools/layers.ron`). It reads a whole
  `char` and moves by its `len_utf8`, so a span never ends inside one.
  `.`, `+` and `-` stay out: `ron` asks `r#` for those (3819).
- **The writer's check.** `is_name` (`crates/assets/src/ron_text/edit.rs`,
  about line 496) decides whether an edit writes a new field or map key
  plainly. It takes a name when `ron` reads `(<name>: 0)` back as a
  struct of exactly that one field. A map type doesn't do (`ron` reads a
  map only from `{ }`, and answers `ExpectedMap` for `( )`): the check
  calls `deserialize_struct` on `ron`'s deserializer with a visitor whose
  `visit_map` takes exactly one key, as a string, equal to the name, and
  ignores its value. A plain name is then never one `ron` refuses, and
  any other stays refused as today.
- **The guard over the class:** a property test in
  `crates/assets/src/ron_text/tests.rs` (`proptest` is a dev-dependency
  already) that `ron_text::parse` reads every text
  `shuyi_assets::ron::to_string_pretty(value, pretty_config())` writes.
  Values are a test-only enum with a hand-written `Serialize`
  (`ron::Value` drops struct and variant names): numbers, strings,
  chars, bytes, options, units, lists, tuples, maps, structs and enum
  variants of each shape, nested. Field and variant names start from
  `[A-Za-z_]` or a fixed set (`é`, `ñ`, `日`, `Ж`, `ß`), and go on with
  those and digits; each is made `&'static str` with `Box::leak` in the
  test. A generated text `ron` doesn't read back (`ron::from_str` into
  `IgnoredAny`) is skipped, so only valid RON is checked. Each struct's
  fields are then found by name in the tree (`Node::field`), so a parse
  that skipped a name fails.
- **Other gaps the test finds:** fixed here when small (a scanner's
  rule); otherwise written as a ticket (`write-ticket`), and the test
  leaves that shape out with the ticket named beside it.
- **In `shuyi-ecs`** (`crates/ecs/src/tests/dump.rs`): a component
  `Uni { café: u8 }`, registered as `"uni"` beside the file's other
  test types, dumps and loads into a fresh world to an equal dump.
  `World::load` itself doesn't change.

**Out (do not do):**
- Raw identifiers (`r#name`) and the names that need them: 3819 does
  those, and its PR may add them to this ticket's property test if it
  lands after. Both edit `field_name`: whichever lands second merges
  `main` and keeps both. 3819 (#925) shapes `field_name` as a raw
  identifier's branch, then the plain name's, then none: the Unicode
  change goes in the plain branch only. 3819's undo of a removed field
  adds it back only when `is_name` takes it, so `is_name("foo-bar")`
  stays false (a unit test).
- Any change to what `ron` writes, or to `shuyi_ecs`'s dump layout.

## Implementation steps

1. Read `ron`'s identifier rule (`parse.rs` at the version in
   `Cargo.lock`), `ron_text`'s `field_name`, `atom` and the `Parser`'s
   byte helpers, and `edit.rs`'s `is_name`.
2. Change `field_name` to the rule above, reading `char`s; change
   `is_name` to `ron`'s read-back check.
3. Write the unit tests (a field, a struct name, a variant, a word map
   key, each ASCII and Unicode; `is_name` of `café` and of `a.b`) and
   the property test.
4. Add the `shuyi-ecs` round trip.

## Acceptance criteria

- [x] `ron_text::parse("(café: 1)")` reads one field named `café`, and a
      struct name, an enum variant and a word map key with Unicode
      letters are read too.
- [x] `set_field` adds a field `café` plainly, and `is_name` still
      refuses `a.b` and `foo-bar`.
- [x] A property test checks that `ron_text::parse` reads every text
      `ron` writes and reads back, over generated values whose names are
      ASCII and Unicode, finding each struct field by name. This is the
      class's guard (the completion notes' `Guard:` line names it).
- [x] A `shuyi-ecs` world with a component whose field is named `café`
      dumps and loads back to an equal dump.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each place a name stands (field, struct name, variant, word map
  key), ASCII and Unicode; `is_name`.
- Property: `ron_text::parse` reads whatever `ron` writes (Scope).
- Integration: the `shuyi-ecs` dump and load of a Unicode field.

## Completion notes

- `Parser::field_name` reads whole `char`s: a name starts with `_`, an
  ASCII letter or any `char` past ASCII, and goes on with those or an
  ASCII digit (`is_name_start`, a superset of `ron`'s XID rule, with no
  new dependency). The raw identifier's branch is 3819's, unchanged.
- `edit.rs`'s `is_name` asks `ron` itself: it takes a name when `ron`
  reads `(<name>: 0)` as a struct of exactly that one field, so
  `café` is written plainly and `a.b`, `foo-bar`, `1a` stay refused.
- The property test `every_text_ron_writes_is_read_with_its_names`
  serializes generated values of every serde shape (ASCII and Unicode
  names, with and without struct names) through
  `shuyi_assets::ron::to_string_pretty`, and checks that `parse` reads
  each text `ron` reads back, each struct's fields found by name, each
  list's items counted, each map key read again. With the old ASCII-only
  scanner it fails at once on a Unicode field. It found no other gap.
- `shuyi-ecs`: a component `Uni { café: u8 }` dumps and loads back to an
  equal dump and hash.
- No deviation from the steps.

Guard: the property test `ron_text::tests::every_text_ron_writes_is_read_with_its_names` reads every text `ron` writes, over every serde shape and Unicode names
Follow-ups: none
Behaviour: shuyi-assets: `ron_text::parse` and its edits read a struct field named with non-ASCII letters (`(café: 1)`), which they refused before; `apply`'s `add` writes such a field or word map key plainly
Book: none, the book's `ron_text` section names no rule for names, and what `ron` writes now simply reads
Skills: none, no schema, template, format or problem code changed
Game: nothing to adopt, the game's `ron_text` reader (`crates/content/src/battle/tune.rs`, found with `gh search code --repo ibasho-corp/visions-of-shuyi ron_text`) reads ASCII tuning files, which read as before
