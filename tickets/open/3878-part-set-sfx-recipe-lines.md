---
id: "3878"
title: "A part set's, a sound effect's and a corner recipe's problems name the right line however the file is spelled or laid out"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3862"]
nick_input: none
completed:
---

# 3878 — Part sets, sound effects and corner recipes name the right line

## Context

Found by the audit of 2026-12-22, by reading. 3862 gives `shuyi-assets`
one way to find the place of a value in a RON text (`Spans`, over
`ron_text::parse`) and moves the language files, the keymap and the map's
header onto it. Three more readers search the text with scanners of their
own, and each can point at a wrong line or at none.

**Part sets** (`crates/assets/src/parts/check.rs`). `Found::line` looks
for a line that starts with the section's name, and the checker asks for
`colours` (`:195`). The format reads `colors` too (`#[serde(alias =
"colors")]`, `parts.rs:135`), so in a file that writes `colors: {` a
colour group's bad hex value or unknown key has **no line**. When a kind
in that file writes `colours:`, the kind's line is taken for the
section's, and the error can land on a wrong one. A section on the line
of the opening bracket (`(size: (0, 8), slots: [...]`) isn't found
either.

**Sound effects** (`crates/assets/src/sfx.rs:304`). `field_line` takes
the first line where the word is followed by `:`. With `vibrato: (hz: 6,
percent: 5),` above `hz: 30000,`, the error `hz 30000 is over 12000`
names the vibrato's line. A comment `// hz: the pitch` above the field
wins too.

**Corner recipes** (`crates/assets/src/corners/recipe.rs:371`).
`line_of` is the same function written again, and its keys (`at`,
`inside`, `origin`) are found in comments as well.

The usual hand-written order gives the right line for a sound effect, so
this is seldom hit: it is the rest of 3862's class (`AGENTS.md` rule 14).
2247 lists the callers of `error::line_of` and names none of these.

## Nick input

None.

## Scope

**In:**
- **Part sets**: `Found` looks each problem up by structure: field
  `colours` or `colors`, then the entry's key, then the item's index. A
  slot or a key grey written twice points at the second. `At`, `field`,
  `under`, `entry` and `holds` go.
- **Sound effects**: `problems` keeps its public type (`Problem = (&'static
  str, String)`), and `from_source` maps each name to its path: `hz` to
  `["hz"]`, `at_ms` to `["step", "at_ms"]`, and so on. `field_line` goes.
- **Corner recipes**: `parse` fills `Source` with six lines on every good
  load, so it builds one `Spans` and takes all six from it. A recipe's
  fields sit inside an enum's variants (`make: Tile(tile: (… at: …))`),
  so the path differs by variant. `line_of` goes.
- **Picture sets**: `picture_set.rs:177-181` finds its lines by text
  search too, on every good load (it keeps them). Move it the same way.
- No message changes. A `Behaviour:` line: a problem that had no line, or
  a wrong one, has its own.

**Out (do not do):**
- `error::line_of`'s callers, and entries found by an `id:` (2247).
- `palette::line_of_key`, whose keys are the root's (2247 writes it over
  `line_of`).
- The checks themselves, and their codes.

## Implementation steps

1. Read 3862's `Spans`, and `quest.rs` as its example.
2. Part sets, then sound effects, picture sets and recipes.
3. Move the two tests that call the old functions directly
   (`sfx/tests.rs:203`, `corners/tests.rs:341`) to the readers.
4. Widen 3862's guard to these files.

## Acceptance criteria

- [ ] The table of broken part sets in `parts/tests.rs` passes with the
      same messages and the lines the test wrote when the file is spelled
      `colors:`, when its sections are in the reverse order, and when
      `size` and `slots` are on the opening bracket's line.
- [ ] A sound effect with its vibrato above its `hz`, and one with a
      comment naming the field, each report the field's line.
- [ ] A recipe whose comment holds `at:` above the field reports the
      field's line.
- [ ] A good part set and a good sound effect build no tree (3862's
      counter). A recipe and a picture set, which keep their lines, build
      one.
- [ ] **Guard:** 3862's test that fails on a search of the source text by
      line covers `parts/check.rs`, `sfx.rs`, `corners/recipe.rs` and
      `picture_set.rs`.
- [ ] The completion notes say how many lines went and came: about even
      is expected.
- [ ] The completion notes have the `Behaviour:` and `Guard:` lines.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-assets`' clippy and tests pass locally.

## Tests required

- Unit: the cases above, one per reader; a duplicated slot and key grey
  at their second place.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line.)*
