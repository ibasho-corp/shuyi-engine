---
id: "4663"
title: "A move of a player's saves into profiles that couldn't read or copy one of them never deletes or strands the old one"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4663 — A move into profiles cut short keeps the old saves

## Context

Found while working 4107 (a failed read never lets the next write shrink
a save), by reading the code. 4107 held every other read of a storage to
that rule, and left `profiles::migrate` as it was, as its scope says.

A game that gains profiles moves the player's keys from before
(`GameData::keys_before_profiles`) into the first profile, at the first
launch (`copy_old_keys` and `finish_move`,
`crates/ui/src/profiles.rs`). When one old key can't be read or copied,
the list isn't saved and the next launch tries again. Two things the
player does meanwhile lose that key:

- **The old save is deleted.** The old `settings` couldn't be read, so the
  profile starts from the defaults. The player changes the volume, which
  writes `p1-settings`. The next launch reads the old `settings`, finds
  that the profile has its own, counts the key as moved and deletes it.
  `a_profile_written_to_before_the_move_finished_keeps_its_own`
  (`crates/ui/src/profiles/tests.rs`) holds this for a move whose write
  failed.
- **The old save is stranded.** The player adds or renames a profile,
  which saves the list. A saved list means that the move is done, so no
  later launch tries again, and the old key is never read.

It takes a game that had players before it had profiles, and one bad read
at that launch.

## Nick input

None.

## Scope

**In:**
- While a move isn't finished, a key of the first profile whose old key
  couldn't be moved isn't written: `Ctx`'s `Unread`
  (`crates/ui/src/ctx.rs`) marks the settings and the key bindings so, and
  `TipsSeen` and `KeptSave` get the error from their own read, as the
  profile's storage answers the old key's error for a key not moved.
- While a move isn't finished, the list isn't saved
  (`Profiles::save` refuses, as for a list that couldn't be read).
- An old key whose text differs from the profile's own is not deleted.
  The profile's own stays in use.
- **Either order with 4330:** if 4330 is done, an old key whose read
  answers `StorageError::Damaged` is skipped and left where it is, and the
  move finishes without it: else one damaged file would refuse new
  profiles for good. If not, 4330 makes the skip when it adds `Damaged`.

**Out (do not do):**
- Any change to the `Storage` trait.
- Which keys a game lists.

## Implementation steps

1. Add a game with old keys to the model of
   `crates/ui/src/ctx/tests/failed_reads.rs`: a start with no list, old
   keys, and one whose read or copy fails; then a second launch where
   nothing fails. See it fail on both losses.
2. Have `profiles::load` keep which old keys weren't moved, and make the
   profile's storage and the list answer as the Scope says.
3. Compare the texts before the delete in `finish_move`.

## Acceptance criteria

- [ ] The model fails on today's code for both losses, and holds after.
- [ ] A failed read of the old settings, one volume change and a second
      launch leave the old settings in the profile.
- [ ] A failed read of an old key, a profile added (refused) and a second
      launch leave the key moved.
- [ ] The tests of a move stopped part way pass; the one named in the
      Context changes only as the third **In** line says.
- [ ] **Guard:** the model. The entries of the move in `READS`
      (`crates/ui/src/ctx/tests/storage_reads.rs`) become `Model`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the model with old keys over two launches.
- Unit: the two losses as fixed cases, and an old key kept beside a
  different one.

## Completion notes

*(Filled in by the session that completes the ticket.)*
