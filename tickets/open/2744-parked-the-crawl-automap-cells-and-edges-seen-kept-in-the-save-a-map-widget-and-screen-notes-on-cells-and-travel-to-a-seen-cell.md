---
id: "2744"
title: "The crawl automap: cells and edges seen kept in the save, a map widget and screen, notes on cells, and travel to a seen cell"
type: feature
milestone: "Engine: dungeon crawlers"
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: ["2742"]
nick_input: none
completed:
---

# 2744 — The crawl automap and travel

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`: "our next example game I want is a MUD type game, but first person and with graphics"): delve (3601–3609) needs it, after trails. It is tier 2 (`docs/decisions.md`, 2026-11-28, *the tiers*).

## Context

[ADR-0033](../../docs/adr/0033-dungeon-crawlers-a-labyrinth-of-cells-and-walls-a-view-as-plain-data-skins-from-lines-to-3d-and-a-party-of-any-size.md)
§6. Modern crawlers draw the map as the party walks; Wizardry hid it
behind a spell; Daphne lets the player mark a spot and walk there. The
game picks which (it opens the map screen, or doesn't).

It builds on 2742 (the view, which says what was seen) and 2741 (the
explorer). Paths use `shuyi_core::path::search` (2117, done), which is
generic over the node and takes a neighbour function, so walls between
cells are that function's to read.

**An edge looks different from its two sides.** 2741 keeps one edge
between two cells, and 2742 shows a one-way edge as a wall from its
closed side and a door from the other. So the automap keeps which side
of an edge was seen, and draws what that side showed. With one bit an
edge, a player who passed the closed side would find a one-way arrow on
the map, which the view hid.

**Who uses it** (ADR-0033 §17's bar for engine work): crawler RPGs and labyrinth puzzle games; travel and `frontier` also serve the explorer bot (2755). A game that hides the map (Wizardry's spell) simply doesn't open the screen.

**The map screen's cursor** walks the floor grid as the tactics map's
cursor walks its map: the grid kit's `shuyi_ui::grid::Cursor` (one cell
a step, never off the map), or one of its own if that one doesn't fit.

**Either order with 2743:** if 2743 is done, the widget and the map
screen go behind its `draw` feature, which already pulls in
`shuyi-ui`, and travel sends its next command when a step's motion
ends (each frame when `motion_ms` is 0). If not, make `draw` pull in
`shuyi-ui` here, with its line in `tools/layers.ron`, and send one
command a frame; 2743 makes travel wait for its motion when it lands.

**Either order with 2336:** if 2336 is done, `MapWidget` draws walls,
doors, one-way arrows and the explorer's arrow with its line shapes; if
not, with glyph cells and Overlay rectangles, and nothing is left for
2336.

Amended 2026-12-22 (audit): the seen set records each side of an edge and stands beside the explorer, and `route` uses the search that exists.

## Nick input

None.

## Scope

**In:**
- **What was seen**, in `shuyi_crawl::seen`:
  - `Seen { cells: per floor a bit grid, sides: per floor a bit per cell
    and facing, walked: per floor a bit grid }`. An edge between two
    cells so has two bits, one for each side it was seen from;
  - `Seen::mark(&mut self, explorer: &Explorer, view: &CrawlView)` marks
    every slot of the view and the sides of the edges it showed as seen,
    and the explorer's cell as walked. `Seen::forget(floor)` clears a
    floor;
  - **it stands beside the explorer, not in it:** `CrawlRules` (2741)
    holds an `Explorer` and a `Seen`, and marks after each command that
    moves or turns, so it is in the hash and the save. `explore::apply`
    marks nothing: a game with rules of its own calls `mark` for whoever
    saw the view, as a game with one `Seen` per character and one
    `Explorer` per party does. A short ADR (the `write-adr` skill)
    amends ADR-0033 §6, which keeps it in the explorer;
  - `seen_edge(map, explorer, seen, pos, facing) -> Option<SeenEdge>`:
    how the edge looks from that side now, by the one function 2742
    writes for it, or `None` when that side wasn't seen. A found secret
    is a door, an unfound one a wall. The widget and `route` ask it and
    never read `EdgeKind`;
  - `Seen` serialises compactly (bits, run-length), with a test that a
    50×50 floor fully seen stays under 1 KiB.
- **Notes**: `Notes { by cell: (mark: u8, text: String) }` per floor,
  the player's own. Commands `Note(pos, mark, text)` and `Unnote(pos)`
  in the explorer's rules, so they replay and save. A note's text is
  free, so `legal_commands` lists neither, and its doc says so (2741's
  property allows a kind the doc names).
- **Paths through edges**: `shuyi_crawl::travel::route(map, explorer,
  seen, goal) -> Option<Vec<CrawlCommand>>`: a path over seen cells and
  the edges `seen_edge` shows as open or as a door the explorer can
  pass, as the turns and forward steps that walk it. It calls
  `shuyi_core::path::search` with `(Pos, Facing)` as the node, each turn
  and each step costing one command. `search` takes one goal node, so
  the node is an enum with a last `Goal`, reached at no cost from the
  goal cell at any facing.
- **Travel**: `Travel` in `shuyi_crawl::travel` holds a route and gives
  the next command; the stage sends one command a frame, or one per
  step's motion (the clause on 2743 says which), and drops the route
  when an event other than `Moved`/`Turned` comes back (a spinner, an
  encounter, a message), or when a command is refused. Travel is never
  a command of its own, so a record of a run stays plain steps.
- **The widget** (behind `draw`): `MapWidget` paints a floor's seen
  cells and edges into a rectangle as glyph cells and Overlay
  rectangles (a grid map's walls run straight across or down), at a
  scale of whole pixels per cell: walls, doors, one-way arrows,
  specials met (stairs, a teleporter's mark), notes' marks, the
  explorer's arrow; unseen cells blank. Colours by palette role.
- **The map screen**: a screen with a cursor on the map (the grid
  kit's map cursor, or one of its own, on the floor grid), the
  floor list, the note under the cursor, actions to add a note and to
  travel to the cursor. Actions only (`input-actions` skill). It pops
  with `Travel` or nothing (ADR-0018).
- **A corner map**: the same widget at a small scale around the
  explorer, for a stage to draw beside the view.
- **Settings** in `crawl.ron`: `map: always | never` for the corner map,
  the cell scale.
- **A search for the bot**: `frontier(map, explorer, seen) -> Vec<Pos>`, the
  seen cells beside unseen ones that a route reaches, nearest first.
  2755's explorer bot uses it; travel to the nearest is an "auto-explore"
  a game may offer.

**Out (do not do):**
- what opens the map (a spell, an item, always): the game's;
- map pictures beyond lines and glyphs;
- field of view for top-down games (2120);
- the explorer bot (2755);
- 2354's `GridCursor` for the map's cursor: it moves over a
  widget's rows, and a map cursor walks a map (2354's Out says so of
  the tactics map's).

**Estimated size:** about 1,300 lines (code 650, tests 500, docs 150).

**Split:** past 1,000 lines, split off travel to a seen cell (`Travel` and the search through edges) and the bot's `frontier` into a new ticket that 2755 then also waits for.

## Implementation steps

1. `Seen`, marking from the view, `seen_edge`, its compact form and
   tests; the ADR.
2. Notes and their commands.
3. `route` over `shuyi_core::path::search`; `Travel`; `frontier`.
4. `MapWidget`, the corner map, the map screen.
5. Snapshots.

## Acceptance criteria

- [ ] Walking a test floor's corridor marks exactly the cells and the
      sides of edges the views showed (a snapshot of `Seen` as text).
- [ ] A one-way edge seen only from its closed side is a wall in the
      map widget's scene, and `route` doesn't cross it from either side.
      Once it is seen from the open side, the map shows the way and
      `route` takes it. An unfound secret edge is a wall.
- [ ] Two `Seen` sets marked from one explorer's views stay apart, and
      `forget` clears one floor of one of them.
- [ ] `route` never crosses an unseen cell or side, never passes a wall,
      and takes as few commands as a breadth-first reference in the
      tests (property tests over random maps), and returns `None` when
      no seen way exists.
- [ ] Travel stops at a spinner and at an encounter mark (tests).
- [ ] The map screen pops with a travel to the cursor's cell (a Harness
      test).
- [ ] `frame-png` snapshots of the map screen and the corner map.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: marking; notes; `route`; `frontier`; `Seen`'s size.
- Property: routes are legal walks over seen cells.
- Integration: a Harness test of the map screen and of travel.
- Snapshot: the widget and screen.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
