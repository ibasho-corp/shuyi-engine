---
id: "4332"
title: "A forgotten second copy of a running game never writes its old state over newer saves, on the desktop or in another browser tab"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["4170"]
nick_input: decision
completed:
---

# 4332 — A second copy never overwrites newer saves

## Context

Found by the audit of 2026-12-22, by reading the code. No player has
reported it.

Nothing in the engine notices that a game is open twice. Each copy reads
the settings and the saves as it starts, and later writes whole values
from memory (`Ctx::write_settings`, a game's own save), so the last
writer wins. A player leaves an idle game open in one tab, opens it in
another and plays an hour there. Then the first tab autosaves its old
state over that hour. The `.ron.bak` of the desktop keeps only the value
before, so a second autosave takes that too, and the web has no backup.
The level select is safe: `LevelProgress::reached` reads again and only
raises the level.

**A lock is the wrong tool here.** It goes to the copy that opened first,
which in this story is the forgotten one, so the copy the player uses
could save nothing. The browser's Web Locks also answer later, after the
game wants to write. So the copy opened **last** owns the saves, and the
older one stops writing and says so. That needs only a small mark that
each copy can read back before it writes.

## Nick input

**Decision:** Q1 below: which copy keeps saving is what a player gets.

## Open questions

- Q1 [product] When a player opens the same game twice, which copy keeps saving? | default: the one opened last; the older one stops saving and says the game is open in another window | open
- Q2 [technical] Where is the mark kept? | default: outside the save folder, which a cloud sync may copy between computers | settled by agent: Scope, *The mark*

## Scope

**In:**
- **The mark.** As `run` hands the game its storage, this process writes a
  value of its own (its process id and the time):
  - desktop: a file in `std::env::temp_dir()`, named from the storage's
    name and a hash of its folder's path. Never in the save folder:
    OneDrive or Steam could bring back an old mark and stop the saves of
    the only copy;
  - web: `localStorage` under the game's prefix and a name that is no
    valid key (`.open`), through the calls `storage.js` has already.
    `LocalStorage::list` leaves it out.
- **The check.** Before each `write` and `delete`, the storage reads the
  mark. Its own mark, no mark, or a mark that can't be read: it writes.
  Another's: it writes nothing, answers `StorageError::TakenOver` (new,
  the enum is `#[non_exhaustive]`) and logs one warning. Reads always
  work.
- **The player is told**, through 4170: `Saving::TakenOver` with its own
  text, "This game is open in another window, which keeps the saves now".
  It is checked as the window gets focus too, so a player who comes back
  to the old copy sees it before they play on.
- **Not checked:** the crash hook's storage and the window's record, which
  must always be written.
- **Developers who run two copies** on purpose (two clients of one game):
  `SHUYI_COPIES=share` turns the check off in a build with debug tools.
  Capture runs and the harness never set a mark.
- **From 3387 (done):** a web game's saves may be in IndexedDB, behind a
  cache in `storage.js` (ADR-0278). The mark is checked before the cache is
  written and in `begin`, which the hide and close events call: a copy that
  lost it writes nothing. The mark stays in `localStorage`, which every tab
  sees at once: `settle` in `storage.js` clears the prefix's keys there after
  the move, so it must keep `.open` too, and `shuyi_storage_move` not take it.
  Two tabs of a moved game don't see each other's writes until a reload, so
  `LevelProgress::reached`, which reads again, reads its own tab's value.

**Out (do not do):**
- Refusing to start a second copy, or closing the first.
- Letting the old copy load the newer save and go on: restarting it does
  that.
- Merging two saves, and two computers at once (2607).
- The sweep of `.tmp` files by a crash report (4331).

**Estimated size:** about 650 lines (code 240, tests 300, docs 110).

## Implementation steps

1. Ask Q1 with the `ask-nick` skill. For any other answer, rewrite the
   Scope before any code.
2. A private `Owner` trait in `crates/app/src/storage/` (claim, still
   ours), with a file form, a `localStorage` form over the `Plugin` trait,
   and a fake.
3. Check it in `FileStorage` and `LocalStorage` before a write or a
   delete. The claim is one per process, so every storage this process
   opens agrees.
4. `StorageError::TakenOver`, `Saving::TakenOver` and its text key.
5. Claim in `run`, after the capture mode has returned; check on
   `FocusGained`.
6. **Measure** the check: 1,000 saves of 10 KB in a release build on
   Windows, with and without. It must add under 5 % (3045 timed a save at
   about 5 ms on Nick's PC).
7. By hand, two tabs of hello-grid's web build: save in the second, then
   change a setting in the first. Write what each showed in the notes.
8. The book's *Saves and settings* chapter and
   `docs/platform-backends.md`.

## Acceptance criteria

- [ ] Two storages over one folder with marks of their own: the older
      one's write answers `TakenOver` and leaves the newer one's value; its
      reads work; the newer one writes as ever.
- [ ] The same over one fake `localStorage`, whose list never names the
      mark.
- [ ] A mark removed under a running copy doesn't stop its saves.
- [ ] Two storages of one process, and a storage opened again after a
      crash of the last run, both write.
- [ ] The older copy shows the notice at its next focus, once.
- [ ] A crash report of the older copy is written.
- [ ] `SHUYI_COPIES=share` lets both write in a debug build, and is
      ignored in a release build without debug tools.
- [ ] Step 6's numbers and step 7's result are in the completion notes.
- [ ] The completion notes have a `Behaviour:` line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the mark's three states over each form; the claim made twice in
  one process.
- Property: over random orders of claims and writes by three copies, a
  value in the storage was written by the copy that had claimed last at
  that time.
- Manual: step 7.

## Completion notes

*(Filled in by the session that completes the ticket.)*
