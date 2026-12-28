---
id: "2182"
title: "Grid A* runs on dense arrays with a limit, the text menu lays each label out once a frame, QuestLog::update over quests in id order allocates only for a new quest, and the dead-end store keeps nothing for a refused state"
type: feature
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: ["3375"]
nick_input: none
completed:
---

# 2182 — Grid A\* on dense arrays, one layout a label, a quest update that allocates nothing, a store that keeps nothing refused

## Context

Found by the retro of PRs #838–#941 (2026-12-14), its proposed ticket
3.3. Four kits of that window do more work than their job needs, each
checked on `main` at `18d91cff`:

- **Grid A\*** (#903, ticket 2117). `find_path`
  (`crates/core/src/path/find.rs`, lines 294–370) runs the generic
  `search` (lines 110–180), which keeps a `BTreeMap<N, Node>` entry per
  tile seen and a `Vec` of every tile expanded, beside a
  `RefCell<TileSet>` of the expanded tiles (line 309). Nothing limits the
  expansions: a goal walled off floods every tile the walker can reach
  before `partial` picks the nearest. So does a goal nobody can enter
  (a click on a wall): only `from` is checked first (line 302), and one
  question to the cost function would answer it. And an eight-way step
  asks for its corners again (`step_toward`, `path/topology.rs:201`): up
  to 16 questions about 8 tiles.
  The grid's Dijkstra in the same module (`dijkstra`,
  `crates/core/src/path.rs:244`) runs on dense arrays: `Grid<Option<u32>>`
  costs and `Grid<Option<Pos>>` predecessors, 8 and 12 bytes a tile. A\*
  can't just copy them: on a 128 × 128 map that is 328 KB filled for each
  call, while a 10-tile path pays today only for the few dozen tiles it
  sees.
- **The menu's text look** (#931, ticket 3297). `paint`
  (`crates/ui/src/widgets/menu/text.rs`, lines 118–196) words every
  item's label into a new `String` each frame (`labels`, 85–87, through
  `Ctx::label`, `crates/ui/src/ctx.rs:883`, which clones a
  `Label::Text`); sizes the box from every item, shown or not
  (`size_in`, 67–82, the box's width staying put as the menu scrolls);
  then lays each shown label out again in `add_text_in`, and once more
  to place its suffix (`width(face, label, style)`, line 185). `measure`
  is a whole `layout` (`crates/ui/src/frame/text.rs:312`).
- **The quest log** (#923, ticket 2177). `QuestLog::update`
  (`crates/core/src/quest.rs`, lines 392–405) collects and sorts every
  definition into a new `Vec` each call, clones each quest's id for
  `entry` even when the log has it, and `Entry::update` (417–443) walks
  `firsts` (408–414, quadratic in a quest's objectives) twice for each
  active quest.
- **The dead-end store** (#901, ticket 2171). `Store::keep`
  (`crates/core/src/search.rs`, lines 368–398) takes
  `self.seen.entry(hash).or_default()` (377) before it checks the state
  limit (385–386), so each state refused at the limit leaves an empty
  `Vec` under its hash. In `check_no_dead_ends` the search goes on after
  a refusal (`Graph::keep`, 699), so `seen` grows past
  `Limits::states`, against the module's word that the limit "bounds its
  memory too" (lines 26 and 120).

None of these changes a result: same paths, same pixels, same events,
same verdicts. 3375 measures each kit first (its `kit-path-partial`,
`kit-text-menu` and `kit-quest-update` scenarios), so this ticket's gain
is a number, and this ticket sets the budget of any of those 3375 left
ungated.

The game is not touched: its pin (`shuyi-engine.rev`, `670e4f93`, of
2026-12-12) predates all four kits.

**Either order with 2196:** if 2196 is done, `Store` buckets with its fast hash; keep `Store::keep`'s bound on refused states over it; if not, 2196 swaps the hash under this ticket's bound.

**Either order with 2198:** if 2198 is done, `dijkstra` runs on its bucket queue, beside the dense A* here; if not, 2198 leaves A* alone.

**Either order with 4343** (a rule for each step): if 4343 is done, the dense A* asks its rule with both ends of the step, the corners' four answers belong to the tile expanded, and "a goal nobody can enter" is asked of no single tile, so only `find_path`'s own form ends early; if not, nothing to do (4343 gives the dense A* the rule).

Amended 2026-12-22 (audit): a goal nobody can enter is answered at once,
corners are asked once, a short path on a big map must not get slower, and a
text run searches its font once a glyph.

## Nick input

None.

## Scope

**In:**
- **`find_path` on dense arrays.** A private A\* over the grid's tiles
  in `path/find.rs`: a `Vec<u32>` of costs, a `Vec<u8>` of the direction
  each tile was entered by (0: not seen), both made zeroed, and a
  `TileSet` of the expanded ones, about 5 bytes a tile; the queue a
  `BinaryHeap` of `(f, h, y, x)`, which is the order `RowMajor` gives
  today, so every path is the one found today (the module docs'
  *A\** rules stay word for word). The generic `search` and `Found`
  stay as they are, public, for other node types.
- **Short paths on big maps don't pay for the map.** Time a 10-tile path
  on an open 256 × 256 map against today's body. If the dense search is
  slower there, start with today's sparse one and begin again on the
  arrays past a number of expansions, picked by that measurement. The
  path is the same either way.
- **A goal nobody can enter.** After the check of `from`: with `partial`
  off and `from != to`, a `to` off the grid or whose cost is `None` gives
  `None` at once. With `partial` on, nothing changes.
- **Corners asked once.** The dense A\* asks about the four straight
  tiles once per expanded tile, and its diagonals read those answers.
  `dijkstra` is left alone.
- **A limit.** `PathOptions` gains `max_expanded: Option<u32>`, `None`
  in `DEFAULT`, and `with_max_expanded(u32)`. The search stops after
  that many tiles are expanded. Then, as for a goal out of reach, it
  gives the path to the expanded tile nearest the goal with `partial`
  on, and `None` with it off. `TilePath` gains `limited: bool`: the
  limit stopped it before it could tell whether the goal was in reach
  (it expanded `max_expanded` tiles, none of them the goal, with tiles
  still queued); a goal reached on the last allowed expansion, or a
  queue that ran dry, is not limited. The nearest expanded tile is
  picked by today's rule (`min_by_key` of distance, cost, tile,
  `find.rs` 352–356).
  Both types are `#[non_exhaustive]`, so the fields are additive
  (ADR-0039). The module docs' *Partial paths* say what the limit does.
- **The text menu lays each label out once.** In `menu/text.rs`:
  - an item shown is laid out once a frame: its layout sizes the box,
    places its suffix and is drawn. `GlyphBuffer` (`frame/glyph_buffer/runs.rs`,
    `add_text_in` at 138) gains the way to draw a layout already made
    (`add_layout_in`, beside `add_text_in`, which calls it);
  - an item not shown is measured for the box's width with a width-only
    pass that builds no `TextLayout`: a `text::line_width(face, text,
    style)` in `frame/text.rs` that sums advances and kerning as
    `layout` does for one line, equal to `measure(..).w` for a run of
    `max_lines: Some(1)`;
  - a label that is `Label::Text` is borrowed, not cloned: the look
    words labels through a private `Cow<str>`, `Ctx::label` unchanged.
  The pixels don't change: every snapshot of `menu/text/` passes as it
  is.
- **A text run finds each glyph in its font once.** Today a drawn glyph of
  a wrapped run takes 6 searches of the font's `BTreeMap` (read from the
  code): `shaped` does `contains_key` and `get`
  (`crates/ui/src/frame/text.rs:185`, `194`), `wrap`'s fit test and its
  `width` closure each do one (`377`, `359`), the placing loop one
  (`274`), and `add_text_in` one (`frame/glyph_buffer/runs.rs:190`). An
  unwrapped run takes 5. Give `ProportionalFont`
  (`crates/assets/src/font/proportional.rs`) one method that returns the
  `GlyphRef` and the `&Glyph` from a single search, and keep the glyphs in
  a private list beside the shaped ones, not in the public `ShapedGlyph`
  (it is `Copy`, `Eq` and `Hash`). `line_width` uses the same lookup.
  Expected gain: about 5 to 8 us of the 66 us that a 434-character
  outlined run took after 4121 on a 6-glyph font (estimated from 4121's
  own before and after). First measure a third case with a font of about
  3,000 glyphs in `crates/ui/tests/it/text_speed.rs`, and drop this part if
  it gains under 10 % there.
- **`QuestLog::update` allocates only for a new quest.** When `defs` is
  in strictly increasing id order (checked in one pass), it is read as
  it is, with no sorted copy; otherwise as today. The log's entry is
  found by `get_mut`, and the id cloned only for an entry it lacks.
  `Entry::update` walks the objectives read (`firsts`) once a call, not
  twice. The doc of `update` says that defs in id order cost no copy.
  Events stay as they are, in the same order.
- **The store keeps nothing for a refused state.** `Store::keep` looks
  the hash up first and inserts under it only when it keeps the state.
  So `seen` holds at most `Limits::states` hashes, which a test checks
  through `check_no_dead_ends` on a game wider than its limit.
- **Warm-call heap tests**, as `crates/sound/tests/mix_alloc.rs` does
  (`shuyi-alloc-count` with `global` as a dev-dependency, debug builds
  only, this thread's calls): see *Acceptance*.
- **The bench budgets.** Each of 3375's `kit-path-partial`,
  `kit-text-menu` and `kit-quest-update` scenarios that 3375 left
  without `budget` gets the share 3375's table gives it, on its idle
  baseline; `kit-path-partial` also sets `max_expanded: 1024` in its
  toy stage (`crates/cli/src/toy.rs`). The PR gives each scenario's
  number before and after.

**Out (do not do):**
- a scratch kept between `find_path` calls (no ticket plans one), cheaper
  small reaches (2199 does it), and a dense form of the generic `search`;
- the glyph look of the menu (`menu/glyph.rs`), and caching a box's
  width between frames;
- changing `QuestLog::update`'s signature (3824's Out line keeps the
  slice), or sorting a game's quests for it;
- a test that reads a text variable: `Expr::eval` clones its value
  (`crates/core/src/story/expr.rs`, lines 159–160), which stays;
- the ECS world's hash: 2181.

**Estimated size:** about 1,600 lines (code 600, tests 830, docs 170).

**Split:** past 900 lines, split off the text menu (steps 4 and 5) and
then the quest log (step 6), each with its heap test and its bench
budget, into new tickets. The four kits share no code, so the estimate
says to do that before writing any: this ticket then keeps A\* and the
store.

## Implementation steps

1. Read `path.rs`'s module docs (*A\**, *Partial paths*), `find.rs`,
   `dijkstra` in `path.rs`, and `path/tests.rs`.
2. Move today's `find_path` body into `path/tests.rs` as the oracle;
   write the dense A\*, the early `None`, the shared corners and the
   limit; a property test holds the two equal on random grids. Time the
   short path. `each_tile_is_asked_about_once` (`path/tests/find.rs:234`)
   compares the exact tiles asked: `find_path` now asks about the goal
   first.
3. Fix `Store::keep` and test it.
4. Add `text::line_width` with its property test against `measure`, and
   `GlyphBuffer::add_layout_in`. Time the large-font case, then add the
   one-search glyph method if it pays.
5. Rework `menu/text.rs`'s `size_in` and `paint` to lay out each shown
   item once; the snapshots stay. Count the glyph searches of one run.
6. Rework `QuestLog::update` and `Entry::update`.
7. Write the heap tests; set the bench budgets 3375 left; record the
   numbers.

## Acceptance criteria

- [ ] On random grids (sizes up to 24 × 24, random costs and walls,
      both topologies, `partial` on and off, any start and goal),
      `find_path` gives the same `TilePath` (tiles, cost, reached) as
      the oracle (today's body), over 1,000 cases.
- [ ] A 128 × 128 map with the goal walled off and `max_expanded:
      Some(1024)` expands 1,024 tiles, gives a `partial` path with
      `limited: true`, and `None` with `partial` off; with `max_expanded:
      None` it gives today's path with `limited: false`.
- [ ] A goal on a wall in an open 128 × 128 map, `partial` off, asks the
      cost function once. On `Square8` with `BothOpen`, a search asks it
      at most 8 times per expanded tile, and once more for the goal.
- [ ] A 10-tile path on an open 256 × 256 map takes no longer than the
      oracle's (a timed test loop, median of 1,000); both numbers are in
      the completion notes.
- [ ] A `find_path` corner to corner on an open 128 × 128 map makes at
      most 64 heap calls, a number that doesn't follow the tiles
      expanded (today: at least one a tile, for its `BTreeMap` entry).
- [ ] `text::line_width` equals `measure(..).w` for one-line runs over
      random strings, spaces and glyphs the font lacks included, in the
      tests' font (`frame::text::test_font`) (property test).
- [ ] **Guard:** a test-only counter shows one glyph search per character
      of a run laid out and drawn (the counter must be visible to the test
      that reads it; a `cfg(test)` one in `shuyi-assets` isn't seen by
      `shuyi-ui`'s tests). Or the notes give the large-font timing that
      showed under 10 % and this part was dropped.
- [ ] A warm paint of a 40-item menu of plain-text labels showing 8
      makes as many heap calls as one of 8 items, and the text look's
      snapshots are unchanged.
- [ ] A warm `QuestLog::update` over 64 quests in id order, their tests
      over number and flag variables, whose story hasn't changed makes no
      heap call; one that starts a new quest
      makes calls only for its entry and its event; the events of every
      existing test are unchanged.
- [ ] `check_no_dead_ends` on a game with more states than its limit
      leaves `seen.len() <= Limits::states` (a unit test inside
      `search.rs`).
- [ ] 3375's three scenarios are gated at their shares and pass.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Property: dense A\* against the oracle; `line_width` against
  `measure`.
- Unit: the limit's three cases; the store's `seen` bound; quest events
  unchanged.
- Integration: the three heap tests (debug only); the menu snapshots.

## Completion notes

*(Filled in by the session that completes the ticket: a `Behaviour:`
line for nothing a game sees, since results don't change, or say so.)*
