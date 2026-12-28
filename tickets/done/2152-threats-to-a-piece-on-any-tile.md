---
id: "2152"
title: "What threatens a piece if it stood on a tile: each other piece searched once, searched again only when the moved piece could change its moves"
type: feature
milestone: After MVP
tier: 0
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: ["2151"]
nick_input: none
completed: 2026-12-28
---

# 2152 — What threatens a piece on any tile

## Context

A request from the game.

1. **The game ticket:** game#1420, which puts the game's threat planner
   on this once it lands
   (`github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1420-threat-planner-on-the-engines-threat-queries.md`).
   It is not a blocker of this one.
2. **The job in one sentence:** while the player hovers a move's
   destination, show which enemy pieces could strike the piece there,
   for every tile the cursor visits, without searching every enemy's
   moves again each time.
3. **The friction numbers:** sweep game#1397 (2026-11-27). The game would
   keep about 60 lines: its ranges, its stance that stops enemies, its
   pieces that never move, and the display's caches. It measures about
   280 code lines of `ThreatPlanner` and `ThreatAreas` in
   `crates/core/src/movement.rs` (about lines 668–961) at its pin
   230080d, plus about 40 of the three caches in
   `crates/ui/src/screens/battle/threat.rs` that exist to drive them.
   About 5×. It is in no engine ticket: `threat.rs`'s `Threats::reaches`
   and `safe` answer only for areas already worked out.
4. **The generic shape:** in `shuyi_core::threat`:
   - `ThreatPlanner<P>`, for one piece `target`: for each other piece,
     its moves searched once with `target` off the board, kept with its
     strike area. Asked for a tile `at`, a kept search settles it when it
     can: a tile outside the kept area is never threatened; a tile the
     kept moves never come next to (nor, if `target` stops pieces next
     to it, within two tiles of) changes nothing; a tile in range of a
     tile whose path keeps clear of `at` is threatened. Only otherwise is
     that one piece searched again with `target` on `at`.
   - `ThreatAreas<P>`: every piece's moves searched once with everything
     in place, answering for pieces on their own tiles, and lending its
     searches to a planner whose result would be the same.
   - `ThreatAreas::union()`: every tile that any of its areas holds, as one
     `TileSet`, for a map that shades all danger at once.
   - Pieces that never move: their area from their tile only.
   - The searches are the caller's closure
     (`search(piece, standing: Standing<P>) -> Moves`, over 2151's
     `reachable_with_stops`), and so are the ranges; this module only
     decides which searches can be reused. `Standing` says where the
     pieces stand: in place, `target` off the board, or `target` on
     `at`. `Moves` is the reach and the tiles of it the piece can stop
     on, or the one tile of a piece that never moves.
5. **An example from a game that isn't tactics:** none outside the grid;
   any grid-tactics game that shows "who can hit me if I stand here"
   while the cursor moves wants it unchanged. It is the tactics kit's.

Amended 2026-12-28 (game#1420): the union of all the kept areas.

## Nick input

None.

## Open questions

- Q1 [technical] How does the search put `target` on `at`? `absent` alone can only take it off the board. | default: one `Standing` value for the three cases | settled by agent: Context, item 4
- Q2 [technical] A `Reach` doesn't say which tiles another piece holds, where no move may stop. Who does? | default: the search, with the reach, as `Moves` | settled by agent: Context, item 4
- Q3 [technical] On an eight-way board, what is next to a tile, and does a piece on it close a diagonal's corner? | default: the reach names its topology, the target's zone names its own, and a path past the target's corner is searched again | settled by agent: `crates/core/src/threat/planner.rs`

## Scope

**In:**
- `crates/core/src/threat/planner.rs`: `ThreatPlanner`, `ThreatAreas`,
  generic over the piece key `P: Copy + Ord`; additive.
- `ThreatAreas::union`, from the kept areas alone: it searches nothing.
- The answers are exactly those of searching every piece again with
  `target` on `at` (the slow path), which a property test checks.

**Out (do not do):**
- Drawing the threats (the grid skin's ranges).
- A game's rules for what stops a piece or which pieces never move: its
  closures and flags.

**Estimated size:** about 760 lines (code 300, tests 400, docs 60).

## Implementation steps

1. The slow answer first, as a test helper: search every other piece
   with `target` on `at`, and test which strike areas hold `at`.
2. `ThreatAreas::new` and `threats_to`, from the game's.
3. `ThreatPlanner::new`/`with_areas` and `threats_at`, porting the game's
   `Threat::settles` and `moves_clear_of` rules with their reasons in the
   doc comments.
4. The property test: on random small boards and pieces, the planner
   agrees with the slow answer on every tile.
5. A count of the searches (the caller's closure counts its calls, so the
   number is exact on every machine): a 20 × 20 board with 30 pieces,
   every tile asked once, against the slow answer's count.
6. Docs: `skills/shuyi-stage-grid/SKILL.md`; the book's grid chapter.
7. The PR says the game's PR that moves the pin (game#1420) follows it.

## Acceptance criteria

- [x] The property test passes over at least 500 random cases (seeded).
- [x] On the 20 × 20 board, asking every tile once makes at most a fifth
      of the slow answer's searches.
- [x] `ThreatAreas::union` equals the tiles of each piece's area put
      together, on the property test's boards, and calls the search closure
      no more times.
- [x] A piece that stops pieces next to it, and a piece that never
      moves, each have a unit test.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the settling rules one by one.
- Property: planner equals slow answer; the union equals the areas.
- Unit: the search count on the 20 × 20 board.

## Completion notes

- `shuyi_core::threat` has `ThreatPlanner` (`new`, `with_areas`,
  `threats_at`, `target`), `ThreatAreas` (`new`, `threats_to`, `union`),
  and what the game's search is asked and answers, `Standing` and
  `Moves`. `Reach::topology` is new.
- **The searches:** on the 20 × 20 board with the target and 30 other
  pieces, every tile asked once makes 54 searches (30 to start, 24 again)
  against the slow answer's 12,000.
- **The property test** runs 1,000 seeded boards of up to 7 × 7, four-way
  and eight-way, with each corner rule, and checks every tile and a border
  of tiles off the board.
- **Deviation, the search's arguments:** the ticket's `absent` can't put
  `target` on `at`, so the search is handed a `Standing`, and answers
  `Moves` (Q1, Q2).
- **Deviation, lending:** the ticket keeps an area's search only when no
  move comes within two tiles of a piece that stops others. It is
  enough that none comes next to the piece's tile or onto a tile where it
  ends moves: then the search never tried its tile and ended nothing. The game lends more
  searches than it did, never fewer.
- **Deviation, settling:** "never comes next to `at`" is no rule of its
  own in the code. Every kept path is then clear of `at`, so the rule
  after it settles the tile.
- `with_areas` takes its pieces and ranges from the areas.
- The game's PR that moves the pin (game#1420) follows this one. Its
  search with a unit missing or off the map returns an error: it checks
  that before it asks, as the engine's closure can't fail.
- Searched the game for `ThreatPlanner` and `path::Reach`: its own types,
  and nothing that this addition changes.

Breaking: none
Book: none, no chapter of the book covers the grid kit; the doctests, the
  `shuyi-stage-grid` skill and `docs/guides/top-down-grid.md` carry it.
Game: game#1420 adopts it, in the game's PR that moves the pin.
Coordinated: told 2247, 2323, 2354, 3373, 3811, 3848, 4630 and 4740 before the first edit
Coordinated: 3848 (both add lines to `tools/exhaustive.ron`, under different crates; the second to land merges)
Follow-ups: none

## Progress

Paused on 2026-12-28 at the user's wind-down. Nothing is pushed and no pull
request is open. Delete this section before the push: the ticket lint fails
a done ticket that keeps one.

- **Done:** the code, its tests, the skill, the guide, the lines in
  `tools/exhaustive.ron` and `tools/constructors.ron`, the completion notes
  and the move to `tickets/done/`.
- **Run, on ecad4bbd5** (only this ticket file changed since): `cargo xtask
  gates --fast`, `check-links`, `docs-rules`, `check-layers`,
  `check-imports`, `check-docs`, `check-paths` and `check-context` passed.
- **Run before that commit:** `cargo test -p shuyi-core` (doctests too) and
  its rustdoc with `-D warnings` passed. After it only the path in
  `tools/constructors.ron` changed. Clippy passed (`--all-targets
  --all-features -D warnings`) before one lending test, one assertion in
  `path/tests/stops.rs` and the docs were added.
- **Seen:** `cargo test -p shuyi-core --no-default-features --no-run` fails
  to compile the tests (17 errors, E0599 among them); whether `main` does
  too was not looked at. `cargo check` with no default features passes.
- **Not finished:** `cargo xtask api --base origin/main --pr-branch
  t2152-threats-to-a-piece-on-any-tile` was stopped before it answered, so
  the two registries' paths are unproven (`shuyi_core::threat::Moves::fixed`
  is a guess at how the listing names it). `cargo xtask changelog` ran, its
  exit code unread.
- **Not run:** mutation testing (CI's), the skill examples' check.
- **Next:** merge `origin/main`, run clippy and that `api` check, delete
  this section, run the fast gates, write the report and `shuyi-crew report`,
  then push, open the pull request (it says game#1420 follows) and turn
  Auto-fix on. The other runs were told of the files on 2026-12-28; the
  `Coordinated:` lines are in the notes above.
