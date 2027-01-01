---
id: "3862"
title: "Every problem in a language file, a keymap or a map's header names its own line, read from the parsed RON tree instead of a text search"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3862 — Problems name their own line, read from the parsed tree

## Context

Found by the audit of 2026-12-22, by reading. `Format::decode` promises
"every problem found, each with file and place"
(`crates/assets/src/format.rs:121`). Three kinds don't keep it.

**Language files have no line at all.** The `at` closures of
`english_and_places_from_source` (`crates/assets/src/lang.rs:563`),
`entries` (`:743`) and `add_lines` (`lang/lines.rs:270`), and the checks
of `lang.ron` (`lang.rs:815-834`), build a `ContentError::new` with no
`.at`. A bad placeholder, a plural or a key used twice reads
`lang/fr/ui.ron: "menu.quit": …`, and the author searches the file. Only
RON's own syntax errors have a place. **From 4163 (done):** an entry of a
pack's `ui.ron` and `data.ron` and a text of the source now name a line,
found by searching the file for the key (`line_of_entry`, `line_of_key`):
the parsed tree replaces that search. `add_lines` and the checks of
`lang.ron` still name none.

**A keymap's lines are guessed.** `line_of_quoted` (`keymap.rs:1482`)
takes the first line past the section's that holds the name in quotes:

- a section written on one line is skipped: `from` is the section's line
  counted from 1, used as an index counted from 0 (`:1064`), so an error
  on the picker's `"Up"` lands on the next `"Up"` of the file, `pad`'s;
- the default actions share names with keys (`Left`), so with
  `"Cancel": ["Left"]` above `"Left": ["Nope"]`, `Left`'s error is on
  `Cancel`'s line;
- a missing action has no line (`:1454`).

**A map's header is searched too.** A feature's problem has no place
(`grid_map.rs:432`, `:438`), against the module's first paragraph.
`header_position` gives the first text that matches, so with `name:
"cave"` above `look: (tiles: "cave")` the look's error is on the name.
`prop_position` (`:623`) starts at the first `props` of the header, a
map's name included.

The crate has an exact reader: `ron_text::parse` gives every value's,
field's and key's span. `sequence.rs:214-254` and `quest.rs` place their
problems with it. 2530 (done) gave these files codes, not places, and
left the rest of the keymap's codes to "a later ticket".

## Nick input

None.

## Scope

**In:**
- **One helper**, crate-private, in `crates/assets/src/ron_text/spans.rs`:
  `Spans::read(text)` holds the tree (`None` when the text isn't RON) and
  the line breaks. `line(offset)` and `place(offset)` give a 1-based line,
  and a line and column counted in **characters**
  (`ParseError::line_column` counts bytes). `Node::entry(key)` gives the
  `Item` of a struct's field or a map's key, matched as
  `pointer::map_slot` matches. It is made lazily (`core::cell::LazyCell`),
  at the first problem, so a good file of these three kinds parses once,
  as today. `sequence.rs` and `quest.rs`, which keep their lines, use it
  in place of their own table of breaks.
- **Language files**: each entry's problem is at its line. Entry *i* of
  the decoded list is item *i* of the tree, so a key used twice points at
  its second place. `lang.ron`'s problems are at their field.
- **The keymap**: each problem at its own entry, a missing action at its
  section's line. `line_of_quoted` and the `from`, `anchor` and
  `search_from` threading go. The doc comment of `validate_pad`, now on
  top of `validate_layer_buttons` (`:1257`), goes back to its function.
- **The keymap's codes**, for the sites with none:

  | Problem | Code |
  | ------- | ---- |
  | a missing action; a layout id or a target id badly written | `SH2001` parse |
  | a reserved key; a system menu item in a chord; a button on an action that can't be rebound | `SH2008` unknown name |
  | the Playdate's table given twice | `SH2009` duplicate |
  | no layout; more than `SLOTS` keys; the stick's percents | `SH2010` out of range |

- **The reserved key's message** says what to do. Today it ends "see
  controls.md" (`:1349`), a file of the game this engine came from. New:
  `Escape always cancels and Delete empties a slot: leave them out`. Also
  `crates/cli/errors/SH2008.md:12` and the book's two outputs
  (`site/content/learn/book/actions.md:322`, `:335`).
- **The map's header**: a feature's problem at its key (matched as a tile,
  so `(3,0)` and `(3, 0)` are one, as `grid_map/write.rs` reads keys), a
  look's at `look.tiles`, a prop's at its key in `look.props`, a terrain's
  at its legend entry. `prop_position` goes. `legend_position` and
  `header_position` are public and stay.
- **Either order with 3880** (the keymap's top-level `playdate` table
  goes): if 3880 is done, leave out the row for the table given twice, and
  place 3880's refusal of the old table with `Spans`; if not, nothing to do
  (3880 takes the row out with the error).
- **Either order with 3858** (a map's header gains `pieces`): if 3858 is
  done, its errors' places move to `Spans` too, and the search it shares
  with `prop_position` goes; if not, nothing to do (3858 uses `Spans`).
- **Either order with 2237:** if 2237 is done, its `check_in` uses
  `Spans`, and `line_of_quoted` is deleted where it was moved to; if not,
  nothing to do (2237 then uses `Spans`).
- **Either order with 2290:** if 2290 is done, `check_looks` places its
  lights and props with `Spans`; if not, nothing to do (2290 uses it).
- **Either order with 2427:** if 2427 is done, its two new checks in
  `validate_layouts` get their line from `Spans` and a code from the table
  above; if not, nothing to do (2427 gives them both).
- A `Behaviour:` line: these errors gain a line or a code, and one text.

**Out (do not do):**
- Part sets, sound effects and corner recipes (3878).
- One error per unknown map character, and the codes of the tile rows and
  the header (3861).
- The `match line_of(` sites and entries found by an `id:` (2247).
- Codes for a language file's text problems.

## Implementation steps

1. Write `Spans` with its tests, and move `sequence.rs` and `quest.rs`.
2. Language files, then their tests' expected texts.
3. The keymap: places, codes, the message, the pages that quote it.
4. The map's header.
5. The either-order parts whose tickets are done; the guard.

If the PR passes about 1,200 lines, split step 4 off into its own ticket.

## Acceptance criteria

- [ ] **Guard:** a table test feeds one broken file per error site of the
      three kinds and compares the line reported with the line the test
      wrote. A second test reads `keymap.rs`, `lang.rs` and
      `lang/lines.rs` and fails on a search of the source text by line.
- [ ] A keymap with its picker on one line, and one with `"Cancel":
      ["Left"]` above `"Left": ["Nope"]`, each report the right line.
- [ ] A map named `Stage props` or `cave` reports its prop's and its
      look's error at the prop and the look.
- [ ] Every keymap problem has a code and a line.
- [ ] A good file of each kind builds no tree: `Spans::read` isn't called
      (a test counter).
- [ ] No file but the tests that name it mentions `controls.md`.
- [ ] The completion notes have the `Behaviour:` and `Guard:` lines.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `Spans` on CRLF, characters of several bytes, a text that isn't
  RON; `Node::entry` on a string, a character and a tuple key.
- Unit: the guard's table; the two wrong lines above.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line.)*
