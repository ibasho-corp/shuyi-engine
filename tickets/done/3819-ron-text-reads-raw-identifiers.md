---
id: "3819"
title: "The RON text reader reads a raw identifier (`r#steps`) as a field's name, not as a raw string"
type: bug
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-13
---

# 3819 — The RON text reader reads a raw identifier (`r#steps`) as a field's name, not as a raw string

## Context

`shuyi_assets::ron_text::parse` (`crates/assets/src/ron_text.rs`) reads an
`r` followed by `#` as the start of a raw string (`raw_string`, around line
583), and fails when no `"` follows. RON also has raw identifiers:
`(r#steps: [...])` is the field `steps`, and `ron` 0.12 hands serde
`steps`. So a file that `ron` reads, `ron_text` refuses:

- `sequence::parse` (2178) then keeps no step lines, and `check` reports
  that file's problems with no line, where the same file written `steps`
  gets them.
- `ron_text`'s edits (`set_field`, `append_to_list`, `apply`, `shuyi
  patch`) refuse the file.

CodeRabbit raised it on #922 (2178).

## Nick input

None.

## Scope

**In:**
- `ron_text`'s scanner reads `r#name` (an identifier after `r#`) as an
  identifier: a field's name (its text without `r#`, so `Node::field("steps")`
  finds `r#steps`), a struct's or a variant's name, a map key, or a bare
  value; and `r#"…"#` / `r"…"` as raw strings, as now.
- Tests: a struct field, a nested field and a named container written raw
  give the same tree as written plain; `sequence::parse` keeps the same
  lines for `(r#steps: [...])` as for `(steps: [...])`.

**Out (do not do):**
- writing raw identifiers in edits: an edit writes a field name as given.

**Estimated size:** about 120 lines (code 40, tests 80).

## Implementation steps

1. Read `ron_text.rs`'s scanner (`raw_string`, the identifier and field
   reading) and RON's grammar for raw identifiers.
2. Tell `r#` + identifier from `r#` + `"` and `r"`.
3. The tests (Scope).

## Acceptance criteria

- [x] `ron_text::parse` reads `(r#steps: [Wait(0)])` and `.field("steps")`
      finds the list.
- [x] Raw strings read as before.
- [x] `sequence::parse` keeps a step's line under `r#steps`.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the cases of the acceptance criteria.
- Fuzz-style: `ron_text`'s existing property tests still pass.

## Completion notes

`ron_text`'s scanner reads `r#` before a letter or `_` as a raw
identifier: a field's name (`field_name` skips the `r#`, and the field's
text drops it, so `.field("steps")` finds `r#steps`; `Item::key` still
spans `r#steps`), a struct's or variant's name (`r#Some(…)` is `Some` to
the pointer code), a bare value, and a map key (`key_text` drops the
`r#`, so `r#k` and `k` are one key). Any other `r#` or `r"` is a raw
string as before, with its old errors (`r#1`, `r##x`). The class, every
reader of an `r#` in `ron_text` (the value scanner, the field names,
`key_text`), is covered; the other RON scanner, the bundle layout's
`raw_string_len`, already needed a `"` after the hashes. The property
test's pieces gain `r#x`.

After CodeRabbit's review: a raw identifier takes `.`, `+`, `-` and a
digit first, as `ron` does (`r#foo-bar`, `r#1a`). Where a value goes (a
struct's or variant's name, a bare value, a map key) a raw identifier
that is no plain name keeps its `r#`: `ron` reads `r#Some(…)` as a
variant, not an option, and `r#true` as no bool, so a pointer and a map
key keep them apart (`name_text`). The template merger
(`crates/cli/src/template/ron_merge.rs`) matches a struct field by its
name, and a struct's name and a map key by `ron_text::key_text`, now
public, so `r#b` and `b`, `r#Game` and `Game`, `r#k` and `k` merge as one
(`docs/templates.md` says so). In a map key, a struct's field name inside it
always loses its `r#` (`(r#true: 1)` is `(true: 1)`) and a nested map's
key keeps it (`{r#true: 1}` stays apart from `{true: 1}`). A pointer
reaches a field named `1` or `foo-bar` written raw, and removing such a
field undoes by a restore (an `add` can't write its name). A pointer
segment that is a raw identifier (`/r#k`) keeps the meaning it had
before: it names the string key `"r#k"`, and an `add` there adds that
string key; a key written `r#k` is named `/k`, as `ron` reads it. With no
such string key it names a key that keeps its `r#` (`/r#true`), never a
plain one, so an edit's undo there resolves; spaces around it (`/ r#k`)
keep that meaning. An `add` at `/r#Wall(1)` writes the raw-named key as
given, beside a string key `"Wall(1)"`, and `/r#Wall(1)` names it (a
string key `"r#Wall(1)"` first, as before). The
merger compares a struct's `id` by `key_text` too, so `id: r#Wall` is
the `id` `Wall`, and compares two values it can't merge the same way
(`Wall` and `r#Wall` agree, `true` and `r#true` don't), and a list's
items the same way: `[Wall]` gains no `r#Wall`.

Deviations: the template merger's change, which the ticket didn't name:
its fields compared the raw spelling, and a part writing `r#b` beside a
base writing `b` would have given both.

Docs: none, the module's docs say it reads RON, and RON's raw
identifiers are now read as RON reads them.

Guard: `a_raw_identifier_is_the_name_it_writes` compares the tree of
each place a name goes (field, nested field, struct, variant, map key,
bare value) written raw and plain, and
`the_steps_keep_their_lines_under_a_raw_identifier` holds `sequence::parse`.

Behaviour: shuyi-assets: `ron_text::parse` (and `set_field`,
`append_to_list`, `apply`, `shuyi patch`) reads a file with raw
identifiers that it refused; a sequence file's `r#steps` keeps its lines.
Behaviour: shuyi-cli: a template part's `r#name` field, `r#Name(…)`
struct or `r#k` map key merges with the base's `name`, `Name(…)` or `k`.

The game's RON files hold no raw identifier (`gh search code --repo
ibasho-corp/visions-of-shuyi 'r#' --extension ron`: no hit).

No break.

Book: none, `key_text` is a helper for tools comparing RON keys (the
template composer); no chapter teaches `ron_text`'s functions one by one.

Skills: none, the skill pack teaches no `ron_text` function, and a game
writes RON the same way with raw identifiers read or not.

Follow-ups: none
