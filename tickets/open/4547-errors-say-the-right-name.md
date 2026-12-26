---
id: "4547"
title: "An error that refuses a name says the right one: every SH2008 lists what it takes, the nearest first, and Is(\"…\") says when to drop the quotes"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/assets/src/error.rs", "crates/assets/src/grid_map.rs", "crates/assets/src/parts/check.rs", "crates/assets/src/tileset/def.rs", "crates/assets/src/keymap.rs", "crates/cli/src/expect.rs"]
---

# 4547 — An error that refuses a name says the right one

## Context

Found by the audit of 2026-12-22, by reading the code.

`SH2008`'s help says "use one of the names the message lists, or fix the
spelling" (`crates/cli/src/contract/codes.rs:531`,
`crates/cli/errors/SH2008.md`). Ten places give the code and list no name:

- `legend '#': unknown terrain "wal"` (`crates/assets/src/grid_map.rs:401`)
  and `terrain "wal" is not one of the game's terrains`
  (`tileset/def.rs:526`). These matter most: the terrains are in the
  game's Rust code, so the reader must go and search for them.
- `'x' is not in the legend` (`grid_map.rs:550`);
- seven in `parts/check.rs`: a key (205), a slot (274, 285, 330), a base
  kind (322), a part (345) and a colour group (364). Their names are in
  the same file.

Where names are listed (`keymap.rs:1399`, `crates/ui/src/text.rs:93`),
they are in declaration order and the likely one isn't pointed out. A
misspelt action gives two errors that don't know of each other: `unknown
action "Confirms"` and `missing action "Confirm"`.

One error of another kind has the same fault. `Is("/scene/data/outcome",
"\"Won\"")` in a `play.ron` fails with `/scene/data/outcome is "Won", not
"Won"` (`crates/cli/src/expect.rs:81`): the value is printed as JSON and
the wanted text raw. A string is written without quotes, which
`docs/contract.md` says and the `shuyi-test` skill doesn't.

No agent was seen losing time on these; the saving, about one search or
one more run for each such mistake, is an estimate.

**The class:** a message that knows the right name and doesn't say it.
2509 (done) wrote the codes and their help; nothing held a message to its
help.

## Nick input

None.

## Scope

**In:**
- **One constructor for the code.** `ContentError::unknown_name(file,
  what, given, known)` in `shuyi-assets` writes the message and sets
  `SH2008`: `legend '#': unknown terrain "wal"; did you mean "wall"? The
  terrains are floor, wall, water`. With no near name, no question. Past
  12 names, the first 12 and how many more, unless a list is printed whole
  today: the keymap's and the text's lists stay whole.
- **`nearest(given, known) -> Option<&str>`**, public in `shuyi-assets`:
  at most 2 edits, and fewer than half the name's letters. The edit
  distance exists: `distance` in `lang/lines.rs:310` is private. Move it
  to a module of its own and use it from both.
- **The ten places** use the constructor, and so do the keymap's unknown
  action and the text's placeholder. For the keymap's table, `nearest`
  looks first at the actions that table lacks.
- **A map's terrains.** `grid_map::parse` gets terrains as a function, so
  `MapFormat` (`#[non_exhaustive]`, `Copy`, a `const fn new`) gains
  `terrains: &'a [&'a str]`, empty in `new`, set by a `const fn
  with_terrains`. The grid template, the examples and the tutorial's
  `FORMAT`s set it from `TERRAIN_NAMES.names()`. A game that doesn't gets
  today's words.
- **`Is` and `Holds`:** when the wanted text is a JSON string equal to the
  value, the failure says to write it without quotes and shows the line:
  `Is("/scene/data/outcome", "Won")`. What passes doesn't change.
- `SH2008.md`, the book's pages that print these messages
  (`learn/book/actions.md`, `games-and-screens.md`), and one sentence on
  strings in the `shuyi-test` skill's step 5.
- A `Behaviour:` line: the messages' words.

**Out (do not do):**
- A key chord, a pad button and a save bundle's bad key
  (`storage/bundle.rs:687`): they are read by shape, not from a list, and
  give examples.
- A fix a tool can apply.
- An unknown cue (4082 does it).
- Codes on `.dlg` and cinematic errors (2237 does it).
- Accepting a quoted string in `Is`: the skill examples and the eval
  grader read the same `holds`.

**Either order with 3872:** if 3872 is done, the nearest key of its unused
entries comes from `nearest`; if not, nothing to do (3872 calls it).

**Either order with 4082:** if 4082 is done, its nearest cue comes from
`nearest`; if not, nothing to do (4082 calls it).

**Either order with 2773:** if 2773 is done, change the message its tests
and the grid skill's example expect; if not, nothing to do (2773 expects
the message it finds).

**Either order with 4208:** if 4208 is done, `expect.rs` is in its new
crate; if not, change it in `crates/cli/src/`.

## Implementation steps

1. Move `distance`; write `nearest` and the constructor with their tests.
   Both must build with no `std`.
2. Change the ten places, then the two that list names already.
3. `MapFormat::terrains`, then the template, `examples/` and
   `site/tutorial/` (`rg -n "MapFormat::new"`). Run `SHUYI_BLESS=1 cargo
   test -p shuyi-cli --lib template` for `plans.golden`.
4. `expect.rs` and its pinned test (`expect/tests.rs:17`).
5. The guard, the docs, the skill.

## Acceptance criteria

- [ ] In a new grid game, a legend with `"wal"` fails `check` with a
      message that says `did you mean "wall"?` and lists the terrains.
- [ ] A keymap with `"Confirms"` for `"Confirm"` names `Confirm` in the
      unknown action's error, in a layout and in `pad`.
- [ ] Guard: a test fails when `codes::UNKNOWN_NAME` is given anywhere in
      the engine's crates outside the constructor and a short list of
      exceptions with their reasons.
- [ ] Guard: a table with one misspelt name for each place finds the right
      name in each message.
- [ ] `Is("/result/name", "\"title\"")` on the value `title` fails with
      the line to write, and no message says a value isn't itself.
- [ ] The completion notes have the `Behaviour:` and `Guard:` lines.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `nearest` (a swap of two letters, a short name with no near one, a
  tie, no names); the constructor at 0, 12 and 13 names.
- Unit: the two guards; `expect`'s messages for `Is` and `Holds`.
- The worked examples of `shuyi-stage-grid` and `shuyi-test` pass.

## Completion notes

*(Filled in by the session that completes the ticket.)*
