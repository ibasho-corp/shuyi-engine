---
id: "3473"
title: "A scene names its things and their places, and answers each thing's direction and distance from the one in focus, for games of sprites as well as grids"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3473 — Things in the scene and their relations to a focus

## Context

A scene (`contract::session::Scene`) carries `text` and `data`. For a
grid game `text` is the map (`MapScene::to_text`), and an agent sees
where everything is. For a game drawn with sprites, `text` and the
frame's text show nothing of them, and `data` is the game's own state:
an agent works out "is the coin left of the player, and how far?" from
raw numbers in the game's own units.

- **Vitric's `render/describe`** answers an entity list, **ego-centric
  relations to the focal entity** (direction, distance, line of sight),
  an ASCII map and a diff since the last call, "a semantic view built
  for models".
- **bevy_mcp_harness** lists the visible entities with their boxes,
  nearest first.
- **Bevy's BRP** finds entities by name.

Which things matter is the game's (rule 4); the engine gives the shape,
the arithmetic and the answer.

A game on the short path never holds a `Scene`: it gives
`BasicTools::with_scene` (3465, done; `crates/cli/src/basic.rs`) a
function that returns `(String, D)`, and `BasicTools` builds the scene.
Snake and trails do. So a builder on `Scene` alone would not reach them.

Amended 2026-12-22 (audit): short-path games name their things through
`BasicTools`, and the grid template names its own.

## Nick input

None.

## Scope

**In:**
- **`Thing`** (`crates/cli/src/contract/session.rs`, beside `Scene`;
  ADR-0039 kind 3, `Thing::new(name, at)`): a `name` (unique in the
  scene; the game's word, `hero`, `coin-3`), `at` (a point in the
  game's own whole units: tiles or pixels, the game's choice, one unit
  for the whole scene), an optional `rect` in console pixels (where it
  is drawn, for 3468's boxes and crop), an optional `kind` (`coin`).
- **`Scene::with_things(Vec<Thing>)`** and **`Scene::with_focus(name)`**,
  and `Scene::with_units(word)` naming the unit (`tile`, `px`).
- **`BasicTools::with_things::<S>(units, fn(&S) -> (Vec<Thing>,
  Option<String>))`**: the things of the stage screen `S` and the focus's
  name, put on the scene `with_scene` makes. Given without `with_scene`
  it does nothing, and its docs say so.
- **The answer:** the scene's `things` (sorted by name), and with a
  focus, `relations`: for each other thing, `dx`, `dy` (whole units,
  `y` down), `direction` (one of eight words, `north` up, `here` when
  both are 0; the sector by integer comparison of `dx` and `dy`, no
  floats: a direction is diagonal when the smaller is at least
  `5/12` of the larger, i.e. `12 * min >= 5 * max`), `distance`
  (Chebyshev, the steps a king takes) and `manhattan`, nearest first,
  ties by name. A focus that names no thing is a limit, not an error.
- **Inputs:** the session's `scene` takes `focus` (a name) to answer
  relations from another thing than the game's, and `near` (a whole
  number) to keep only things within that `distance`.
- **The grid kit fills them:** `MapScene` gains `things_of(&self,
  name_of: impl Fn(&U) -> Option<(String, Pos)>) -> Vec<Thing>`, so a
  grid game names its units in one line; Hello, Grid's
  `tools::scene` (`examples/hello-grid/src/tools.rs`) names `hero`,
  `foe` and `goal`, focus `hero`, unit `tile`, with each tile's console
  rectangle from the stage screen's view.
- **The grid template** (`templates/shuyi-default/stages/top-down-grid`)
  names its piece and its goal, focus the piece, so every new grid game's
  scene has things. **Either order with 3762:** if 3762 is done, through
  `BasicTools::with_things`; if not, on the `Scene` its `tools::scene`
  builds, and 3762 moves it.
- **Either order with 3468:** if 3468 is done, each thing with a
  `rect` is a box (`thing`) and a `crop_to: {"thing": …}`; if not,
  nothing to do (3468 adds it).
- **From 3467 (done):** with `answer: "new"`, a scene is answered
  `scene_unchanged` when its screen, kind, text and data are the last
  one's (`Carried::take_scene` in `crates/cli/src/mcp/news.rs`).
  This ticket adds `things` and `relations` to the scene beside `data`,
  so it adds them to that comparison too, and the scene isn't answered
  unchanged when only they moved.
- **From 3723 (done):** a scene on the last one's screen and of its
  kind, whose data or text changed, is answered as `scene_patch` (RFC
  6902 changes of its data, `shuyi_cli::contract::diff::json_patch`)
  and `scene_text` (`Carried::take_scene`). This ticket patches
  `things` and `relations` as the data is, if they sit outside `data`:
  a scene whose things or relations moved is patched, not whole.
- Docs: `docs/contract.md` (*The scene's data*: things and relations),
  the `shuyi-stage-grid` and `shuyi-screen` skills (name your things),
  the book's *Tools for agents*.

**Out (do not do):**
- Line of sight: it needs the game's walls. **A follow-up ticket** is
  written in this PR for line of sight on the grid kit (`shuyi_core::grid`)
  when 2120 (parked: field of view) is unparked; it is parked too.
- Things over the live link: a new ticket when an agent attached to a
  window needs them.
- Things found by the engine without the game naming them.
- Relations between every pair (only from the focus).

**Estimated size:** about 800 lines (code 340, tests 350, docs 110).

## Implementation steps

1. Read `crates/cli/src/contract/session.rs` (`Scene`, its builders),
   `crates/ui/src/grid/scene.rs` (`MapScene`, `units`), Hello, Grid's
   `tools::scene` and `screens/stage.rs` (`view_tiles`).
2. Add `Thing`, the builders and the relations, with unit tests; then
   `BasicTools::with_things`.
3. The inputs `focus` and `near`; the schemas.
4. `MapScene::things_of`; Hello, Grid; the grid template, whose lines
   stay inside `cargo xtask template-lines --check`.
5. The parked follow-up ticket. Docs and skills. Gates.

## Acceptance criteria

- [ ] Hello, Grid from `--stage --seed 0`: `scene` answers `hero`, `foe`
      and `goal` with their tiles, and relations from `hero` whose `dx`
      and `dy` equal the data's coordinates' differences.
- [ ] After one move right, the goal's `dx` is one less (a test through
      `step`).
- [ ] The eight directions and `here` on a table of 17 offsets in a
      unit test, including (12, 5) diagonal and (12, 4) east.
- [ ] A short-path test game with sprites (`crates/cli/src/basic/tests.rs`)
      answers its things with a `rect` in console pixels and relations
      from its focus, through `BasicTools::with_things`.
- [ ] A new `shuyi new --template grid` game's `scene` answers its piece
      and its goal as things.
- [ ] `focus: "foe"` answers relations from the foe; `focus: "nobody"`
      a limit.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: directions, distances, ordering, duplicate names refused by
  `with_things` (the later one dropped with a limit).
- Integration: Hello, Grid in `examples/hello-grid/tests/it/contract.rs`.
- Snapshot: Hello, Grid's scene answer with things (insta, JSON).

## Completion notes
