---
id: "4401"
title: "The plain-text API says what an enum variant's fields mean, and prints code as it is written"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/xtask/src/rustdoc_index", "crates/xtask/src/api_text"]
---

# 4401 — The plain-text API says what an enum variant's fields mean, and prints code as it is written

## Context

Found by the audit of 2026-12-22, by reading the code. `cargo xtask
api-text` (3413, done) writes `/api/<crate>.txt`, which `llms.txt` gives to
agents: each public item on a line, with its first doc sentence. Two faults:

**A struct variant's fields have no docs.** `Walk::item`
(`crates/xtask/src/rustdoc_index.rs:132`) walks a struct's fields, an enum's
variants and a trait's items. A `variant` falls to `_ => {}`, so the named
fields of `Enum::Variant { field }` never enter the index. A `union`'s
fields are left out too. So:

- `api_text::text` (`api_text.rs:572`) finds no item for such a line and
  writes it with no sentence. `SoundRequest::Sound`
  (`crates/platform/src/audio.rs:39`) has five documented public fields
  that lose theirs.
- `spellings` (`api_text.rs:381`), the check that keeps UK spellings out of
  the public API, reads only the index. A variant field named `colour`
  would pass. None was found today, so this is a hole and not a live error.

A grep finds about 260 struct variants outside xtask. That is an upper
bound: some are private, and about 45 are `shuyi-cli`'s.

**Brackets vanish from code.** `first_sentence` calls `unlinked`
(`api_text.rs:475`) before it looks for code spans. `unlinked` strips every
`[…]` pair. So these public items print a wrong text:

| Item | Written | Printed |
| ---- | ------- | ------- |
| `StorageError::InvalidKey`, `is_valid_key` | `^[a-z0-9_-]{1,64}$` | `^a-z0-9_-{1,64}$` |
| `Face::pages` | `pages[n]` | `pagesn` |
| `dither::brightness` | `[r, g, b, _]` | `r, g, b, _` |

The first is a wrong regular expression for a rule every save key must keep.

## Nick input

None.

## Scope

**In:**
- `Walk::item` walks a variant's named fields and a union's fields.
- `unlinked` copies a code span that starts outside a link as it is.
- The fixture gets a documented struct variant, and its files are made
  again.
- **Either order with 3439:** if 3439 is done, write its tracked copy
  `crates/cli/api/` again in this PR (`cargo xtask api-text --out
  crates/cli/api`); if not, nothing to do (3439 writes the copy from the
  corrected text).

**Out (do not do):**
- A tuple variant's fields: they are named `0` and `1`.
- `guides.rs`'s own `unlinked`: it strips only `[words](target)`, so it
  doesn't have this fault.
- Leaving out derived trait impls, or the files' size: 3439.

## Implementation steps

1. In `Walk::item`, add a `"variant"` arm that walks
   `inner["variant"]["kind"]["struct"]["fields"]` with `named`, and walk the
   union's fields as a struct's. `ids` already drops the nulls of stripped
   fields. Check both key names in the pinned nightly's JSON first.
2. Rewrite `unlinked`'s scan: take the first of a backtick and a `[`. A
   backtick span is copied whole, by its run of backticks. Inside a link's
   words, the closing `]` is looked for outside code, so ``[`a[0]`](x)``
   gives `` `a[0]` ``. About 10 lines, and no Markdown parser.
3. In `rustdoc_index/fixture/lib.rs`, add to `Align` a documented variant
   `At { x: u32 }` with a documented field. Make `fixture.json` and
   `listing.txt` again on `nightly-2026-08-16`, as the file's header says.
   The new listing must show the field's own line: that `cargo-public-api`
   lists one is known behaviour of the tool, and nothing here shows it yet.
4. Run `cargo xtask api-text --check` over the engine. Rename nothing
   unless the check now finds a UK spelling.

## Acceptance criteria

- [ ] `index.get("fixture::timer::Align::At::x")` has the field's docs, and
      the fixture's text snapshot shows its sentence.
- [ ] `/api/shuyi_platform.txt` has a sentence on
      `SoundRequest::Sound::cue` and its other fields.
- [ ] The four items of the table print as written.
- [ ] Guard: the unit cases below for brackets in code, and the fixture's
      variant field in the index test and in a `spellings` test (a field
      with a UK spelling is reported).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `first_sentence` on `^[a-z0-9_-]{1,64}$`, `pages[n]`,
  `#[non_exhaustive]`, `[r, g, b, _]`, a link whose words are code with a
  bracket, a lone backtick, and today's link cases unchanged.
- Unit: the index and `spellings` on the fixture's variant field.
- Snapshot: the fixture's text.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Follow-ups:` line and a `Guard:` line.)*
