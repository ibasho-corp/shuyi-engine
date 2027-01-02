# ADR-0339: A move of the storage is written down before it starts, so a cut one is finished at the next launch

- **Status:** Accepted
- **Date:** 2027-01-02
- **Related tickets:** 4329
- **Amends:** ADR-0109 §4 (the order of the move, and how a launch tells a move cut off from a folder in use)
- **Governs:** `crates/app/src/storage/desktop.rs`,
  `crates/app/src/storage/desktop/`

## Context

ADR-0109 §4 moves a game's storage to My Games by copying every file to
its final name, then removing the old ones. A copy that fails is undone.
A process that ends in the middle is not, and the next launch judged the
new folder by one question: does it hold a key? So a move cut off after
its first key left the other saves hidden in the old folder for good, and
one cut off before any key met its own copies at every later launch and
failed each time. Two launches at once had the same trouble.

## Decision

1. **A marker, `storage-move.txt`, in the new folder.** It holds the
   format's version, the path of every file the move will make, one a
   line, and `end`; then, once the move is committed, `done`. It is only
   written at its end, so a marker cut short says what was true before
   the cut: a list without `end` was written before any copy.
2. **The order.** Take the marker's lock; fail if a file is in the way;
   write the list and flush it; copy and flush each file (`create_new`, as
   before); write `done` and flush it, which is the commit; remove the old
   files, each only while its copy is there with its length; remove the
   marker.
3. **A launch reads the marker before it looks for keys.**
   - *A whole list:* remove the listed copies and start again. A copy
     whose old file is gone is the only one, so it stays.
   - *Done:* the new folder is whole. Remove the marker and use it; no
     copy is removed, and an old file still there is left.
   - *A list cut short:* nothing was copied. Go on as with no marker.
   - *It can't be opened or read:* keep the old folder for this launch,
     unless it has no files and the new one has keys.
4. **Two launches.** The mover holds `File::lock` on the marker all
   through. A launch that finds it locked waits, then looks at the folders
   again. The system lets go of a lock when its process ends, which tells
   a cut move from one going on. Where the file system has no locks, the
   marker counts as not locked.
5. **A failed move** removes its copies, then the marker, and that launch
   uses the old folder, as before. A copy it can't remove keeps the marker,
   so the next launch does it. A commit that fails is taken back before
   any copy is removed.
6. **A new folder with keys, no marker, and an old folder with a key it
   lacks** (an engine before this left it so) is used as it is, with one
   warning in the log that names both folders. Nothing is merged: neither
   can be told to be the newer.

The guard is a test that stops the move at every file call it makes, and
another that runs a second launch's whole move between any two of them.

## Consequences

- Every save is in the one folder the launch after a cut uses.
- The player may see `storage-move.txt` for a moment, or after a cut.
- A second launch started while the files move waits for them, with no
  window yet.
- A file whose name has a line break or isn't Unicode can't be listed: the
  move fails and the old folder stays in use, logged.

## Alternatives considered

- **Copy to a temporary folder and rename it** — My Games folders can
  exist already with the player's files in them, and a folder isn't
  renamed onto another on Windows.
- **Write `done` over the list** — a cut in that write loses the list
  while every copy is there, and the move then meets its own copies.
- **Judge the new folder by comparing it with the old one** — it can't
  tell a cut move from a game played in the new folder since.
- **Merge a partial folder with no marker** — a save in both could be
  newer in either.
