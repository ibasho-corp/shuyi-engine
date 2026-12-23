---
id: "2741"
title: "The shuyi-crawl module: a labyrinth of cells and walls, specials as data, moves as turn rules, and the crawl-ron format"
type: feature
milestone: "Engine: dungeon crawlers"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: xhigh
status: todo
blocked_by: ["2003", "2116", "2618", "2790"]
nick_input: none
completed:
---

# 2741 — The shuyi-crawl module: a labyrinth of cells and walls

> **Waits for trails online** (Nick, 2026-12-21, `docs/decisions.md`, D-2026-12-21.7): delve pauses until trails, the small online game, runs on a real server (2618) and is played from its title screen (2790).

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`: "our next example game I want is a MUD type game, but first person and with graphics"): delve (3601–3609) needs it, after trails. It is tier 2 (`docs/decisions.md`, 2026-11-28, *the tiers*).

## Context

Nick, 2026-10-22 (`docs/decisions.md`): first-person dungeon crawlers
in the style of Wizardry and Wizardry Variants Daphne, a party of one
most of all, any size allowed.
[ADR-0033](../../docs/adr/0033-dungeon-crawlers-a-labyrinth-of-cells-and-walls-a-view-as-plain-data-skins-from-lines-to-3d-and-a-party-of-any-size.md)
sets the design. This ticket is its §1 (the module), §2 (the map) and
§3 (moving).

What it builds on:

- **The grid kit**: `shuyi_core::grid` (`Pos`, `Dir`, `Grid<T>`). A
  crawl floor is a `Grid<Cell>` plus its edges.
- **Turn rules** (ADR-0003 §2, `shuyi_core::turn::TurnRules`) and the
  seeded RNG (`shuyi_core::rng::SimRng`).
- **Formats are plugins** ([ADR-0007](../../docs/adr/0007-formats-are-plugins-standard-files-always-optimized-ones-optional.md),
  [ADR-0019](../../docs/adr/0019-the-format-registry-kinds-are-types-a-format-reads-one-file.md)):
  every new file kind is a `Format`, never panics, and is deterministic.
  Its determinism fixture is a row in a golden table (2116's
  `shuyi_assets::golden`).
- **Module duties** ([ADR-0009](../../docs/adr/0009-modules-a-small-default-engine-and-opt-in-crates.md)
  §3–§4), the catalog and the `shuyi` crate (2003), and the layers
  file ([ADR-0032](../../docs/adr/0032-the-layers-as-data-checked-over-cargo-metadata-a-float-ban-in-the-simulations-and-a-new-games-rules-crate-kept-pure.md)).

This ticket writes the `crawl-ron` writer (`Encode`) and its round-trip
test (read, write, read gives the same map and the same text).

**Either order with 2750:** if 2750 is done, an ability reaches the
explorer as its `AbilityEvent::ExplorerEffect { name, steps }`, which
the game adds to `effects`: name `light`, `float` and `compass` as its
docs do. If not, nothing to do (2750 uses the names given here).

The view is 2742, the 2D skins 2743, the automap 2744, the 3D skin 2753,
the example 2754, the explorer bot 2755. The party, battles and items
are `shuyi-rpg` (2745–2752).

**Who uses it** (ADR-0033 §17's bar for engine work): first-person crawler RPGs (Wizardry, Etrian Odyssey, Labyrinth of Refrain), first-person labyrinth puzzle games with no fights, and escape-room and horror games that step through rooms on a grid. A real-time crawler later reuses the map (ADR-0033, *Consequences*).

**Who owns the map matters.** `shuyi_core::history::History` keeps and
serializes its first state, `History::replay` clones the state before
every command, and the bots clone it for their playouts. The map never
changes: opened doors, found secrets and done events are the
explorer's. An owned 50 × 50 floor (2,500 cells and 5,100 edges, at 30
to 50 bytes each: an estimate) would be about 0.2 to 0.4 MB in every
clone and every save. So the rules share it.

Amended 2026-12-22 (audit): the rules share the map and save only its
hash, `legal_commands` says what it leaves out, the `building` status is
there already, and the `crawl-ron` writer is this ticket's.

## Nick input

None.

## Scope

**In:**
- **The crate** `crates/crawl` (`shuyi-crawl`), with ADR-0009 §4's
  duties:
  - it depends on `shuyi-core` and `shuyi-assets` only. Empty `draw`
    and `3d` features are filled by 2743 and 2753, so a headless tool
    uses the rules without drawing;
  - metadata: `concern`/`answer` pairs `kind`/`dungeon-crawler` and
    `perspective`/`first-person grid`; `serves` the first-person grid
    perspective; `alternatives` empty; `works_with` empty for now;
  - its line in `tools/layers.ron` (pure: no devices, no floats);
  - the `crawl` feature of the `shuyi` crate, and the catalog row in
    `docs/modules.md` set to building with tickets 2741–2744, 2753–2755;
  - in `docs/modules.ron`: the `dungeon-crawler` answer of `kind` and
    the `first-person grid` answer of the Perspective concern, from
    parked to building (`shuyi_cli::catalog::Status::Building` exists);
  - the README's first two sections in ADR-0009 §4's order. 2754
    finishes it;
  - the `shuyi-crawl` skill. **From 1134 (done):** a short skill,
    `skills/shuyi-crawl/SKILL.md`, in the pack's form, saying what this
    ticket built and what the rest of the module adds. It has no worked
    example yet, so its `metadata` has `waits_for: "2753 2754 2755"`:
    2754 adds the worked example, and 2753 and 2755 each add their
    section; each drops its id. It is a module's skill: `shuyi add
    crawl` copies it into a game.
- **The marker** `FirstPersonGrid` in `shuyi_crawl::perspective`,
  implementing `shuyi_core::perspective::Perspective` (ADR-0009 §3;
  2184 wrote the trait): a unit struct with `NAME` its catalog id,
  `first-person-grid`. It implements `Perspective` alone, not the 2D
  trait `Perspective2d`.
- **The map** in `shuyi_crawl::map`:
  - `Facing`: the four ways (`Copy` and `Ord`: 2744 searches over it),
    with `left()`, `right()`, `back()`, and
    `to_dir()`/`from_dir()` to the grid kit's `Dir` (north is `Dir::Up`);
  - `EdgeKind::{Open, Wall, Door { lock: Option<KeyId> }, Secret { lock:
    Option<KeyId> }, OneWay(Facing)}`, and `Edge { kind, look: u16 }`.
    `KeyId` is a string id the game checks;
  - `Cell { look: u16, area: AreaId, specials: Vec<Special> }`;
  - `Special::{Spinner, TurnTo(Facing), Teleport { floor, pos, facing },
    Chute, Stairs { to: Vec<(FloorId, Pos)> }, Pit, Dark, Zone(ZoneId),
    Message { text: TextKey, once: bool }, Event(EventId),
    Encounter(MarkId)}`;
  - `Floor { id, cells: Grid<Cell>, edges }`: the edges between cells
    and around the border, stored as a horizontal and a vertical grid of
    `Edge`. `floor.edge(pos, facing) -> Edge` reads the edge on that side
    of a cell; the edge between two cells is one value, seen from both;
  - `CrawlMap { floors }`, built by `CrawlMap::build(...) -> Result<Self,
    Vec<ContentError>>`, which checks every teleport and stairs target
    exists and is inside its floor;
  - `hash()` over stable bytes for each type. `CrawlMap::build` works
    the map's out and keeps it, so asking costs nothing.
- **The format** `*.crawl.ron`, asset kind `CrawlMap`, format
  `crawl-ron`:
  - per floor: `id`, `layout` (a multi-line string as ADR-0033 §2
    draws it), `legend` (a map from a two-character cell code to its
    specials and area), and optional `looks` (a map from a cell code or
    an edge character to a look index; default look 0);
  - the layout's grammar: corners `+`; horizontal edges two characters
    (`--` wall, two spaces open, `dd` door, `ss` secret, `^^` or `vv`
    one-way toward that side); vertical edges one character (`|`, space,
    `d`, `s`, `>`, `<`); a cell's two inside characters a legend code,
    or two spaces for a plain cell. A locked door names its key in the
    legend of a cell beside it (`lock: "east": "iron-key"`);
  - errors name the file, the line and the column: a ragged row, a
    missing corner, an unknown code, an edge character in the wrong
    place, a teleport out of bounds;
  - `deny_unknown_fields`; a fuzz-style test (random bytes and random
    layouts never panic); a determinism fixture as a row of
    `crates/crawl/tests/golden/formats.ron` (2116);
  - registered by the module's `register(&mut Formats)`;
  - a writer (`Encode`), with the round-trip test;
  - a page `docs/formats/crawl.md` (or a section of `docs/formats.md`,
    where the docs map says format pages go) with the grammar and one
    small map.
- **The explorer** in `shuyi_crawl::explore`:
  - `Explorer { floor, pos, facing, effects: Vec<(EffectId, u32)>,
    steps: u64, opened: BTreeSet<EdgeRef>, found: BTreeSet<EdgeRef>,
    flags: BTreeSet<EventId> }` (the steps an effect lasts, doors
    opened, secrets found, one-time messages and events done). The seen
    set is 2744's, kept beside the explorer;
  - effects the module knows: `light` (2742 reads it), `float` (pits
    and chutes do nothing), `compass` (a flag the skin shows); a game's
    own by name;
  - a text dump, one fact per line, and `hash()`.
- **`CrawlRules: TurnRules`** in `shuyi_crawl::rules`, over a shared
  map, an explorer and a `SimRng`:
  - **the map is shared:** `SharedMap`, a handle over
    `alloc::sync::Arc<CrawlMap>`, or `alloc::rc::Rc` on a target
    without pointer atomics (`target_has_atomic = "ptr"`). Cloning the
    rules clones the handle;
  - **a save holds the map's hash, never the map:** `Serialize` and
    `Deserialize` are written by hand for it. A loaded run has no map
    and refuses every command (`CrawlError::NoMap`) before the game
    gives it back with `attach_map(SharedMap) -> Result<(),
    CrawlError>`, which refuses a map with another hash
    (`CrawlError::OtherMap`). A loaded history gets it through
    `History::initial_mut`, which exists for what a save leaves out;
  - commands `Forward`, `Back`, `StrafeLeft`, `StrafeRight`,
    `TurnLeft`, `TurnRight`, `TurnAround`, `Open`, `Search`,
    `Take(index)` (a stairs or elevator choice), `Wait`;
  - `check` refuses a step through a wall, a closed door, an unfound
    secret or a one-way edge against its way (`CrawlError::Blocked`),
    `Open` with no door in front or a lock the game says is shut (a
    `CrawlHooks::has_key(&KeyId) -> bool`), `Take` with no stairs or out
    of range. An error changes nothing;
  - `apply` returns `CrawlEvent`s: `Moved`, `Turned`, `Spun { to }`,
    `Teleported`, `Fell { to_floor }`, `Entered { area, specials }`,
    `Message(TextKey)`, `Event(EventId)`, `Encounter(MarkId)`, `Pit`,
    `DoorOpened`, `Found(EdgeRef)`, `Ended(EffectId)`;
  - each step or turn counts down the effects;
  - `Search` finds an unfound secret edge in front with the chance from
    `CrawlHooks::search_chance()` (a `u8` out of 256), on the RNG;
  - spinners pick a facing from the RNG and say so only in `Spun`;
  - `legal_commands()` lists only commands `check` accepts, in a fixed
    order. Its doc names each kind of command it leaves out, as
    `TurnRules` asks: none of this ticket's; `outcome()` is `None` (a labyrinth has no end of its
    own; a game's rules decide);
  - `CrawlHooks` is a trait with defaults (no keys, a chance of 64), so
    a test needs no game.
- **The step as a function**: `explore::apply(map, &mut explorer, &mut
  rng, &hooks, command) -> Result<Vec<CrawlEvent>, CrawlError>`, which
  `CrawlRules` calls, so a game's own `TurnRules` holds the explorer
  beside its party and battles (ADR-0033 §9).
- **CI**: `-p shuyi-crawl` joins the wasm32 `cargo test` of the
  `determinism` job (2116).
- **Either order with 2218:** if 2218 is done, its `--print` answers a
  `crawl-ron` file as its text, so this ticket writes no writer for it; if
  not, nothing to do (2218 prints the file's own text).

**Out (do not do):**
- the view (2742), the skins (2743, 2753), the automap and travel
  (2744), the example (2754), the explorer bot (2755);
- the party, battles, encounters and items (`shuyi-rpg`, 2745–2752):
  this module only reports `Encounter(mark)` and `Entered { area }`;
- importing Tiled or LDtk maps (ADR-0033 §2);
- generating floors (2119 makes grids of cells; turning them into a
  crawl floor is a ticket of its own if a game asks);
- real-time movement (ADR-0033, *Consequences*).

**Estimated size:** about 2,200 lines (code 1,000, tests 900, docs 300).

**Split:** past 1,000 lines, split off the `crawl-ron` format (its grammar, errors, fuzz-style test, golden row and format page) into a new ticket that 2742 and 3603 then also wait for; until then floors are built in code with `CrawlMap::build`.

## Implementation steps

1. Make the crate, its metadata, its layers line, the `shuyi` feature,
   the catalog rows and the README's first sections.
2. Add the marker (and the trait, if missing).
3. Write `map`: the types, `edge()`, `build()`, hashes, with unit tests
   of `edge()` from both sides.
4. Write the layout parser and the format, its errors, the fuzz-style
   test and the golden row; the docs page.
5. Write `explore` and `rules`, with tests for every special and every
   refusal.
6. Add the crate to the wasm32 determinism job.

## Acceptance criteria

- [ ] A three-floor test map in `crawl-ron` loads and every special and
      edge kind in it behaves as ADR-0033 §2–§3 says (one test each).
- [ ] A step into a wall, a closed door, an unfound secret and a
      one-way edge the wrong way is refused and changes nothing (the
      hash is the same).
- [ ] On every cell of the test map and every facing, `check` accepts
      every listed command, and every command it accepts is listed or of
      a kind the doc of `legal_commands` names (a property test).
- [ ] Cloning `CrawlRules` over a three-floor 50 × 50 map makes no more
      allocations than cloning its `Explorer` (counted with
      `crates/alloc-count`), and a serialized run holds no cell of the
      map.
- [ ] A loaded history plays on to the same hashes once its map is
      attached, and a map with another hash is refused.
- [ ] A spinner's facing comes from the seed: the same seed and
      commands give the same explorer hash.
- [ ] Format errors name file, line and column (one test per error).
- [ ] The golden row passes on x64 and wasm32.
- [ ] `cargo xtask check-layers` passes with the new line.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `Facing`, `edge()` from both sides, the layout parser's errors,
  each special, each refusal, effects counting down, a map attached and
  refused.
- Property: `legal_commands` agrees with `check`; random layouts never
  panic; a parsed map written and read again is equal.
- Integration: the golden table on native and wasm32.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
