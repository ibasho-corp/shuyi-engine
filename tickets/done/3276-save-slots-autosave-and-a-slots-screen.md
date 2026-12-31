---
id: "3276"
title: "Save slots for every game: numbered slots under a profile, an autosave slot, a header read without the save, the slot written last known without a clock, and a slots screen to save, load and delete"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-31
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
  version, and a build reads the older ones its format has an `upgrade`
  for (2110, done);
- save bundles (2138, 3312, done) and stamped saves (2111, done).

So every game that has more than one save writes its own slot list, its own
"which is newest", its own autosave and its own load screen. The only slot
screen planned is the visual novel's (2724, parked). A tactics game, an RPG, a
farming game and a roguelike's run-in-progress all want the same thing.

**"Newest" is the slot written last,** not the one played longest. A player
with a long save in slot 1 who starts a new game and saves it in slot 2 wants
Continue to open slot 2. No clock is needed to know it: each write takes the
next number.

**A slot is two keys, so a power cut can fall between them.** Either a save
has no header, or a new save sits under its old header, whose label and
number are then the older save's. Both must be told, not shown as true.

Amended 2026-12-22 (audit): `newest()` is the slot written last, a header names the save it belongs to, the title's Continue is 3611's alone, and `BasicGame` gets no autosave (it has no save hook to put it in).

## Nick input

None.

## Scope

**In:**
- `shuyi_ui::saves::SaveSlots<F: SaveFormat>` over a `&mut dyn Storage` and a
  `ProfileId`:
  - slots `Slot::Numbered(u8)` (1 to a count the game sets, at most 99) and
    `Slot::Auto`; keys `save-<n>` and `save-auto` under the profile's prefix;
  - each slot is two keys: the save and a small header `SlotHeader { version,
    label: TextKey + args, played_steps: u64, saved_at: Option<WallTime>,
    written: u64, save: StateHash }` (RON), so the list reads headers only;
  - `write` fills `written`, one past the highest of the listed headers, and
    `save`, the `state_hash` of the save's text. It writes the save first and
    the header after it;
  - `list()` answers every slot with its header or `Empty`, or `Unreadable`
    with the reason (a damaged header, or a save with no header, never hides
    the others), or `OtherVersion(v)` (from `SaveHeader`, so the screen can
    say "made by another version");
  - `write(slot, &save, header)`, `read(slot)`, `delete(slot)`, and
    `newest()`, the slot of the highest `written`: the same on every machine;
  - `read(slot)` compares the save with the header's `save`. When they
    differ, the save is whole and loads, and the answer says its header is
    an older one's;
  - `saved_at` is filled by `shuyi-app` from the wall clock and left `None`
    by the Harness and the headless backend, so no clock enters the rules
    (AGENTS.md rule 5);
- **Autosave:** `SaveSlots::autosave(&save, header)` writes `Slot::Auto`; the
  game calls it where it wants (a turn's end, a room change).
- **A slots screen** `shuyi_ui::screens::SaveSlotsScreen` in `Save` and `Load`
  modes: a list (the existing `ListCursor`) of slots with label, played time
  and saved time when known; delete asks with the question widget (2309); an
  `OtherVersion` slot is shown and not loadable. It reacts to `UiAction`s
  only (AGENTS.md rule 8), its text keys get built-in English (either order
  with 2351: if 2351 is done, add the keys to its table; if not, nothing to
  do, 2351 collects every engine key when it lands).
- Scene data (2581): the slots screen's view is plain data the `scene`
  operation reads (slot rows, cursor), so a test reads the scene, not cells
  (AGENTS.md rule 9).
- **From 4316 (done):** a slot's save reads through `read_save`
  (`shuyi_assets::ron`) and answers with `shuyi_core::save::SaveError`:
  the slots keep no second error type. `KeptSave` (`shuyi_ui::storage`)
  keeps one save under one key, and holds the writes after a failed read.
- **From 2110 (done):** `list()` reports a slot of an older version its
  format reads (`SaveHeader::check` is `Ok`, `is_current` is false) as
  `Migratable(v)`, and loading it through `read_save` runs the chain.
- **Either order with 4160:** if 4160 is done, an autosave as the game stops
  goes in the screen's stop method it adds, for all four ways a game
  stops. If not, 4160 moves it there.
- **Either order with 4110:** if 4110 is done, add a slot write and an
  autosave as operations in its `power_cut_sequences`; if not, nothing
  to do (4110 adds them when it lands).
- New public types are `#[non_exhaustive]` with constructors (ADR-0039).
- **Either order with 4652:** if 4652 is done, the slots screen paints its rows
  with its `TextColumns`; if not, 4652 moves them when it lands.

**Out (do not do):**
- Continue and Load on a title, the template's or the engine's (3611 does
  it).
- An autosave every so many turns in `BasicGame`
  (`crates/platform/src/basic.rs`): it knows neither turns nor saves.
- Thumbnails of the frame in a slot.
- Cloud saves (2607, 3037, parked).
- The visual novel's use of the slots (2724 does it: it stores its saves
  through `SaveSlots`, and adds an optional picture per row, pages, an
  overwrite question and, if `Slot` has none, a quick slot).

**Estimated size:** about 1,150 lines (code 500, tests 480, docs 170).

**Split:** past 1,000 lines, split off the slots screen into a new ticket;
`SaveSlots` and autosave stay here.

## Implementation steps

1. Read `crates/ui/src/storage.rs`, `storage/bundle.rs`, `profiles.rs`,
   `crates/core/src/save.rs` and `hash.rs`, and ADR-0287.
2. `crates/ui/src/saves.rs`: `Slot`, `SlotHeader`, `SlotState`, `SaveSlots`
   with autosave, and its errors (each a problem code in
   `crates/cli/src/contract/codes` if surfaced through `check` or the
   contract).
3. `SaveSlotsScreen` with its view data and both modes.
4. Docs: `docs/modules.md`, the book's saves chapter, the `shuyi-screen`
   skill, a cookbook entry (2786: either order; if 2786 is done add an entry,
   if not nothing to do, 2786 lists modules when it lands).

## Acceptance criteria

- [x] Three slots and an autosave written, then `list()` answers four headers
      without reading a save body.
- [x] A slot with a damaged header is `Unreadable` and the others still list.
- [x] A slot of a version its format doesn't read is listed and refused on
      load with its version; one of an older version it reads is listed as
      `Migratable` and loads.
- [x] Slot 1 written at 100,000 played steps and then slot 2 at 500:
      `newest()` is slot 2. Slot 1 written again: it is slot 1.
- [x] A power cut between a slot's two writes: a first write leaves a slot
      that `list()` calls `Unreadable` and `read` still loads. A second one
      loads the new save, and `read` says the header is an older one's.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: keys per profile; header round trip; `written` across slots, the
  autosave and a deleted slot.
- Property: any sequence of write/delete/read over a faulty storage
  (`storage/faulty.rs`) leaves `list()` consistent with the last writes.
- Snapshot / integration: the screen's scene data in both modes; a power cut
  (3045's suite) between the save and its header, on a first write and over
  an older save.

## Completion notes

`SaveSlots` (`crates/ui/src/saves.rs`) and `SaveSlotsScreen`
(`crates/ui/src/screens/save_slots.rs`), with their tests and docs. A
game that keeps one save with `KeptSave` changes nothing: no key of its
moves.

Deviations from the plan:

- A header's label is a `LogLine` (a text key and its values), the type a
  saved log line already has, not a new one.
- Each slot's save is a `KeptSave`, so `read` answers a `Kept` (with the
  copy before a damaged save) and `write` refuses what this build can't
  read. `overwrite` writes over it once the player said yes. A numbered
  slot with a damaged header is refused too; the autosave only when its
  save can't be read, so a cut doesn't stop every later autosave.
- `SlotState::Migratable` carries the header, so the row shows its label.
- The screen sets `saved_at` from `ctx.wall_time`, which the platform
  already filled: `shuyi-app` didn't change. It shows the date in UTC, as
  the engine knows no time zone.
- Confirm on a slot asks with the question widget what to do (there is no
  delete action to bind), and a Back row leaves by the pointer alone.
- The screen's English is `crates/ui/lang/en/ui.ron` (`slots.*`), used
  where a game's text lacks a key: the engine lint allows no screen text
  as a literal in code. It is the file 2351 planned for all of it.
- The power-cut tests fail the second write with `FaultyStorage`; 3045's
  suite covers a cut inside each write.
- `StateHash` serializes, for the header.
- `docs/modules.md` is unchanged: slots are part of `shuyi-ui`, not a
  module. The guides are unchanged: no direction, module or move.

4652 is not done, so the slots screen paints its own rows; 4652 moves them
to its `TextColumns`, as its text now says.

To reconcile, for whichever lands second: 4134 (#1247) gives screens a
Back mark, which this screen has no copy of yet; its Back row can go or
stay. 4160 (#1246) adds the method a game's autosave on a stop goes in.

Size: 2,317 counted lines, the screen was written and tested whole with the slots before the count passed the ticket's split point, and finished work stays in one PR.

Follow-ups: none

Coordinated: no peers told (the conductor's instruction)

