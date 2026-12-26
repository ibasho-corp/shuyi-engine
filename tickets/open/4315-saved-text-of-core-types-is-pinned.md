---
id: "4315"
title: "The saved text of every core type a game keeps in its save is pinned, and an older text still reads"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/core/tests"]
---

# 4315 — The saved text of core types is pinned

## Context

Found by the system audit of 2026-12-21.

A game puts `shuyi-core`'s types in its own save: the random generator,
timers, the quest log, the story's state. If the engine renames a field
of one, every save that holds it stops reading. No test would fail
today.

- `SimRng { state, inc }` has private fields and derives serde
  (`crates/core/src/rng.rs:277`). Its test,
  `serialised_rng_resumes_the_same_sequence` (`rng.rs:522`), writes and
  reads with the same build, so it passes after a rename.
- `crates/core/tests/` holds golden tables of values and no saved text.
- The tickets around it cover other things. 2236 pins file formats
  against releases. 2110 covers the engine's own records. 4316 lets a
  game pin its own save. 2191 checks the values a save holds.

`crates/core/tests/schemas.rs` already scans the crate's source for every
public serde type (`scan`, `serde_derived`, and its `ALLOWED` list with a
reason for each type). The guard can use the same scan.

## Nick input

None.

## Scope

**In:**
- One checked-in RON text for each core type a game saves: `SimRng`,
  `Countdown`, `Every`, `Bag`, `Grid`, `Arena`, `StoryState`, `QuestLog`,
  `SequenceRunner`, `Made` and `TickRecord`. Each holds a value past its
  start: a generator that has drawn, a timer part way, an arena with a
  freed slot. Each reads, and writes back byte for byte.
- **The guard.** A public type of the crate that derives or implements
  `Deserialize` fails the test until it has a text, or a line that says
  why a save never holds it alone. About 65 types derive it today. Most
  are settings, reports or parts of the types above, so most get a line.
- The failure says what to do: keep reading the old text with a serde
  `alias` or `default`, keep the old file, add one for the new text, and
  write a `Breaking:` line if an old text can't be read.
- **Either order with 2191:** if 2191 is done, the texts hold values its
  checks accept; if not, 2191 keeps these texts reading.
- **Either order with 4319:** if 4319 is done, its new `Countdown`
  constructor changed no text here; if not, 4319 keeps `Countdown`'s and
  `Every`'s texts as they are.

**Out (do not do):**
- Migrating a game's own save (2110) and the helpers for one (4316).
- Asset file formats (2236).
- Changing any type's saved form.
- The binary form of a tick's input.

**Estimated size:** about 250 lines (tests 230, docs 20).

## Acceptance criteria

- [ ] Renaming `SimRng`'s `inc` field makes a test fail with the message
      above (tried by hand, said in the notes).
- [ ] A new public `Deserialize` type with no text and no line fails,
      naming the type and its file.
- [ ] A line for a type that no longer exists fails, as `ALLOWED` does
      today.
- [ ] The texts are compared with CRLF read as LF.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- The texts' own test, reading a folder under `crates/core/tests/`.
- The guard over the source scan, with a small source that has a derive,
  a hand-written impl and neither, as `schemas.rs` tests its scan.

## Completion notes

*(Filled in by the session that completes the ticket.)*
