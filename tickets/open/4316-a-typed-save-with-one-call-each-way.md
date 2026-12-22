---
id: "4316"
title: "A game keeps a typed save with one call each way, and a test catches a changed form"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/core/src/save.rs", "crates/assets/src", "crates/ui/src/storage.rs", "site/snippets/src/saves.rs", "site/content/learn/book/saves-and-settings.md"]
---

# 4316 — A typed save with one call each way

## Context

Split out of 2110 by the system audit of 2026-12-21: the part every game
can use now, without a chain of older versions.

To keep one best score, the book's page has a game write a struct, a
`SaveFormat` impl, an error enum and two parses
(`site/snippets/src/saves.rs`). Two mistakes are easy there.

- **A forgotten version.** The page says so itself: "**Forgetting to
  raise `VERSION`.** No tool can catch this one."
  (`site/content/learn/book/saves-and-settings.md:340`). The player's
  save then fails to read, or reads wrong.
- **A lost save.** `Storage::read` (`crates/ui/src/storage.rs`) can say
  "nothing there", or fail. A game that treats both as a fresh start
  writes a new save over one it couldn't read. The engine's own
  `LevelProgress::read` (`crates/ui/src/screens/levels.rs`) turns
  another version and a damaged text into "none" as well.

`crates/core/src/save.rs` has `SaveFormat` (a name and a version) and
`SaveHeader`, which reads only the version. Nothing joins them to
`Storage`.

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
  writes. Reading tells five things apart: none, a save, another
  version, a damaged text, and storage that couldn't be read. After any
  of the last three, a write through the same value is refused, so a save
  that is still there is never written over. The game can start over on
  purpose with a call that says so.
- **The book's page** keeps its best score with these calls, shows the
  fixture test, and drops "No tool can catch this one".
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

**Estimated size:** about 450 lines (code 180, tests 170, docs 100).

## Implementation steps

1. Read 2110's Scope for the names it builds on, and `profiles::load`,
   which already writes nothing after a failed read.
2. Write the error and `read_save`, then the check, on a toy format.
3. Write the kept save over `MemoryStorage` and `FaultyStorage`.
4. Move the book's snippet and page onto it.

## Acceptance criteria

- [ ] The book's best score reads and writes in one call each, with no
      error enum of its own.
- [ ] A field renamed in the toy save without a new `VERSION` fails
      `check_saved_forms`, and the message holds the text to add.
- [ ] A save of a newer version, of an older one, a damaged one and a
      failed read each give their own answer.
- [ ] After each of those four, a plain write leaves the stored text as
      it was.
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
- The book's snippet with its fixture test, run as the other snippets
  are.

## Completion notes

*(Filled in by the session that completes the ticket.)*
