---
id: "3858"
title: "A `.map` draws its pieces in the rows: one character can stand for a terrain and a feature, and a map answers where its hero, goal and boxes are"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/assets/src/grid_map.rs", "crates/assets/src/grid_map/write.rs", "templates/shuyi-default/stages/top-down-grid", "skills/shuyi-stage-grid"]
---

# 3858 — A `.map` draws its pieces in the rows

## Context

Found by the audit of 2026-12-22, by reading the code.

A `.map` file draws its terrain and hides its pieces. The header's `legend`
maps a character to a terrain only, and `features` is keyed by coordinates
(`Header`, `crates/assets/src/grid_map.rs:355`). Level 5 of the book's box
pusher (`site/tutorial/10-ship/crates/game/files/levels/5.map`):

```text
legend: { '.': "floor", '#': "wall", 'o': "target" },
features: { (4, 5): Start, (2, 2): Box, (6, 2): Box, (2, 4): Box },
---
#########
#o..#..o#
```

The picture shows neither the player nor a box. The author counts rows and
columns for each piece, and a row added at the top moves every pair.
Counting columns is what an agent does badly, and a level in a diff can't
be read without the header beside it.

The repository's own authors go round the format. Four test files each
hand-write a function that turns a drawing (`@`, `&`, digits) into
coordinates and parses the result: the grid template's rules
(`crates/rules/src/lib.rs:300`) and stage tests (`tests/stage.rs`), Snake's
and Trails' rules tests.

A smaller fault is in the same code:

- Each game's constructor writes the same search: every tile of one
  terrain, exactly one; every feature of one kind, exactly one. The
  template's `Stage::new` (145-179) and Hello, Grid's are nearly the same
  lines. `GridMap` has no question to ask of its content.

No open or done ticket and no ADR covers it.

## Nick input

None.

## Scope

**In:**
- **An optional header field `pieces`**:
  `pieces: { '@': (on: "floor", is: Hero), '*': (on: "target", is: Box) }`.
  - `on` is a terrain id that the legend also has, so the tile still has a
    character once the piece leaves. An id the legend lacks is an error at
    the piece's line.
  - A tile with such a character gets the terrain and the feature.
    `GridMap::tiles` and `features` come out as they do today, so no game's
    rules change.
  - Errors, each with line and column: a character in both `legend` and
    `pieces`; a tile that has a piece and a `features` entry too; a piece
    whose feature has a problem (`MapFeature::problem`), once, at its line
    in the header.
  - `features` by coordinates stays, for one-off values
    (`Sign("Turn back")`).
- **Either order with 3862** (a map header's problems placed from the
  parsed tree, a feature's among them): if 3862 is done, a piece's errors
  take their place from its `Spans`; if not, from a search shared with
  `prop_position`, which 3862 replaces.
- **Either order with 3861** (one error for each character the legend
  lacks): if 3861 is done, its error lists the pieces' characters beside
  the legend's; if not, nothing to do (3861 lists them).
- **`write_back` keeps the drawing.** The piece table stays out of
  `GridMap` (a baked map must equal its text form, and `write_back` checks
  `read != *map`), so `write_back` reads it from the source's header.
  - A tile keeps its piece character while the new map has that terrain and
    that feature there.
  - A feature that moved to a tile whose terrain and feature match a
    piece's is written as that character. Any other new feature goes into
    `features`.
  - A tile whose piece left gets the legend's character for its terrain.
- **`print` writes coordinates**, as today: it has no source to read the
  drawing from.
- **Questions on `GridMap<T, F>`**: `tiles_of(&T)` and `features_of(&F)`,
  iterators of `Pos` in the map's order, and `one_tile(&T)` and
  `one_feature(&F)`, which give the one `Pos` or `NotOne { places }`. The
  game names the thing in its own message. `NotOne` is `#[non_exhaustive]`
  (ADR-0039).
- **Moved onto it:** the template's `stage.map`, its `Stage::new` and its
  two test builders, Snake's and Trails' maps and builders, and the
  `shuyi-stage-grid` skill with its worked example.
- An ADR (`write-adr`): a map's character may stand for a terrain and a
  feature. `docs/formats.md`, the book's page on maps.

**Out (do not do):**
- The line of a `features` entry's problem (3862 does it), and the code of
  a feature off the map (3861 does it).
- Refusing a place written twice in `features` (3857 does it, for a key
  twice in any RON map).
- Codes for `Stage::new`'s problems in `check`: 2773.
- Importing Tiled and LDtk maps: 2274.
- `props` drawn by a character.
- Hello, Grid's map, if its chapter shows the header as it is.

**Estimated size:** about 1,200 lines (code 420, tests 450, template,
examples and docs 330).

**Split:** past 1,000 lines, split off the box pusher's levels in the
book's steps into a new ticket: they are 24 files in nine steps, whose
chapters show them.

## Implementation steps

1. `Header` gains `pieces: BTreeMap<char, Piece<F>>` (`#[serde(default)]`,
   left out when empty), `Piece { on: String, is: F }`, private.
2. `parse` has no `F: Clone`, and adding that bound would break games. One
   piece can stand on many tiles, so make each tile's own `F` by writing it
   as RON and reading it back (`F: Serialize + DeserializeOwned` is already
   there). Check that it equals the first in a debug assertion only where
   `F: PartialEq` is at hand, which is in `write_back`.
3. `Rows::parse` takes the piece table and pushes `(Pos, char)` for each
   tile it finds one on. `parse` then builds the features and reports a
   tile that has two.
4. The place of a piece's error, as the clause on 3862 says.
5. `write.rs`: read the source's piece table once, split the old features
   into drawn and written, and give `write_tiles` and `write_features` each
   their half. Then the final read-back proves it, as today.
6. The questions, then the template, the examples, the skill and the docs.
   Bless `plans.golden` (`SHUYI_BLESS=1 cargo test -p shuyi-cli --lib
   template`).
7. The fuzz registry's seeds (`crates/assets/src/fuzz.rs`) and the golden
   table get a map with pieces (ADR-0172, `docs/formats.md`).

## Acceptance criteria

- [ ] A drawn map and its twin with coordinates parse to equal tiles and
      features.
- [ ] Each error in the Scope names its line and column (one test each).
- [ ] `write_back` with nothing changed gives the source back byte for
      byte. With a piece moved to a tile of the same terrain, only the two
      characters differ. With it moved to another terrain, the feature is
      kept, by another piece's character or in `features`.
- [ ] A map with no `pieces` parses, writes back and bakes as before: every
      golden value of the map format is unchanged.
- [ ] The template's, Snake's and Trails' tests build their maps by a plain
      parse of a drawing. The code that turned a drawing into coordinates
      is gone from all four; a helper that only adds the header may stay.
- [ ] The state hashes of the shipped maps are the same before and after.
- [ ] `cargo xtask template-lines --check` passes with the grid's count
      lower than today's.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each error; the questions with none, one and two found.
- Property: for a random map and piece table, drawn and written forms
  parse equal; `write_back` of a random change reads back as the changed
  map.
- Snapshot / integration: the golden table row on wasm32 (CI's
  `determinism` job), and CI's `templates` and `skills` jobs.

## Completion notes

*(Filled in by the session that completes the ticket.)*
