---
id: "3893"
title: A RON map's entry is written once over a list, its key and value filled per entry
type: feature
milestone: After MVP
tier: 3
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2027-01-01
---

# 3893 — A RON map's entry written once over a list

## Context

3853 (done) writes a list's item once over a list:
`Over(<list>, <row>)` (`crates/assets/src/ron_template.rs`). A map's
entry has no such form, so a text map (`"lump_{m}": "{M} lump"`, one key
per metal) is still written by hand or expanded by the game. Wurmvor
Idle (https://github.com/ibasho-corp/wurmvor-idle) fills its template
rows' text keys so (`crates/rules/src/content/load.rs`).

## Nick input

None.

## Scope

**In:**
- A form for an entry of a `{ }` map, filled as a list's item is, with the
  same lists, entries and placeholders, its problems placed the same way
  and its copies counted towards `ron_template::MAX_EXPANDED`. The form
  must stay RON that `ron_text::parse` reads.
- Two copies with one key are the repeated key error.

**Out (do not do):**
- Arithmetic in placeholders.

## Implementation steps

1. Choose the form (a key `Over(<list>, <key>)` with the value beside it,
   say) and add it to `Writer::walk`.
2. Tests, and `docs/formats.md`'s *Rows written once over a list*.

## Acceptance criteria

- [x] A map's entry written once reads as one entry per id of its list.
- [x] A problem in a copy is at the template's line, naming the entry.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: a map's copies, a repeated key, a problem's place.

## Completion notes

Done: a map's entry whose key is written `Over(<list>, <key>)` is filled
per entry, key and value, by `ron_template::expand`, so by
`Ron::templated` and `parse_ron_templated` (ADR-0323, `docs/formats.md`,
the book's *Assets and formats*). No new public item.

Choices:

- The form is the ticket's example: `Over([..], "lump_{m}"): "{M} lump"`.
  Each copy is the key and the value with the `Over(…)` closing part taken
  out between them, so both are filled, placed and counted as a list's row
  is. The key and the value may be any RON, not only strings.
- Two copies with one key are refused by the typed read's existing
  repeated key error (`SH2009`), with the entry named.
- A template inside a template's key or value is refused, as inside a row; one inside another entry's key is written out.

Book: none, no public item changed; the chapter's sentence says the map form.

Skills: none, no skill teaches RON tables or their rows; `ron-templated`
is for a game's own tables, which `docs/formats.md` holds.

Behaviour: shuyi-assets: in a file read with `ron-templated`, a map key written `Over(…)` is now a template; a game's own enum variant of that name, as such a key, was read as itself before.

Follow-ups: none
Coordinated: no peers told (the conductor's instruction).
