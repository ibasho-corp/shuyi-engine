---
id: "2724"
title: "Visual novel saves at any line with thumbnails, the gallery and endings, and story checks with a route chart"
type: feature
milestone: "Engine: visual novels"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: xhigh
status: todo
blocked_by: ["2723", "1129", "2332", "2110", "3276"]
nick_input: none
completed:
---

# 2724 — Saves at any line, the gallery, story checks and a route chart

> **For 0.3.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.7): the visual novel is in this release, beside the match-3 and the card battle.

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): genre packs moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

[ADR-0016](../../docs/adr/0016-visual-novels-and-detective-games-a-story-stage-a-case-file-and-a-fair-play-check.md)
sets four things this ticket builds:

- **§2, saves**: a save is the story's history, with a snapshot every N
  lines so loading is quick. It names lines by id, and loads after a
  patch that fixes, adds or reorders lines.
- **§4, thumbnails**: each save shows a picture drawn with `frame-png`'s
  drawing code from the scene, so it needs no window.
- **§3, the gallery and endings**: kept in the player's profile, across
  playthroughs.
- **§5, checking a story**: `shuyi check` (1129) reports broken
  references, unreachable lines and endings, with file and line, and
  `shuyi route-chart` writes the story's graph as Mermaid text. The
  route chart screen shows the parts the player has reached.

A history of `Advance` and `Choose(index)` alone does not survive a
patch that adds a line or reorders a choice. This ticket makes "names
lines by id" concrete: each saved command records the line id it was
sent at, and each choice is saved with its own line id beside its
index.

**Line ids don't survive a rewording.** A `LineId` is
`<scene>_<8 hex>`, a hash of the speaker and the text
(`crates/assets/src/dialogue/line_id.rs`: "rewording a line gives it a
new id and moving it does not"). So a typo fix makes the recorded id
vanish, and a replay that passes the line stops there. ADR-0016 §2 says
the ids alone keep a save valid; they don't. What does is a snapshot of
the state the save was made at: restoring from it replays nothing, so
only a change to that very line can stop it.

**Slots and their screen are 3276's**, for every game:
`SaveSlots<F: SaveFormat>`, `SlotHeader` (a label, and the time the
platform gives) and `SaveSlotsScreen`. This ticket puts `VnSave` in
them. **From 3276 (done):** they are in `shuyi_ui::saves` and
`shuyi_ui::screens::save_slots`; the screen asks before it overwrites,
has no pictures or pages, and `Slot` has no quick slot.

The save is a file format, so it follows
[ADR-0007](../../docs/adr/0007-formats-are-plugins-standard-files-always-optimized-ones-optional.md):
a text source, versioned, a `Format`, a fuzz-style test and a
determinism fixture. Storage is the platform's, by key
([ADR-0008](../../docs/adr/0008-export-targets-profiles-as-data-platform-backends-controls-that-fit-one-bit-and-budgets.md)
§2).

Amended 2026-12-22 (audit): a reworded line gets a new id, so a save ends with a snapshot of its own state; slots and their screen come from 3276; the split now names the story checks.

## Nick input

None.

## Scope

**In:**
- **`VnSave`** in `shuyi_vn::save`, asset kind `VnSave`, format
  `vn-save` (RON text, `deny_unknown_fields`; its version field is
  `version`, version 1, so `SaveHeader` reads it, and `VnSave`
  implements `SaveFormat`, and its `upgrade` from version 2 on (2110)):
  - the story id, the seed, and the commands, each as `(command,
    at_line: LineId)`; a `Choose` also records the picked choice's line
    id;
  - snapshots: every `snapshot_every` lines (a `vn.ron` field, default
    50), and always one of the state the save is made at,
    `(command count, VnState)`. `VnState` already names lines by id
    (2721);
  - the thumbnail is stored under its own storage key, not inside the
    save. The label and the time are the slot header's (3276).
- **Loading** (`VnSave::restore(story) -> Result<Restored, LoadError>`):
  - start from the latest snapshot whose line id still exists in the
    story, then replay the later commands, checking that each one is
    sent at the line id it recorded. That is the save's own state,
    with nothing to replay, unless the line it was made at is gone;
  - a `Choose` is resolved by its choice's line id, so a reordered
    choice still picks the same answer;
  - if a recorded line id is gone (the line was removed, or its text or
    speaker changed), stop at the last command that still matches, and
    return `Restored { state, commands, notice }` with a notice the save
    screen shows. So a player loses at most the lines since the snapshot
    before (`snapshot_every`). A save never fails to load because a
    line's text changed;
  - no guess at which new line replaces an old one: a wrong match is
    worse than a short step back. The module's docs name one limit:
    the same speaker and text twice in a scene are told apart by `_2`,
    `_3` in script order, so a patch that adds an earlier copy moves
    such a save to that copy;
  - a save of another story, or a newer version, is a clear error
    (`SaveError::Newer`, naming both versions);
  - **Either order with 2725:** if 2725 is done, loading a save stops
    the voice playing (2725's fake audio test); if not, nothing to do
    (2725 does it).
- **Going back across a load**: `history::back` (2721) replays from the
  nearest snapshot instead of from the start when there is one. 2721
  built `back` on `shuyi_core::history::History<VnRules>`, so a
  snapshot is a `History` too: `History::from_parts` with the rules
  rebuilt from the snapshot's `VnState` as its first state and the
  commands after it, and `rewind_to` on that. No second replay loop;
  `History` itself doesn't change. Going back past a line that is gone
  stops at the last command that still matches, as `restore` does.
- **An ADR amending ADR-0016 §2** (the `write-adr` skill): a line id
  changes with its text, and a save ends with a snapshot of its own
  state.
- **Slots, through 3276**, not a second set:
  - `VnSave` is stored with `SaveSlots<VnSave>`; its `SlotHeader`'s
    label is the scene's name key and the line's text key. The slot
    count is a `vn.ron` field, within 3276's most (99);
  - the screens are `SaveSlotsScreen` in its two modes. This ticket
    gives its row view what a visual novel needs and it lacks, for
    every game: an optional picture per row, pages, and a question
    before an overwrite;
  - quick save and quick load, optional actions of `VnAction` (2723)
    and rows of the quick menu, use one reserved slot. If 3276's `Slot`
    has none, add `Slot::Quick` (additive), which `newest()` counts.
- **Thumbnails** in `shuyi_vn::view::thumb`:
  - render the current `VnScene` with `VnSkin` into a `Frame`, then
    turn the frame into pixels with the code behind `frame-png`, scaled
    down by a whole factor, then encode PNG bytes. No window, no
    clock, deterministic bytes;
  - that code is `shuyi_ui::frame::raster::Painter` (2332), turned on
    by `shuyi-vn` through `shuyi-ui`'s `raster` feature (a game can't
    depend on `shuyi-cli`);
  - the PNG encoder is the one the engine already uses for `frame-png`.
    If it is not pure Rust or not allowed on the web build, say so and
    store raw pixels instead.
- **The profile**, `VnProfile` in `shuyi_vn::conv`, beside 2723's
  `ReadLines`, saved by key with the settings:
  - the event pictures unlocked (from `VnEvent::EventPicture`);
  - the endings reached (from `VnEvent::Ending`).
- **The gallery screen**: event pictures in a grid, locked ones as a
  placeholder; one opens full screen. **The endings list**: reached
  endings by name key, the others as unknown.
- **`shuyi check` story rules** (§5), in `shuyi_vn::check`, called by
  1129's `check` operation when the game has `shuyi-vn` on. Each
  problem has file, line and message:
  - a character, pose, expression, background, event picture or voice
    that doesn't exist (names come from `Story::build`; this adds that
    each picture and voice file exists in the game's assets);
  - a variable read on some path from the start where no line sets it
    and it has no declared start value. Conditions count as possibly
    true and possibly false, so a declared start value silences a
    warning on a path that can't happen;
  - a line no path reaches, and a choice that leads nowhere (its target
    is missing, or its branch ends the story without an `ending`);
  - an ending no path reaches.
- **The story graph**, `StoryGraph` in `shuyi_vn::graph`: nodes are
  labelled blocks (scenes and labels), edges are jumps and choices,
  endings are marked. The check and the route chart both read it.
- **`shuyi route-chart`**, a contract operation (1129, ADR-0005) with
  JSON output and a schema: writes the graph as Mermaid flowchart text,
  in a stable order (sorted by file, then line). Choice edges are
  labelled with the choice's text in the base language. `--reached
  <profile file>` marks the nodes the player has reached.
- **The route chart screen**: the graph in layers by distance from the
  start, one row of glyph cells per layer. A reached node shows its
  name; an unreached one shows a placeholder from the language pack.
  "Reached" comes from 2723's `ReadLines`: a node is reached when any of
  its lines was read.
- **Either order with 2727** (the mystery module): if 2727 is done,
  make `VnSave` generic over the command type and the state its
  snapshots hold, each command keeping its `at_line` id, so a case
  saves its `MysteryCommand`s and `CaseState` unchanged; if
  not, nothing to do (2727 does it). 2727's reference check is never
  this ticket's: 2727 calls it from `shuyi check` if this ticket is
  done, and 2731 wires it if not.

**Out (do not do):**
- cloud saves and syncing (a platform backend's work);
- jumping to a scene from the route chart;
- the rule that a voiced character's lines each have a voice (2725
  owns it; if 2725 lands first, it adds the rule to this ticket's scope
  and this PR writes it);
- the example and its saves (2726);
- movies in the gallery (2909 researches video; a ticket it writes adds
  them);
- anything of the detective module's fair-play check (2731);
- saves that follow a reworded line by aligning the old and new scripts:
  a ticket of its own if a game asks.

**Estimated size:** about 2,200 lines (code 1,000, tests 950, docs 250),
an estimate from the steps, not a count.

**Split:** past 1,000 lines, split off the writer's half into a new
ticket, parked with 2721 and blocked by it alone: `StoryGraph`,
`shuyi_vn::check` with its wiring, and `shuyi route-chart` with its
schema. The estimate is past that already, so write that ticket before
starting. It reads only 2721's `Story`, so a story can be checked
before its skin exists. The route chart screen and `--reached` stay
here, as they read 2723's `ReadLines` and the profile, and this ticket
is then blocked by the new one. In the same PR, put the new id in place
of 2724 in 2731's `blocked_by`, and point the check clauses of 2725 and
2727 at it.

## Implementation steps

1. Write `VnSave`, its format, the fuzz-style test and the determinism
   fixture.
2. Write `restore`, with fixtures: a save, then the same story with a
   line's text fixed, a reply's text fixed, a line added, a choice
   reordered, a line removed, and the save's own line reworded. Write
   the ADR.
3. Make `history::back` start from snapshots (a `History` from each).
4. Write the thumbnail with 2332's `raster::Painter`.
5. Put `VnSave` in 3276's slots, and add the picture, the pages, the
   overwrite question and the quick slot.
6. Write `VnProfile`, the gallery and the endings list.
7. Write `StoryGraph`, then the check rules with one bad fixture story
   per rule, then wire them into `shuyi check`.
8. Write `route-chart` with its schema, then the route chart screen.

## Acceptance criteria

- [ ] A save made at any stop of the fixture story restores to the
      same `VnState` hash (property test over random command records).
- [ ] After rewording a line or a reply, adding a line, or reordering a
      choice, every fixture save made at another line restores to the
      same line id and variables, with no notice.
- [ ] After removing or rewording the line a save was made at, restore
      stops at the last matching command and returns a notice; it never
      panics or fails.
- [ ] A quick save and a numbered save are both read back through
      3276's `SaveSlots`, and `shuyi-vn` has no slot list of its own.
- [ ] If 2725 is done, loading a save stops the voice playing (fake
      audio test).
- [ ] Restoring from a snapshot and replaying from the start give the
      same hash.
- [ ] `vn-save` passes its fuzz-style test, and its fixture's decode
      hash matches the checked-in value.
- [ ] The thumbnail of a fixture scene is the same bytes on every run
      (checked-in hash), and is made without a window.
- [ ] Reaching an event picture and an ending updates `VnProfile`, and
      a new playthrough keeps them.
- [ ] Each check rule's bad fixture gives exactly its problem, with
      file and line; the good fixture story gives none.
- [ ] `shuyi route-chart` on the fixture story matches a checked-in
      Mermaid file, and its JSON matches the schema (1129's schema
      test).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each check rule; `restore` on each patched fixture; the
  profile updates.
- Property: save and restore round-trips; snapshot and full replay
  agree.
- Fuzz-style: random bytes into `vn-save` never panic.
- Fixture and determinism: the save's decode hash; the thumbnail's
  bytes.
- Snapshot: the Mermaid output; the scene dumps of the slots screen
  with pictures, the gallery and the route chart screen.
- Integration: `shuyi check` and `shuyi route-chart` through the CLI on
  the fixture game.

## Completion notes
