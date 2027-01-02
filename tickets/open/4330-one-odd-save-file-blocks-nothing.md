---
id: "4330"
title: "One copied or damaged file in the save folder no longer stops an export, an import or the deletion of a profile"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4330 — One odd file in the save folder blocks nothing

## Context

Found by the audit of 2026-12-22 (two auditors, apart), by reading the
code.

**A copied file is listed as a key.** `KeyFiles::list`
(`crates/ui/src/storage/key_files.rs:201-219`) takes `.ron` off each file
name and asks `FileOps::lists` whether it is a key. The default says yes
to everything (line 61). The Playdate's adapter asks `is_valid_key`
(`crates/playdate/src/storage.rs:130`); the desktop's `Folder`
(`crates/app/src/storage/native.rs:89`) keeps the default. So
`p1-slot - Copy.ron`, which Explorer makes of a save a player copies, or a
sync client's conflict copy with capitals in its name, is listed as a key
that `read`, `write` and `delete` refuse with `InvalidKey`. Then:

- `write_bundle` (`crates/ui/src/storage/bundle.rs:328`) reads each
  listed key with `?`. If the game's `keep` accepts the odd key, the whole
  export fails.
- `profiles::delete_keys` (`crates/ui/src/profiles.rs:421-431`) gets the
  error, so `Ctx::delete_profile` reports a failure although the profile
  and its real keys are gone.
- `bundle::recover` (`bundle.rs:634-638`) deletes every key that starts
  with its backup prefix. A copy of such a file makes it fail, and every
  later `apply` with it.
- `read_store` (`crates/platform/src/session.rs:586`) says each session
  record lacks part of the store.

`LocalStorage::list` (`crates/app/src/storage/local_storage.rs:95`) has
the same gap for a key another script wrote under the game's prefix.

3259 moved both backends onto `KeyFiles` and kept the difference as it
was ("Behaviour: none"). The Playdate had the fix, the desktop did not.

**A damaged save blocks its own repair.** `KeyFiles::read` answers
`StorageError::Backend` for a main file that isn't UTF-8 and has no good
backup (the test `a_bad_backup_is_never_read`). `write_all`
(`bundle.rs:575`) reads the old value of each key it will replace with
`?`, so an import that holds a good copy of that save is refused.
`write_bundle` has the same `?`, so one such save stops the export of all
the others. A caller can't tell damage from a passing I/O error, because
both are `Backend`. This is rare: it takes a file saved by hand in another
encoding, or both copies damaged. An empty or all-zero file, what a power
cut leaves, reads as text and blocks nothing.

## Nick input

None.

## Scope

**In:**
- `FileOps::lists` answers `is_valid_key(key)` by default, and the
  Playdate's override goes. The method stays, so the public trait doesn't
  break. `LocalStorage::list` filters by `is_valid_key` too.
- `Storage::list`'s doc says the rule: it names only keys the other calls
  accept.
- `StorageError::Damaged(String)`: the value is there and can't be read
  as text. The enum is `#[non_exhaustive]`, so it is additive.
  `KeyFiles::read` gives it for a main file that isn't UTF-8 with no good
  backup, with the text it gives today.
- `write_all` takes `Damaged` as "no old value": it journals the key with
  `None`, so an undo deletes the damaged file, and `Applied::replaced`
  still names the key. Any other error still stops the import before
  anything is written.
- `bundle::export(storage, made, keep) -> Result<Exported, StorageError>`,
  where `Exported` (`#[non_exhaustive]`) has `text` and `damaged`, the
  keys left out. `write_bundle` keeps its signature and still fails on a
  damaged key; its doc points to `export`.
- **From 4107 (done):** a settings or key bindings read that fails is
  marked in `Ctx`'s `Unread`, and nothing is saved over it. `Damaged`
  leaves no mark there: it counts as an unreadable text (the defaults,
  and the next change is saved), not as a failed read. Without this, a
  settings file that isn't UTF-8 and has no backup is never saved again
  until it is deleted by hand.
- **Either order with 4663:** if 4663 is done, make a move into profiles
  (`copy_old_keys`) skip an old key whose read answers `Damaged` and leave
  it where it is; if not, 4663 does that.
- **From 3254 (done):** the profiles screen's export
  (`ProfilesScreen::export`) writes a `SaveBundle` of
  `ProfileStore::of(…).entries(…)`: move it to `export` and have its
  notice name the saves left out.

**Out (do not do):**
- Reading a copy as a save, or renaming or removing one: the file stays.
- A save that reads as text but not as a save (4316, done: `KeptSave`).
- The browser's text that isn't UTF-8: `localStorage` holds strings.

## Implementation steps

1. Change the default of `FileOps::lists`; remove the override in
   `crates/playdate/src/storage.rs`; filter in `LocalStorage::list`. The
   test `by_default_every_key_is_listed_and_a_backup_read_warns_nothing`
   plants valid keys, so it passes; rename it.
2. Add `Damaged` with its `Display`, and give it in `KeyFiles::read` from
   the text of `FileOps::error`, so no adapter changes.
3. Fix the tests that expect `Backend` for this case: `key_files.rs`,
   `native.rs` (`without_a_backup_a_damaged_main_file_reads_as_it_is`) and
   the Playdate's `damage_reads_the_backup`.
4. Give `FaultyStorage` a `damaged_key(key)` builder whose reads of the
   key answer `Damaged` and whose writes work.
5. Change `write_all`; write `export` and make `write_bundle` share its
   body.
6. Update the book's *Saves and settings* chapter, *When it goes wrong*:
   a copy a player makes in the folder isn't read under its new name.

## Acceptance criteria

- [ ] With `p1-slot.ron` and `p1-slot - Copy.ron` in a real folder,
      `list` names only `p1-slot`, `write_bundle` with `|_| true`
      succeeds, `delete_profile` of profile 1 answers `Ok`, and the copy
      is still on the disk.
- [ ] A copy named `_bundle-backup-0 - Copy.ron` doesn't stop `recover`.
- [ ] `LocalStorage` with `the-game/Bad Key` doesn't list it.
- [ ] Importing a bundle over a save whose file is `\xff` with no backup
      writes the new value, and `replaced` names the key. The same import
      with a `Backend` read error changes nothing.
- [ ] An import that fails after a damaged key was journaled leaves every
      other key as it was.
- [ ] `export` of two saves, one damaged, gives the good one and names the
      other.
- [ ] **Guard:** each backend (`KeyFiles`, `FileStorage`, `SdkStorage`,
      `LocalStorage`) has a test that plants a name that is no key and
      checks that every listed key can be read.
- [ ] The completion notes have `Behaviour:` lines for the list and for
      `Damaged`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the lists of the four backends, `Damaged` from `KeyFiles`,
  `write_all` and `export` over `FaultyStorage`.
- Integration (`shuyi-app`): export, import and profile deletion over a
  temporary folder with a copied file and a damaged one.

## Completion notes

*(Filled in by the session that completes the ticket.)*
