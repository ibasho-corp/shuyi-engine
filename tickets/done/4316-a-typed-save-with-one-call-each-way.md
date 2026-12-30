---
id: "4316"
title: "A game keeps a typed save with one call each way, and a test catches a changed form"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-28
touches: ["crates/core/src/save.rs", "crates/assets/src", "crates/ui/src/storage.rs", "crates/ui/src/storage/key_files.rs", "site/snippets/src/saves.rs", "site/snippets/src/rules.rs", "site/content/learn/book/saves-and-settings.md"]
---

# 4316 — A typed save with one call each way

## Context

Split out of 2110 by the system audit of 2026-12-21: the part every game
can use now, without a chain of older versions.

To keep one best score, the book's page has a game write a struct, a
`SaveFormat` impl, an error enum and two parses
(`site/snippets/src/saves.rs`). Four mistakes are easy there.

- **A forgotten version.** The page says so itself: "**Forgetting to
  raise `VERSION`.** No tool can catch this one."
  (`site/content/learn/book/saves-and-settings.md:340`). The player's
  save then fails to read, or reads wrong.
- **A lost save.** `Storage::read` (`crates/ui/src/storage.rs`) can say
  "nothing there", or fail. A game that treats both as a fresh start
  writes a new save over one it couldn't read. The engine's own
  `LevelProgress::read` (`crates/ui/src/screens/levels.rs`) turns
  another version and a damaged text into "none" as well.
- **A good copy nobody reaches.** Storage on files keeps the value before
  the last write in `<key>.ron.bak`, but reads it only when the main file
  is missing, empty, all zero bytes or not UTF-8 (`is_good`,
  `crates/ui/src/storage/key_files.rs`). A text that doesn't parse is
  returned as it is, and `Storage` has no call for the copy. The next
  write then puts the broken text over it. So one bad write can cost the
  whole save. 3045 (done) left this out of its scope.
- **A save that reads but can't be.** The book's `Garden` derives
  `Deserialize` over private fields that only `Garden::new` keeps in step
  (`site/snippets/src/rules.rs`). A save with `at: 99` loads, and the next
  `Plant` panics on `self.plots[self.at]`. The page's `restore` reads a
  file the player picked, and `FormatCheck`
  (`crates/ui/src/storage/bundle.rs`) calls such a save `Ready`, so an
  import can put it over a good one. It takes a hand-edited file, but
  agents copy this page. Found by reading, not run.

`crates/core/src/save.rs` has `SaveFormat` (a name and a version) and
`SaveHeader`, which reads only the version. Nothing joins them to
`Storage`.

Amended 2026-12-22 (audit): a damaged save falls back to the copy before it, and the book's save type refuses values its rules can't hold.

## Nick input

None.

## Scope

**In:**
- **`SaveError`** in `shuyi_core::save`: a newer version, an older one,
  and a text that can't be read. The first two name both versions. It
  can grow (ADR-0039).
- **`read_save`** beside `parse_ron` in `shuyi-assets`: the header first,
  then the save, for a type with a `SaveFormat`. It reads the current
  version only.
- **`check_saved_forms`** beside it, for a game's test. It takes the
  texts of a folder, named `v<N>_<what>.ron`, and the function that
  writes the save. Each text of the current version must read and write
  back the same bytes, and there must be one. An older text must be
  refused as older. The failure says what to do (raise `VERSION`, keep
  the old files, add a new one) and prints the new text, ready to copy.
- **A kept save** in `shuyi-ui`, over `Storage`: one call reads, one
  writes. Reading tells six things apart: none, a save, a save recovered
  from the copy before it, another version, a damaged text, and storage
  that couldn't be read. After any of the last four, a write through the
  same value is refused, so a save that is still there is never written
  over. The game lifts that on purpose, with a call that says so.
- **The copy before, on `Storage`:** two provided methods, so no
  implementation breaks.
  - `read_previous(&self, key)` gives the copy when it is a good one, and
    `None` by default. `KeyFiles` gives its `.bak`.
  - `restore_previous(&mut self, key)` puts the copy back as the main file
    and keeps the `.bak`, through the `.tmp` and a rename, as a write
    does. By default it does nothing.
  - Every wrapper forwards both: `FileStorage`, `SdkStorage`,
    `ProfileStore` (with the profile's prefix) and `FaultyStorage`. One
    that forgets would hide the copy without a word. Web storage keeps
    no copy.
- **Recovery.** On a damaged text the kept save tries `read_previous`, and
  answers "recovered" when that reads. A newer or an older version is
  never recovered so. When the game goes on from a recovered save, the
  kept save calls `restore_previous` before it writes: a plain write
  would first copy the damaged text over the only good copy.
- **A write reads its own text back** before it stores it, so a save its
  own reader refuses is an error at once and never replaces a good one.
  It costs one parse a save.
- **The book's save type checks itself as it is read:** `Garden` reads
  through a private raw form with `#[serde(try_from = …)]`, which refuses
  an `at` outside the plots, as core's `Grid` and `Bag` do (2191 does it
  for more of core's types). `read_save` then answers damaged and
  `FormatCheck` answers `Unreadable`, with no change to the engine.
- **The book's page** keeps its best score with these calls, shows the
  fixture test, and drops "No tool can catch this one". It says that a
  file the player picked is input to distrust, and shows the attribute.
- The `shuyi-test` skill gets a short part on the test.
- **Either order with 2786:** if 2786 is done, its `shuyi-save` skill and
  save recipe use these calls; if not, 2786 writes them with these calls.
- **Either order with 2878:** if 2878 is done, the level select keeps its
  progress (`crates/ui/src/screens/levels.rs`) with code of its own: move
  it onto the kept save, with its copy of a refused text first. If not,
  2878 uses the kept save.
- **Either order with 3276:** if 3276 is done, its slots read through
  `read_save` and keep no second error type; if not, 3276 uses them.
- **Either order with 4107:** if 4107 is done, its scan of every
  `storage.read(` lists the kept save's read; if not, 4107 adds it.

**Out (do not do):**
- Reading an older version, the engine's own records, and copies kept of
  a refused record: 2110, which is blocked by this ticket.
- The engine's own stores that write after a failed read: 4107.
- Core types inside a save: 4315 pins those.
- Compression, encryption, cloud saves.
- A copy of earlier saves on the web, and more than one copy anywhere.

**Estimated size:** about 620 lines (code 260, tests 240, docs 120).

## Implementation steps

1. Read 2110's Scope for the names it builds on, and `profiles::load`,
   which already writes nothing after a failed read.
2. Write the error and `read_save`, then the check, on a toy format.
3. Add the two methods to `Storage`, `KeyFiles` and each wrapper.
4. Write the kept save over `MemoryStorage`, `FaultyStorage` and
   `KeyFiles` on a fake folder.
5. Move the book's snippet and page onto it, and give `Garden` its check.

## Acceptance criteria

- [x] The book's best score reads and writes in one call each, with no
      error enum of its own.
- [x] A field renamed in the toy save without a new `VERSION` fails
      `check_saved_forms`, and the message holds the text to add.
- [x] A save of a newer version, of an older one, a damaged one with no
      good copy and a failed read each give their own answer.
- [x] After each of those four, and after a recovered save, a plain write
      leaves the stored text as it was.
- [x] With `FileStorage` over a temporary folder: two good saves, then a
      main file of `(gold: `, reads as the first save, recovered, and the
      game goes on from it and writes. Over `KeyFiles`' fake folder, a
      crash between any two of those file steps leaves a save that reads.
- [x] A type whose text doesn't read back is refused at the write, and the
      stored text stays.
- [x] `read_previous` gives the copy through each of the four wrappers.
- [x] The book's `restore` of a file with `at: 99` is an `Err`, and a
      bundle that holds it is `Unreadable`.
- [x] `shuyi-core` gains no dependency and still builds without `std`
      (`cargo xtask check-no-std`).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `read_save` and each rule of `check_saved_forms`, passing and
  failing.
- Unit: the kept save over `FaultyStorage`, a read that fails once and
  then works among them.
- Unit: recovery over `KeyFiles`, with the power cut at each step of
  `restore_previous` (`crates/ui/src/storage/power_cut.rs`).
- The book's snippet with its fixture test, run as the other snippets
  are, and its two tests of a save with `at: 99`.

## Completion notes

Done as the Scope says: `SaveError` and `SaveHeader::check` in
`shuyi-core`; `read_save`, `write_save` and `check_saved_forms` in
`crates/assets/src/ron/saves.rs`; `Storage::read_previous` and
`restore_previous`, forwarded by `FileStorage`, `SdkStorage`,
`ProfileStore` and `FaultyStorage`; `KeptSave` with `Kept` and `KeepError`
in `crates/ui/src/storage/kept.rs`; the book's best score, garden and
fixture tests; the glossary and the box pusher's step 7; the `shuyi-test`
skill (1.9).

A wrapper that forgets one of the two new methods fails clippy: each
wrapper's `impl Storage` turns on `clippy::missing_trait_methods`. Seen
failing with `ProfileStore`'s `restore_previous` taken out.

Deviations:
- `check_saved_forms` takes a sample save as a third argument: after a
  renamed field no kept file reads, so there would be no text to print.
- It compares a file and the text written back line by line, not byte by
  byte: an editor's or git's line ends would fail a form that holds.
- `write_save`, the writing half of `read_save`, is public too: the book's
  file to keep, and the check, need it.
- A copy that couldn't be read makes the read `Failed`, not `Damaged`: it
  may be a good one, for a later read.
- `MemoryStorage` keeps the value before the last write as well, so a
  game's test in the Harness can damage a save and see it recovered.
- The book's chapter grew past its word cap: `tools/book-budget.ron` raises
  it from 2,300 to 2,850, with why on its row.
- 2786, 2878, 3276 and 4107 were open: their *Either order* clauses now say
  what they take from here, and 2110's and 4330's lines that it is done.

Searched the game's code (`gh search code`, and its `main` of 2026-12-25)
for `impl Storage for`, `SaveFormat`, `SaveHeader`, `SaveError`,
`MemoryStorage`, `FaultyStorage` and `ProfileStore`. It has one storage of
its own, over the retired Playdate SDK, which the two provided methods
leave as it is; its own `SaveError` is imported by name, so the prelude's
new one doesn't clash; and no test of it reads the copy `MemoryStorage`
now keeps.

Behaviour: shuyi-ui: `MemoryStorage`, which tests and the Harness use, keeps the value before the last write of each key, as storage on files does, and gives it by `Storage::read_previous`; `read`, `write`, `delete` and `list` answer as before

Playdate: none, `SdkStorage` forwards two more calls to the storage on files under it, which `docs/platform-backends.md` tells for every backend

Size: 1,913 counted lines, the parts can't land apart: the kept save needs `read_save`, the copy on `Storage` and each wrapper, and the book's page shows them together; finished and tested as one, about half of it tests and docs.

Follow-ups: 4741 (three local checks that fail where CI passes, found on the way)

Coordinated: 2151 (it edits the same lists of `crates/core/src/lib.rs` and lands first; `SaveError` has a `use` line of its own in the prelude so the two merge)
Coordinated: 4161 (it owns *Settings* in the saves chapter, this ticket the sections on saves; whoever lands second merges main)
Coordinated: 2233, 3230, 4167, 4173 (`docs/formats.md`, `tools/exhaustive.ron`, `tools/imports.ron`, `docs/platform-backends.md`: lines apart; whoever lands second merges main and keeps both)
