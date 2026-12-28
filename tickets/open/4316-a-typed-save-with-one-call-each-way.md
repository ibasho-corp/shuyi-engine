---
id: "4316"
title: "A game keeps a typed save with one call each way, and a test catches a changed form"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: in-progress
blocked_by: []
nick_input: none
completed:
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

- [ ] The book's best score reads and writes in one call each, with no
      error enum of its own.
- [ ] A field renamed in the toy save without a new `VERSION` fails
      `check_saved_forms`, and the message holds the text to add.
- [ ] A save of a newer version, of an older one, a damaged one with no
      good copy and a failed read each give their own answer.
- [ ] After each of those four, and after a recovered save, a plain write
      leaves the stored text as it was.
- [ ] With `FileStorage` over a temporary folder: two good saves, then a
      main file of `(gold: `, reads as the first save, recovered, and the
      game goes on from it and writes. Over `KeyFiles`' fake folder, a
      crash between any two of those file steps leaves a save that reads.
- [ ] A type whose text doesn't read back is refused at the write, and the
      stored text stays.
- [ ] `read_previous` gives the copy through each of the four wrappers.
- [ ] The book's `restore` of a file with `at: 99` is an `Err`, and a
      bundle that holds it is `Unreadable`.
- [ ] `shuyi-core` gains no dependency and still builds without `std`
      (`cargo xtask check-no-std`).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `read_save` and each rule of `check_saved_forms`, passing and
  failing.
- Unit: the kept save over `FaultyStorage`, a read that fails once and
  then works among them.
- Unit: recovery over `KeyFiles`, with the power cut at each step of
  `restore_previous` (`crates/ui/src/storage/power_cut.rs`).
- The book's snippet with its fixture test, run as the other snippets
  are, and its two tests of a save with `at: 99`.

## Progress

- **Written:** `SaveError` and `SaveHeader::check` (core); `read_save`,
  `write_save`, `check_saved_forms` (`crates/assets/src/ron/saves.rs`);
  `Storage::read_previous` and `restore_previous` with the four wrappers;
  `KeptSave`, `Kept`, `KeepError` (`crates/ui/src/storage/kept.rs`); the
  book's snippets, fixtures and chapter; the glossary, box-pusher step 7,
  `docs/platform-backends.md`, `docs/formats.md`, the `shuyi-test` skill;
  `tools/exhaustive.ron`, `imports.ron`, `doc-entry-points.ron`.
- **Passed:** clippy `--all-targets` of the six touched crates; the storage
  and save tests of core, assets, ui and app; `check-links`, `check-docs`,
  `check-imports`, `check-doc-examples`, `check-no-std`, `check-layers`.
- **Not seen yet:** the whole test run of core, assets, ui and
  book-snippets, with the garden's fixture (`saves/garden/v1_start.ron`)
  as filled in after its test failed on a placeholder; Playdate's tests;
  the box-pusher step against its project; the site's build; rustdoc (a
  run with default features failed in shuyi-assets on links to items
  behind features, `sfx` and `Dithered`, in files this ticket leaves
  alone: run it with the features the `docs` gate uses).
- **Next:** those; the `shuyi-test` skill's version and its byte cap
  (`check-context`), and its `files` tip (`[("", ""); 0]`) compiled; the
  error text the chapter quotes for `check_saved_forms`, compared with a
  real failure; `pr-size`, `docs-rules`, `gates --fast`; the search of the
  game's code for `impl Storage for`, `SaveFormat` and `MemoryStorage`;
  then archive (settle 2110, 2786, 2878, 3276, 4107, 4315, 4330) and the PR.
- **Decided:** `check_saved_forms` takes a sample save as a third argument,
  as a renamed field leaves no readable text to print from. `write_save`
  is the writing half of `read_save`. A copy that can't be read makes the
  read `Failed`, not `Damaged`. `MemoryStorage` keeps the value before the
  last write (a `Behaviour:` line). The guard is clippy's
  `missing_trait_methods` on each wrapper's impl: seen failing with
  `ProfileStore`'s `restore_previous` taken out.
- **Lands second to 2151** (#1170), which edits the same `path` and prelude
  lists of `crates/core/src/lib.rs`: `SaveError` has its own `use` line in
  the prelude so the two merge. 4161 edits the chapter's *Settings* only.
  The coordinator asks that a finished 4316 not wait in `land`'s queue:
  after `report`, a plain push, the PR, and the end once checks are green.

- **More shared files, all landing before this one** (the coordinator,
  2026-12-28): `docs/formats.md` with 2233 (#1176); `tools/exhaustive.ron`
  with 3230 and 2151; `tools/imports.ron` with 3230;
  `docs/platform-backends.md` with 4173 (#1175) and 4167. Not compared with
  their branches yet: merge `main` before the push, keep their lines, and
  run `check-imports`, `check-links` and `check-docs` again after it.
- **Since the checkpoint:** all 75 of book-snippets' tests pass, the
  garden's fixture with them.

## Completion notes

*(Filled in by the session that completes the ticket.)*
