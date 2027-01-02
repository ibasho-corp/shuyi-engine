---
id: "4107"
title: "A storage read that fails never lets the next write shrink the save: a model property over the player profiles, settings, key bindings, seen tips, the debug view and the offered-crash marker, with the losses it finds fixed"
type: bug
milestone: After MVP
tier: 0
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2027-01-02
---

# 4107 — A storage read that fails never lets the next write shrink the save

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (turn every bug we have ever fixed into a property test).

When a store's read fails at launch, six engine stores carry on as if
nothing was saved, and the next write replaces the player's save with
that near-empty state. Each was read in the code:

- **The list of player profiles**, the worst of them. On a read `Err`,
  `profiles::load` (`crates/ui/src/profiles.rs:315`) gives a list of one
  profile whose `next_id` is 2, and its doc says "for this launch only;
  nothing is written". Only `load` keeps that rule: `Ctx` keeps no mark of
  the failure, and `add_profile` and `rename_profile` then save the short
  list over the real one (`keep_profiles`, `ctx.rs:2193`), as
  `switch_profile` does. With three profiles saved, one failed read and
  one profile added, the list holds ids 1 and 2. The new player has player
  2's saves, player 3 is off the list, and deleting the new profile
  deletes player 2's keys. The short list reads well, so nothing rebuilds
  it.
- **Settings.** `Ctx::load_settings` (`crates/ui/src/ctx.rs:2005`)
  turns a read `Err` into `Settings::default()` and then sets
  `stored_settings = settings`. The player's next change (a volume, the
  frame cap, a layout) writes the defaults plus that one change.
- **Key bindings.** `Ctx::load_player_keys` (`crates/ui/src/ctx.rs:1531`)
  uses `PlayerKeys::default()` on `Err`, and the next rebind writes it.
- **Seen tips.** `TipsSeen::load` (`crates/ui/src/tips.rs:25-48`) reads
  with `.ok().flatten()`, so a failed read gives an empty set, and
  `TipsSeen::mark` writes back a set holding only the new id.
- **The offered-crash marker.** `offer_last_crash`
  (`crates/platform/src/crash.rs:283-307`) reads `OFFERED_KEY` with
  `.ok().flatten()`, so a failed read treats every report as newer and
  offers an old crash again.
- **The debug view**, with debug tools on only. `Ctx::load_debug_view`
  (`ctx.rs:2074`) logs the `Err`, and the next `set_debug_channel` writes
  over the channels saved.

**The same loss with no failed read of the list.** Two more paths of
`profiles.rs` save a one-profile list beside other players' keys:

- The list is missing while keys of other profiles (`p2-…`) are there, as
  after a partly synced folder. `load` calls `migrate`, which never looks
  for them.
- The list's text is broken and the listing of the keys fails too.
  `rebuild` reads `storage.list().unwrap_or_default()`, so a failed listing
  is "no profiles", and `migrate` saves over the text.

2875 (the tutorial keeps a save it couldn't read) and 3095 (a survived
panic isn't offered as a crash) each fixed one instance of this class;
neither left a guard over every store, so the class came back in those
above.

**A list that reads well can still panic or overflow** (`profiles.rs`,
read in the code):

- `from_ron` keeps a repeated id. Deleting it passes `remove`'s
  `len() == 1` check, `retain` empties the list, and `self.list[0]` (line
  203) panics.
- The next id is made with `+ 1` in `add` (line 179), `from_ron` (260) and
  `rebuild` (352), which overflows on an id or a `next_id` of `u32::MAX`.

A store that is readable but corrupt also resets settings and keys. That
is arguably meant (a broken file is replaced), so but for the two paths
and the list's faults above this ticket covers a read's `Err` only.

Amended 2026-12-22 (audit): the profile list, which this ticket held up as the good example, loses the most and is now covered, with the debug view, a profile switch, a scan that sees every read, and a list that repeats an id or has the largest number.

## Nick input

None.

## Scope

**In:**
- A model property over `Ctx`'s stores and the tips, on `FaultyStorage`
  (`failing_reads`, `failing_key`, `failing_lists`), in
  `crates/ui/src/ctx/tests.rs`.
- A model property for `offer_last_crash` in `crates/platform`'s crash
  tests.
- The fix for each store the properties fail on, by one rule: a store that
  couldn't be read is not written this launch.
- **The profile list** follows it too. While it couldn't be read, adding
  and renaming a profile are refused with `ProfileError::Storage` and the
  launch's own error, and a switch writes no list. That error already means
  "nothing changed". (The one profile left can't be deleted, as today.)
  `profiles::load` is public: if its signature changes, the notes have a
  `Breaking:` line.
- **The mark is the loaded profile's**, for settings and key bindings. A
  switch of profile loads both again, so a failed read of one profile's
  settings doesn't stop another's from being saved.
- **A list made from the keys.** With no list saved and keys of a profile
  other than the first, `load` makes the list as `rebuild` does, so a new
  profile never gets an id that has keys. With the first profile's keys
  alone, or none, it is `migrate` as today: a move stopped part way leaves
  that. A listing that fails counts as unreadable in both places: one
  profile, nothing written. With no list saved and keys past the first, the
  move of `old_keys` runs before the rebuilt list is saved, because
  `migrate` saves a one-profile list of its own (line 405). Names in
  `old_keys` are left out of the ids found.
  `a_move_stopped_part_way_loses_nothing_and_is_tried_again` stays green.
- **A list that reads is safe to use.** `from_ron` keeps the first entry of
  an id and drops later ones with a warning, and never refuses the list for
  a repeated id or for id 0. `remove` uses `first()`, not `self.list[0]`.
  The next id uses saturating or checked arithmetic in `add`, `from_ron`
  and `rebuild`.
- `fatal` added to the crash report's round-trip generator.
- A source scan listing every read of a storage in `shuyi-ui` and
  `shuyi-platform`, so a new store must join the model.
- **Either order with 4344:** if 4344 is done, `load` copies a refused
  list aside before `rebuild`: keep that, and put its records in the model;
  if not, nothing to do (4344 adds the copy to the `load` left here).
- **From 4316 (done):** a game's kept save (`KeptSave`,
  `crates/ui/src/storage/kept.rs`) is one more store that never writes
  after a failed read: list its `storage.read(` and `read_previous(` in
  the scan and run the model over it.
- **Either order with 4330:** if 4330 is done, `StorageError::Damaged` from
  a settings or key bindings read counts as an unreadable text (the
  defaults, and the next change is saved), not as a failed read; if not,
  nothing to do (4330 does it). Without it, a settings file that isn't
  UTF-8 and has no backup would never be saved again until it is deleted by
  hand.

**Out (do not do):**
- The level select's progress (`crates/ui/src/screens/levels.rs`), which
  2878 fixes. The scan below still lists its `storage.read(`. **Either
  order with 2878:** if 2878 is done, the scan's entry says it copies a
  text it can't use; if not, 2878 keeps the entry true.
- Save migrations (2110).
- Resetting a store whose text reads but doesn't parse.
- Any change to the `Storage` trait.

**Estimated size:** about 700 lines (code 200, tests 460, docs 40).

## Implementation steps

1. In `crates/ui/src/ctx/tests.rs`, write a proptest model. Generator:
   which store's read fails (the profile list, settings, player keys,
   tips, the debug view, or none), whether the listing fails, 1 to 3
   saved profiles with their stores' texts (non-empty, generated from the
   real types), whether the list itself is saved, broken or missing, and
   a sequence of 1..20 operations drawn from `change_settings`,
   `choose_layout`, `request_frame_cap`, `set_pad_bindings`,
   `TipsSeen::mark`, `switch_profile`, `add_profile`, `rename_profile`,
   `delete_profile` and `set_debug_channel`, with all writes succeeding.
2. Property: after the sequence, each store's text in the storage is
   either unchanged from the start, or the start plus only the player's
   edits from the sequence. A store whose read failed is unchanged. No
   operation makes a profile whose id already has keys in the storage.
3. Fix `load_settings` and `load_player_keys` to remember that the read
   failed and skip the write until the next load of a profile sets the
   mark again (log once). Fix `TipsSeen::load` to keep a "not readable"
   state in which `mark` records the id in memory and writes nothing, and
   `load_debug_view` the same way. Then the profile list: `load` tells its
   caller that the list couldn't be read, `keep_profiles` and
   `switch_profile` read that, and `load` and `rebuild` handle the missing
   list and the failed listing as the Scope says.
4. In the crash tests (`crates/platform/src/crash/tests.rs`), write a
   model over 0..8 random reports (fatal or not, random `when`) and
   random marker-read failures across 1..5 launches. Property: each
   fatal report is offered at most once, and a launch whose marker read
   fails offers nothing and writes no marker.
5. Fix `offer_last_crash` to return `None` when the marker read is `Err`.
6. Add `fatal` to the existing crash report round-trip generator.
7. Add a source-scan test over `crates/ui/src` and `crates/platform/src`
   (outside tests). It reads each file with its whitespace removed and
   lists every `.read(` with an argument, whatever it is called on: a
   search for `storage.read(` misses the crash marker's (split over two
   lines, `crash.rs:284`) and the debug view's
   (`self.storage.computer().read(`). It fails on one that is neither in
   the model's list of stores nor listed with a reason, naming the file
   and line. Reads that need a reason today: `saved_layout`, `migrate`,
   `ProfileStore`, `storage/bundle.rs`, a crash report's own text
   (`crash.rs:299`) and `session.rs:592`.
8. A second property on the list alone: a `ProfilesFile` of any ids,
   names, `current` and `next_id` loads or is refused, and any sequence of
   `add`, `rename`, `remove` and `set_current` never panics, keeps the ids
   unique and keeps `current` on the list.
9. Keep these as fixed cases beside the properties: a failed settings
   read then one volume change; a failed keys read then one rebind; a
   failed tips read then one `mark`; a failed marker read with one old
   fatal report; three profiles, a failed list read, then a profile
   added; no list beside keys of profiles 1 to 3, then a profile added and
   deleted; a broken list whose listing fails; a failed settings read, a
   switch to a profile that reads well, then one volume change, which is
   saved.

## Acceptance criteria

- [x] The ctx model property holds over 256 cases, and fails on today's
      profile list, `load_settings`, `load_player_keys`,
      `TipsSeen::load` and `load_debug_view` (checked by running it
      before the fix).
- [x] The crash model property holds, and fails on today's
      `offer_last_crash`.
- [x] A store whose read fails is not written while that profile stays
      loaded, and the player's changes still apply in memory.
- [x] A profile list that couldn't be read is byte for byte the same at
      the end of the launch, and adding or renaming a profile answers
      `ProfileError::Storage`.
- [x] The list property holds: a repeated id deleted, and an `add` to a
      list whose `next_id` is `u32::MAX`, don't panic.
- [x] The fixed cases above pass, and so do the tests of a move stopped
      part way (`crates/ui/src/profiles/tests.rs`), unchanged.
- [x] Guard (AGENTS.md rule 14): the two model properties plus the
      source scan, which fails when a new read of a storage in `shuyi-ui`
      or `shuyi-platform` isn't listed. A test holds that it finds the
      reads of `OFFERED_KEY` and `DEBUG_VIEW_KEY`.
- [x] The completion notes have a `Behaviour:` line for each change (a
      store that couldn't be read is no longer written; a missing list is
      made from the profiles' keys).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the ctx store model (generator, property and fixed cases in
  steps 1, 2 and 9); the list property (step 8); the crash marker model
  (step 4); the round trip with `fatal`.
- Unit: the source scan (step 7).

## Completion notes

Done as the Scope says. Every loss the ticket names was real: each
property and fixed case was run on the code as it was and failed there.

- The model is `crates/ui/src/ctx/tests/failed_reads.rs`, the scan
  `storage_reads.rs` beside it: files of their own, as `tests.rs` is past
  1,400 lines. On the old code the property stops at the profile list,
  the first loss it meets; with the rest fixed and one store's guard
  taken out at a time, it fails for the settings, the key bindings, the
  debug view, the tips, the list and the missing list. A kept save
  (`KeptSave`) passed from the start.
- One loss more, found on the way: `load_settings` read the settings
  twice, the second time for the layout, so a second read that failed
  dropped the layout at the next change. One read gives both now
  (`a_second_read_that_fails_loses_no_layout`).
- `profiles::load` keeps its signature: the list it gives for one it
  couldn't read holds the error, and `Profiles::save` answers it. A game
  that calls the two itself is covered too.
- **A refused save answers the read's error**, where the ticket left the
  choice open. So the options screen, asked to keep a change, says it
  isn't saved and stays open, as on a full disk; an `Ok` would have told
  the player that the change is kept.
- `u32::MAX` is never given as a profile's number. A damaged list that
  holds it takes no new profile (`ProfileError::TooMany`), as the next
  number would be one already given.
- `FaultyStorage::failing_reads_of` is new: `failing_key` fails the
  writes too, which hides the loss.
- The scan holds what each read is given, in which file and how many
  times. A pull request open now that adds a `.read(…)` to either crate
  lists it in `READS` when it merges after this one.

Size: 1,500 counted lines, two thirds of them tests: the scan lists the
reads that the fixes leave, and the model fails without any one of them,
so no part lands alone.

Guard: `a_failed_read_never_lets_a_write_shrink_a_save` and
`a_crash_is_offered_once_whichever_reads_of_the_marker_fail` (the models),
and `every_read_of_a_storage_is_in_a_model_or_has_a_reason`, which fails
on a read of a storage in `shuyi-ui` or `shuyi-platform` that isn't listed.

Behaviour: shuyi-ui: settings, key bindings, seen tips or debug view channels that couldn't be read are no longer written while that profile is loaded: a change applies until the game closes, and the save answers the read's error
Behaviour: shuyi-ui: with a list of profiles that couldn't be read, adding or renaming a profile answers `ProfileError::Storage` with the read's error, and a switch answers it too and saves no list
Behaviour: shuyi-ui: a missing list of profiles beside the keys of a profile other than the first is made from the profiles' keys, with a warning; if the keys can't be listed, a missing or broken list stays as it is for that launch
Behaviour: shuyi-ui: a saved list that repeats a profile's id keeps the first and drops the others with a warning, and one that holds the number `u32::MAX` takes no new profile (`ProfileError::TooMany`)
Behaviour: shuyi-platform: a launch that can't read which crash was offered offers none, and the next launch asks again

Book: *Saves and settings*, *When reading fails*, says what the engine does with its own stores.
Skills: none, no schema, template, format or problem code changes.

Searched the game (`gh search code --repo ibasho-corp/visions-of-shuyi`)
for `profiles::load`, `keys_before_profiles`, `change_settings`,
`add_profile`, `TipsSeen` and `FaultyStorage`: it uses them all, none in a
way that stops compiling.

Coordinated: no peers told (the conductor's instruction)

Follow-ups: 4663
