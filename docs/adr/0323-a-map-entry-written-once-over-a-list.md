# ADR-0323: A map's entry written once over a list: `Over(<list>, <key>): <value>`

- **Status:** Accepted
- **Date:** 2027-01-01
- **Related tickets:** 3893
- **Extends:** ADR-0309 (a template is a map's entry too)
- **Governs:** `crates/assets/src/ron_template.rs`, `crates/assets/src/ron_template/`

## Context

ADR-0309 writes a list's item once over a list. A map keyed by id, such as
a game's texts (`"lump_{m}": "{M} lump"`, one key per material), had no
such form. An entry is a key and a value, so the template has to cover
both and stay RON that `ron_text::parse` reads.

## Decision

- A map's entry whose key is written `Over(<list>, <key>)` is a template:
  one entry per entry of `<list>`, as `<key>: <value>`, both filled.
- Lists, placeholders, problem places, the bound on copies and the ban on
  nesting are a list item's. A copy is the source from `<key>` to
  `<value>`, with what closes the `Over(…)` taken out.
- Two entries with one key are the typed read's repeated key error
  (`SH2009`).
- `Over(…)` is reserved as a map's key, as it is as a list's item.

## Consequences

- A game's own enum variant named `Over` can't be a map's key in a file
  read with templates (`r#Over(…)` is left as it is).
- The list sits in the key, away from the value that is also filled.

## Alternatives considered

- **`Over(<list>, <key>, <value>)` as the key, with a dummy value:** a map
  entry without a value isn't RON.
- **A template as the whole map, `Over(<list>, {..})` beside other
  entries:** it can't stand among a map's entries without a key and a
  value of its own.
