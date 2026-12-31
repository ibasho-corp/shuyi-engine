---
id: "3853"
title: "A RON data file writes a row once over a list: its strings filled per entry before the typed read, with problems on the template's line"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: in-progress
blocked_by: []
nick_input: none
completed:
---

# 3853 — A RON data file writes a row once over a list

## Context

1. **The request:** a request from the game Wurmvor Idle
   (https://github.com/ibasho-corp/wurmvor-idle), an idle game built on
   thousands of rows of data, many of them the same row in several
   materials. Until this lands it expands template rows in its own
   loader, on the file's text before the typed read:
   `crates/rules/src/content/expand.rs`, 332 lines, on its `main` (its
   `engine-notes.md`, "No row templates in data files"). The request is
   this engine ticket.
2. **The job:** a designer writes "a lump of `{m}`" and "smelt `{m}`"
   once, over the list of metals, instead of one row per metal, and a
   typo in the template is reported at the template's line, naming the
   metal whose copy it broke.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** a game's RON data is read by `Ron<T>` /
   `parse_ron` (`crates/assets/src/ron.rs`), straight into the game's
   types through serde, with `file:line:col` errors. RON has no way to
   write a row once over a list, and the `ron` crate's `Value` can't
   carry the enum variants typed rows use, so a game can't expand a
   template after a generic parse: it has to do it on the text. The
   engine already reads a RON text for where its pieces are without
   rewriting it (`ron_text::parse`, `crates/assets/src/ron_text.rs`,
   line 979: a tree of `Node`s with byte offsets). 3848 wrote tables of
   rows keyed by id and 2230 (done) a game's own kinds in JSON and CSV;
   neither plans templates. `cargo shuyi docs template` finds only
   `shuyi new`'s game templates.
5. **An example from another genre:** an RPG's weapons in bronze, iron
   and steel; a farming game's seeds and crops for each plant; a
   strategy game's units per faction colour.

The game's `over` lists plain ids (`over: ["iron", "tin", "copper"]`),
and the fields come from the material rows of another file. A material's
display text is the text key `material.<id>`, not a field of its row, and
some placeholders come from a nested `vars` map
(`crates/rules/src/content/load.rs:202-225`). So the caller gives each
entry's fields and display text.

Amended 2026-12-22 (audit): an id of an inline list is looked up in
entries the caller gives, and templated map entries are left to a ticket
of their own.

## Nick input

None.

## Open questions

- Q1 [technical] How is a template written so the file stays RON? | default: a list item `Over(<list>, <row>)`, a tuple-struct form RON already reads | settled by agent: Scope, *Settled when written*
- Q2 [technical] Where do the lists live? | default: written inline, or named in a `lists` file the format is given | settled by agent: Scope, *Settled when written*
- Q3 [technical] How do the copies' lines map back to the template? | default: the expander keeps a map from each copy's byte span to the template's and the entry, and the error's place is mapped through it | settled by agent: Scope, *Settled when written*
- Q4 [technical] Which placeholders? | default: `{m}`, `{M}` and `{m.<field>}`, in strings only, `{{` and `}}` for braces | settled by agent: Scope, *Settled when written*
- Q5 [technical] Where does a typed-read error with no position go? | default: the template's first line, naming the entry | settled by agent: Scope, *Settled when written*
- Q6 [technical] (needs Q1) Can a game's own enum variant named `Over` clash? | default: only a direct item of a list is read as a template, and only with templates on | settled by agent: Scope, *Settled when written*

## Scope

**In:**
- **The template form.** In a RON file read with templates on, an item
  of a list written `Over(<list>, <row>)` stands for one copy of `<row>`
  per entry of `<list>`, in the list's order, where the item stood.
  `<list>` is a list written inline (`["iron", "copper"]`, or entries
  with fields, `[(id: "iron", tier: "1"), …]`) or the name of a list
  (`"metals"`) from the lists the format is given. Templates don't nest:
  an `Over` inside a row is an error.
- **Ids with fields from the caller.** The format may also be given
  entries by id (made, say, from another table's rows), each with its
  string fields and, optionally, its display text. A bare id of an inline
  list takes that entry's. When entries are given, an id that is not
  there is an error at its line and column; when none are, a bare id has
  no fields.
- **Placeholders**, in the row's strings only: `{m}` the entry's id,
  `{M}` its display text when the caller gives one, else the id with its
  first letter in capitals, `{m.<field>}` one of the entry's string
  fields. `{{` and `}}` write a brace. An unknown placeholder or field is
  an error at its line and column. A filled string is still a string to
  the typed read.
- **The expander:** `shuyi_assets::ron_template::expand(file, text,
  lists) -> Result<Expanded, Vec<ContentError>>`, on `ron_text::parse`'s
  tree, before the typed read. `Expanded` holds the text and a map from
  each copy's span back to the template's place and its entry.
- **The format:** `Ron::templated(lists)` (and a `parse_ron_templated`)
  expands, then reads as `Ron` does; a problem of the typed read that
  falls in a copy is placed on the template's line and column, and its
  message names the entry (`… (in the copy for "copper")`). Every
  problem of the expansion is reported at once.
- A file with no `Over` item reads as it does with `Ron` (the same
  value, the same errors).
- ADR-0007: the expander gets a fuzz-style test and joins the fuzz
  registry (`docs/formats.md`'s *Fuzzing*, ADR-0172); `Ron::templated`
  is a `Format` with an id of its own (`ron-templated`), with a
  determinism fixture as a row of `shuyi_assets::golden`'s table.
- A docs section in `docs/formats.md` and the book's data chapter, and
  the `shuyi-import-art` skill's data part if it names RON tables.
- New public types follow ADR-0039: `Expanded` is `#[non_exhaustive]`
  with accessors; the lists' type is built with a constructor.
- **From 3848 (done):** a `Table<T>` (`shuyi_assets::table`) is an asset
  kind, so `Ron::<Table<T>>::templated` reads one once `Ron` has it. This
  ticket gives its copies their places: `Ron::templated` notes each copy's
  line as its template's (`DecodeCx::note_rows`), an id two copies share is
  reported there with both entries, and a wrong reference in a copy is
  placed through `Expanded`. Today `table/places.rs` finds one by counting
  the items of the file's own list, which a template makes wrong.

- **Settled when written:**
  - `Over(<list>, <row>)` is RON a parser already accepts, so editors,
    `ron_text` and the game's other tools read the file unchanged.
  - The expansion is on the text's tree, never on `ron::Value`, so
    enum variants in a row survive.
  - A typed-read error with no position (a missing field) is placed on
    the template's first line, naming the entry.
  - `Over` is read as a template only as a direct item of a list in a
    file read with templates on; the docs name it reserved there.
  - The map of spans places each problem: the copies are made in a new
    text, and the source keeps its lines.

**Out (do not do):**
- Templates in CSV, JSON or a workbook sheet (2230, 3852): RON only.
- Arithmetic or conditions in placeholders: a field of the entry holds
  any per-entry value.
- Inheritance between rows (a row extending another).
- Checking ids and references between rows: 3848 did it.
- A map entry written once over a list (a text map's templated keys): a
  ticket of its own, filed with `write-ticket` when this one is closed.

**Estimated size:** about 1,100 lines (code 500, tests 450, docs 150).

**Split:** past 900 lines, split off what the caller gives the format
(the named `lists` and the entries by id) into a new ticket; inline lists
stay here.

## Implementation steps

1. Read `crates/assets/src/ron.rs`, `crates/assets/src/ron_text.rs`
   (`parse`, `Node`), `crates/assets/src/error.rs` and 3848.
2. Write `ron_template::expand` with its span map and the placeholder
   fill.
3. Add `Ron::templated` and `parse_ron_templated`, mapping a typed
   read's place back through the span map.
4. Tests, a fuzz-style test of the expander (ADR-0007), and the docs.

## Acceptance criteria

- [ ] A list holding `Over(["iron", "copper"], (id: "lump_{m}", name: "{M} lump"))` reads as the two rows `lump_iron` / "Iron lump" and `lump_copper` / "Copper lump", in place.
- [ ] A typed-read error in a copy (a field of the wrong type) is reported at the template's line and column, naming the entry.
- [ ] `{m.tier}` with an entry that has no `tier` is an error at the placeholder's line and column.
- [ ] A bare id of an inline list, with entries given, fills `{m.tier}` and
      `{M}` from its entry; an id with no entry is an error at its line and
      column.
- [ ] A file with no `Over` reads exactly as with `Ron` (a test over the engine's own RON fixtures).
- [ ] A row holding an enum variant (`kind: Ore`) survives the expansion.
- [ ] The expander never panics on any text (a fuzz-style test).
- [ ] The completion notes say which lines of Wurmvor Idle's `content/expand.rs` this lets it delete, and which it can't.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each placeholder, `{{`, an unknown placeholder, a nested `Over`,
  a named list and an unknown one.
- Property / fuzz: the expander on random text never panics; a file
  without `Over` expands to itself.
- Integration: `Ron::templated` on a fixture of rows with enum variants.

## Progress

- Steps 2–3 done: `ron_template`, `Ron::templated`, `parse_ron_templated`, table places; 24 tests pass. Next: golden row, fuzz registry, docs.
- Step 4: golden row, fuzz registry, formats.md and book done. Next: gates, archive, PR.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*
