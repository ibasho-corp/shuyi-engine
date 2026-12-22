---
id: "3276"
title: "Save slots for every game: numbered and named slots under a profile, an autosave slot, a header read without the save, a slots screen to save, load and delete, and Continue on the template's title"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3276 — Save slots, autosave and a slots screen

## Context

Arcane's persistence has slots, `listSaves`, versioned migrations and autosave
(`docs/research/2924-agentic-engines.md` (Part 1, Arcane) §1.8, `runtime/persistence/*`). Shuyi has the layers
under that and nothing on top:

- `Storage` (`crates/ui/src/storage.rs`): `read`, `write`, `delete`, `list`
  of keys `^[a-z0-9_-]{1,64}$`, made power-cut-safe by 3045 (done,
  `crates/ui/src/storage/power_cut.rs`);
- player profiles (2310, done; `ProfileId::key` in `crates/ui/src/profiles.rs`
  prefixes a key per profile);
- `SaveFormat` and `SaveHeader` (`crates/core/src/save.rs`): a save names its
  version and a build reads only its own; 2110 (open) adds migrations;
- save bundles (2138, 3312, done) and stamped saves (2111, done).

So every game that has more than one save writes its own slot list, its own
"which is newest", its own autosave and its own load screen. The only slot
screen planned is the visual novel's (2724, parked). A tactics game, an RPG, a
farming game and a roguelike's run-in-progress all want the same thing.

## Nick input

None.

## Scope

**In:**
- `shuyi_ui::saves::SaveSlots<F: SaveFormat>` over a `&mut dyn Storage` and a
  `ProfileId`:
  - slots `Slot::Numbered(u8)` (1 to a count the game sets, at most 99) and
    `Slot::Auto`; keys `save-<n>` and `save-auto` under the profile's prefix;
  - each slot is two keys: the save and a small header `SlotHeader { version,
    label: TextKey + args, played_steps: u64, saved_at: Option<WallTime> }`
    (RON), so the list reads headers only;
  - `list()` answers every slot with its header or `Empty`, or `Unreadable`
    with the reason (a damaged header never hides the others), or
    `OtherVersion(v)` (from `SaveHeader`, so the screen can say "made by
    another version");
  - `write(slot, &save, header)`, `read(slot)`, `delete(slot)`,
    `newest()` (by `played_steps`, then slot order, never by wall time, so a
    test is the same on every machine);
  - `saved_at` is filled by `shuyi-app` from the wall clock and left `None`
    by the Harness and the headless backend, so no clock enters the rules
    (AGENTS.md rule 5);
- **Autosave:** `SaveSlots::autosave(&save, header)` writes `Slot::Auto`; the
  game calls it where it wants (a turn's end, a room change). `BasicGame`
  (`crates/ui/src/basic.rs`) gets an opt-in `autosave_every(turns)` for turn
  games through its existing save hook.
- **A slots screen** `shuyi_ui::screens::SaveSlotsScreen` in `Save` and `Load`
  modes: a list (the existing `ListCursor`) of slots with label, played time
  and saved time when known; delete asks with the question widget (2309); an
  `OtherVersion` slot is shown and not loadable. It reacts to `UiAction`s
  only (AGENTS.md rule 8), its text keys get built-in English (either order
  with 2351: if 2351 is done, add the keys to its table; if not, nothing to
  do, 2351 collects every engine key when it lands).
- **The template's title** (base part): a "Continue" entry when
  `newest()` is a slot, loading it; "Load" opens the screen. Within the
  template line cap (`cargo xtask template-lines --check`): the code is in the
  engine, the template only lists the entries.
- Scene data (2581): the slots screen's view is plain data the `scene`
  operation reads (slot rows, cursor), so a test reads the scene, not cells
  (AGENTS.md rule 9).
- **Either order with 4316:** if 4316 is done, a slot's save reads through
  its `read_save` and `SaveError`; if not, 4316 moves the slots onto them.
- **Either order with 2110:** if 2110 is done, `list()` reports a slot its
  chain can migrate as `Migratable(v)`, and loading it runs the chain; if
  not, nothing to do (2110 adds that when it lands, its Scope names this
  ticket).
- **Either order with 4160:** if 4160 is done, an autosave as the game stops
  goes in the screen's stop method it adds, for all four ways a game
  stops. If not, 4160 moves it there.
- **Either order with 4110:** if 4110 is done, add a slot write and an
  autosave as operations in its `power_cut_sequences`; if not, nothing
  to do (4110 adds them when it lands).
- New public types are `#[non_exhaustive]` with constructors (ADR-0039).

**Out (do not do):**
- Thumbnails of the frame in a slot (a follow-up once 3264 draws a frame into
  a picture).
- Cloud saves (2607, 3037, parked).
- The visual novel's pages of slots (2724, parked; it may build on this).

**Estimated size:** about 1,300 lines (code 600, tests 500, docs 200).

**Split:** past 1,000 lines, split off the slots screen and the template's
Continue into a new ticket; `SaveSlots` and autosave stay here.

## Implementation steps

1. Read `crates/ui/src/storage.rs`, `storage/bundle.rs`, `profiles.rs`,
   `crates/core/src/save.rs`, `basic.rs`, and 2110's ticket.
2. `crates/ui/src/saves.rs`: `Slot`, `SlotHeader`, `SlotState`, `SaveSlots`
   and its errors (each a problem code in `crates/cli/src/contract/codes`
   if surfaced through `check` or the contract).
3. Autosave and `BasicGame::autosave_every`.
4. `SaveSlotsScreen` with its view data and both modes.
5. The base part's title entries.
6. Docs: `docs/modules.md`, the book's saves chapter, the `shuyi-screen`
   skill, a cookbook entry (2786: either order; if 2786 is done add an entry,
   if not nothing to do, 2786 lists modules when it lands).

## Acceptance criteria

- [ ] Three slots and an autosave written, then `list()` answers four headers
      without reading a save body.
- [ ] A slot with a damaged header is `Unreadable` and the others still list.
- [ ] A slot of another version is listed and refused on load with its version.
- [ ] `newest()` is the same under the Harness on every platform (no clock).
- [ ] The template's title shows Continue only when a slot exists, and it
      loads the newest.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: keys per profile; header round trip; ordering of `newest()`.
- Property: any sequence of write/delete/read over a faulty storage
  (`storage/faulty.rs`) leaves `list()` consistent with the last writes.
- Snapshot / integration: the screen's scene data in both modes; a power cut
  (3045's suite) between the save and its header never shows a header with
  no save.

## Completion notes
